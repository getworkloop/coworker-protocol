# Ask Guide

Guide saves its decision before delegating. Tasks reads the saved title
and returns the first value stored for this message, even after a crash.

```rbel code=guide
(namespace nil)
(set project/names '(guide docs tasks))
```

## Choose a response

Guide can answer directly, ask Docs for the manual with `("docs")`, or
send Tasks a title such as `("task" "buy milk")`. An answer or task needs
at least one word. Once Docs supplies the manual, only an answer is valid.

```rbel code=decision
(define-function guide/message? (choice kind)
  (and (= (length choice) 2) (= (first choice) kind)
       (string? (second choice)) (bel/tokens (second choice)) t))

(define-function guide/answer (result)
  (unless (guide/message? result "answer") (error 'invalid-model-answer))
  (second result))

(define-function guide/decide (question)
  (let choice (rbel/capability "model" (list question))
    (unless (or (= choice '("docs")) (guide/message? choice "task"))
      (guide/answer choice))
    choice))
```

## Keep the first decision

The records store holds JSON text so earlier decisions remain readable.
Two workers can choose at the same time. Both use the decision returned
by the store, even when another worker saved it first.

```rbel code=routes
(set guide/route-schema '(("type" "array") ("items" (("type" "string")))))

(define-function guide/saved (key)
  (let saved (rbel/capability "records" (list "get" "routes" key))
    (unless (identical? saved 'null) (json/decode saved guide/route-schema))))

(define-function guide/save (key choice)
  (with (encoded (json/encode choice guide/route-schema)
          stored (rbel/capability "records" (list "put" "routes" key encoded)))
    (json/decode stored guide/route-schema)))

(define-function guide/choose (question key)
  (or (guide/saved key) (guide/save key (guide/decide question))))
```

## Delegate the work

Tasks looks up the title by the original message reference. A retry
uses the same key, so it returns the title already saved for that request.
Docs supplies the manual for a second model call.

```rbel code=workers
(define-function tasks () (rbel/capability "records" '("list" "tasks")))
(define-function tasks/save (title key)
  (rbel/capability "records" (list "put" "tasks" key title)))
(define-function tasks/respond (question source)
  (with (key (to-text source) choice (guide/saved key))
    (if (guide/message? choice "task")
        (append "Created task: " (tasks/save (second choice) key))
        "Ask Guide to create a task.")))

(define-function guide/respond (question source)
  (let result (guide/choose question (to-text source))
    (if (guide/message? result "task") (list 'delegate 'tasks (function (receipt) receipt))
        (= result '("docs"))
        (list 'delegate 'docs
          (function (manual)
            (guide/answer (rbel/capability "model" (list question manual)))))
        (guide/answer result))))

(define-function project/open ((optional role nil))
  (runner/open (runner/pack 'guide-pack project/names)
    (runner/setup 'guide-graph project/names '(guide)) "guide-v2"
    (record/create 'guide guide/respond
                   'docs (function (question source) (std/io/read-text "../echo/README.md"))
                   'tasks tasks/respond) role t))
```
