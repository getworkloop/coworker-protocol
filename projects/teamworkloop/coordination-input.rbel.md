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
              (contains? '("send" "invoke" "branch" "include" "rename" "archive" "restore" "move") operation)))))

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

## Translate the hosted tools

Each tool declares its required fields. Match the host’s text keys to
these symbols in any order. Branch creation and stops take a source message.
Send also accepts an optional return_on field.
Reject extra fields, including a sender or grants.

```rbel code
(set tools
  '(("cwr_permissions" permissions conversation_id)
    ("cwr_send_message" send conversation_id request_id text)
    ("cwr_stop_invocation" stop conversation_id request_id message_id)
    ("cwr_rename_branch" rename conversation_id request_id text)
    ("cwr_archive_branch" archive conversation_id request_id)
    ("cwr_restore_branch" restore conversation_id request_id)
    ("cwr_create_branch" branch conversation_id request_id text message_id)))
```

Use the same mention rules as chat. Keep the title and message limits
in UTF-16 code units. The store expects six values starting with the
operation name.

```rbel code
(define-function valid-key? (key)
  (and (string? key) key (<= (length key) 64)
       (all? key (function (c) (or (contains? characters c)
                                   (contains? "ABCDEFGHIJKLMNOPQRSTUVWXYZ" c))))))

(define-function store-request (operation fields)
  (with (id (record/get fields 'conversation_id)
         key (record/get fields 'request_id)
         text (record/get fields 'text)
         source (record/get fields 'message_id))
    (when (valid-id? id)
      (if (identical? operation 'permissions) (list "permissions" id "-" "-" 0 "-")
          (contains? '(archive restore) operation)
          (when (valid-key? key) (list (symbol-to-text operation) id key "-" 0 "-"))
          (identical? operation 'stop)
          (when (and (valid-key? key) (valid-id? source))
            (list "stop" id key "-" source "-"))
          (and (valid-key? key) (trim--printable-text text))
          (if (contains? '(branch rename) operation)
              (when (and (or (identical? operation 'rename) (valid-id? source)) (identical? t (io "limit" text 80 "utf16"))
                         (not (any? text (function (c) (contains? '(\cr \lf \tab) c)))))
                (list (symbol-to-text operation) id key text (or source 0) "-"))
              (and (identical? operation 'send) (identical? t (io "limit" text max-text "utf16")))
              (list (if (get 'return_on fields) "start" "send") id key text 0 (or (io "mention" text) "-")))))))

(define-function request (name input)
  (let tool (get name tools)
    (when (and tool (record? input))
      (let (_ operation . keys) tool
        (let keys (if (and (identical? operation 'send) (= "post" (record/get input "return_on")))
                      (prepend keys 'return_on) keys)
          (when (= (length keys) (length input))
            (store-request operation (map keys (function (key)
              (list key (record/get input (symbol-to-text key))))))))))))
(export request)
```
