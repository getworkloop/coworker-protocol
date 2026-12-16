# Ask Guide

Guide saves its decision before delegating. Tasks reads the saved title
and returns the first value stored for this message, even after a crash.

```rbel code=guide
(namespace nil)
(set project/names '(guide docs tasks))
(def guide/answer (result)
  (unless (and (identical? (first result) 'array) (= (length result) 3)
               (= (second result) "answer") (string? (third result)) (tokens (third result)))
    (error 'invalid-model-answer))
  (third result))

(def guide/saved (key)
  (let saved (rbel/capability "records" (list 'array "get" "routes" key))
    (unless (identical? saved 'null) (rbel/json (list 'decode saved)))))

(def guide/task-request (choice)
  (and (identical? (first choice) 'array) (= (length choice) 3)
       (= (second choice) "task") (string? (third choice)) (tokens (third choice))))

(def guide/decide (question)
  (let choice (rbel/capability "model" (list 'array question))
    (unless (or (= choice '(array "docs")) (guide/task-request choice))
      (guide/answer choice))
    choice))

; Another worker may have saved a decision first. Use the value returned by put.
(def guide/save (key choice)
  (withs (encoded (rbel/json (list 'encode choice))
          stored (rbel/capability "records" (list 'array "put" "routes" key encoded)))
    (rbel/json (list 'decode stored))))

(def guide/choose (question key)
  (or (guide/saved key) (guide/save key (guide/decide question))))

(def tasks () (rest (rbel/capability "records" '(array "list" "tasks"))))
(def tasks/save (title key)
  (rbel/capability "records" (list 'array "put" "tasks" key title)))
(def tasks/respond (question source)
  (withs (key (to-text source) choice (guide/saved key))
    (if (guide/task-request choice)
        (append "Created task: " (tasks/save (third choice) key))
        "Ask Guide to create a task.")))

(def guide/respond (question source)
  (let result (guide/choose question (to-text source))
    (if (guide/task-request result) (list 'delegate 'tasks (fn (receipt) receipt))
        (= result '(array "docs"))
        (list 'delegate 'docs
          (fn (manual)
            (guide/answer (rbel/capability "model" (list 'array question manual)))))
        (guide/answer result))))

(def project/open ((optional role nil))
  (runner/open (runner/pack 'guide-pack project/names)
    (runner/setup 'guide-graph project/names '(guide)) "guide-v2"
    (record/create 'guide guide/respond
                   'docs (fn (question source) (std/io/read-text "../echo/README.md"))
                   'tasks tasks/respond) role t))
```
