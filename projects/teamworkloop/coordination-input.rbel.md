# Read coordination grants and tool requests

The room operator supplies the [policy](coordination.rbel.md). The model
supplies only tool arguments. The [worker](worker.rbel.md) supplies the
active job, and the store checks the job and grants before acting.

## Read the whole policy or grant nothing

Read the quoted list as one datum. Never run the document. Reject extra
fences and invalid rows together so a damaged denial cannot leave an
allow in effect. Grant fields use plain identifiers and integers, so no
field needs an escape sequence.

```rbel code
(namespace coordination)
(set letters "abcdefghijklmnopqrstuvwxyz"
     characters (append letters "0123456789_-")
     max-text (rbel/integer/from-text "4096")
     max-id (rbel/integer/from-text "9007199254740991"))

(define-function valid-id? (value)
  (and (integer? value) (> value 0) (<= value max-id)))

(define-function valid-rule? (row)
  (and (list? row) (= (length row) 4)
       (let (effect actor scope operation) row
         (and (contains? '("allow" "deny") effect)
              (string? actor) actor (<= (length actor) 64)
              (contains? letters (first actor))
              (all? actor (function (c) (contains? characters c)))
              (or (= scope "tree") (valid-id? scope))
              (contains? '("send" "invoke" "branch" "include") operation)))))

(define-function policy (file)
  (safe
    (with (lines (list-values (io "optional-lines" file))
           fences (filter lines (function (line)
                    (or (starts-with? line "```") (starts-with? line "~~~")))))
      (when (= fences '("```rbel code=grants" "```"))
        (with (body (rest (bel/mem (first fences) lines))
               end (bel/mem (second fences) body)
               rows (take body (- (length body) (length end)))
               text (io "trim" (apply append (map rows (function (line) (append line (list \lf)))))))
          (when (and (starts-with? text "'(") (not (contains? text \\)))
            (let rules (rbel/capability "read-datum" (rest text))
              (when (and (list? rules) (all? rules valid-rule?)) rules))))))))
(export policy)
```

## Translate the three hosted tools

Use the same mention and scheduling rules as chat. A request for work
cannot create or cancel a schedule. Only a branch takes a source message.
Reject unknown fields, including any attempt to supply the sender or grants.
Keep the existing title and message limits in UTF-16 code units.

```rbel code
(define-function valid-key? (key)
  (and (string? key) key (<= (length key) 64)
       (all? key (function (c) (or (contains? characters c)
                                   (contains? "ABCDEFGHIJKLMNOPQRSTUVWXYZ" c))))))

(define-function request (name fields)
  (with (id (record/get fields "conversation_id") count (length fields)
         key (record/get fields "request_id") text (record/get fields "text")
         source (record/get fields "message_id"))
    (when (valid-id? id)
      (if (= name "cwr_permissions")
          (when (= count 1) (list "permissions" id "-" "-" 0 "-"))
          (and (valid-key? key) (trim--printable-text text))
          (if (= name "cwr_create_branch")
              (when (and (= count 4) (valid-id? source) (identical? t (io "limit" text 80 "utf16"))
                         (not (any? text (function (c) (contains? '(\cr \lf \tab) c)))))
                (list "branch" id key text source "-"))
              (and (= name "cwr_send_message") (= count 3)
                   (identical? t (io "limit" text max-text "utf16")))
              (let mention (io "mention" text)
                (unless (and (= mention "assistant")
                             (pair? (io "chat-time" text (io "now") 'false)))
                  (list "send" id key text 0 (or mention "-")))))))))
(export request)
```
