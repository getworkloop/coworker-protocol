# Chat from a trusted local terminal

The host loads the Hello Assistant graph, the terminal adapter and the
persistent store. Each process opens one participant session. The host
serializes short graph changes across clients.

## Read and send

Check access to the conversation and to each message as the selected
participant. Preserve message references and reply links for JSON clients.

```rbel code=messages
(namespace nil)
(def chat/message (session ref)
  (withs (message (cwr/read--resource session ref)
          reply (record/get message 'reply_to_message_ref))
    (list 'object (list "ref" (prs ref))
                  (list "author" (nom (record/get message 'author_ref)))
                  (list "text" (record/get message 'text))
                  (list "reply_to" (if reply (prs reply) 'null)))))

(def chat/history (session thread json)
  (let messages (map (record/get thread 'message_refs) (fn (ref) (chat/message session ref)))
    (if json (terminal/line (rbel/json (list 'encode (cons 'array messages))))
        (map messages (fn ((tag . fields))
          (terminal/line (append (record/get fields "author") ": " (record/get fields "text"))))))))

(def chat/post (session actor input json)
  (withs (grants (cwr/get--session-grants session)
          supplied (get 'request-id input)
          key (if supplied
                  (append "send:" (or (cadr supplied) (err 'empty-request-id)))
                  (cwr/create--message-id hello/graph actor (car (cwr/get--graph-state hello/graph)))))
    (let receipt (cwr/send--message session hello/conversation
                   (record/create 'send_id key 'text (record/get input 'text)) grants)
      (withs (source (record/get receipt 'message_ref)
              ref (do (persistent/save hello/graph) source)
              message (chat/message session ref))
        (terminal/line (if json (rbel/json (list 'encode message))
                           (record/get (cdr message) "text")))))))
```

## Select the command

A supplied request ID lets a caller recover a prior result. The runtime
rejects reuse with different text and derives authorship from the session.

```rbel code=command
(def chat/prepare (name args)
  (let actor (sym name)
    (set chat/session (cwr/open--session hello/graph actor))
    (set chat/history? (= args '("conversation" "history")))
    (if chat/history? 'false
        (= (take args 2) '("conversation" "send"))
          (do (set chat/input (terminal/input '((text (string) (required)) (request-id (string)))
                                              (cddr args)))
              (unless (record/get chat/input 'text) (err 'expected-message))
              (when (and (get 'request-id chat/input) (no (record/get chat/input 'request-id)))
                (err 'empty-request-id))
              (cwr/authorize--operation chat/session 'send-message (cwr/get--session-grants chat/session))
              t)
        (err 'unknown-command-or-permission-denied))))

(def chat/main (name json)
  (persistent/restore hello/graph)
  (let thread (cwr/read--resource chat/session hello/conversation)
    (if chat/history?
        (chat/history chat/session thread json)
        (chat/post chat/session (sym name) chat/input json)))
  "ok")
```
