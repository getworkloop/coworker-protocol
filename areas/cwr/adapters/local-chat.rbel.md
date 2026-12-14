# Chat from a trusted local terminal

The host loads the Hello Assistant graph, the terminal adapter and the
persistent store. Each process opens one participant session. The host
serializes short graph changes across clients.

## Leave the graph available during a model turn

Commit the source message and pending invocation before starting Codex.
While the model is running, other sessions may post to the conversation.
Reopen the latest graph under the lock before CWR records the result, so
the reply still names its original source and keeps any intervening posts.

```rbel code=model
(namespace nil)
(set chat/model-turn hello/model-turn)
(set chat/writable t)
(set chat/model-error nil)
(set chat/interactive nil)
(set chat/retrying nil)
(def chat/claim (number)
  (unless (id t (rbel/capability "cwr.claim" (rbel/integer/to-text number)))
    (err 'response-in-progress)))
(def chat/respond (key prompt instructions)
  (set chat/writable nil)
  (unless chat/retrying (chat/claim (car (cwr/get--graph-state hello/graph))))
  (persistent/save hello/graph)
  (rbel/capability "cwr.unlock" 'null)
  (let answer (eif result (chat/model-turn key prompt instructions (rbel/getenv "CWR_CODEX_MODEL"))
                (do (set chat/model-error result) nil) result)
    (safe (hello/stop))
    (persistent/restore hello/graph)
    (set chat/writable t)
    answer))
(xdr (get 'hello/model-turn globe id) chat/respond)
```

## Read and send

Check access to the conversation and to each message as the selected
participant. Preserve message references and reply links for JSON clients.

```rbel code=messages
(def chat/message (session ref)
  (withs (message (cwr/read--resource session ref)
          reply (record/get message 'reply_to_message_ref))
    (list 'object (list "ref" (prs ref))
                  (list "author" (nom (record/get message 'author_ref)))
                  (list "text" (record/get message 'text))
                  (list "reply_to" (if reply (prs reply) 'null)))))

(def chat/history (session thread json)
  (rbel/capability "cwr.unlock" 'null)
  (let messages (map (record/get thread 'message_refs) (fn (ref) (chat/message session ref)))
    (if json (terminal/line (rbel/json (list 'encode (cons 'array messages))))
        (map messages (fn ((tag . fields))
          (terminal/line (append (record/get fields "author") ": " (record/get fields "text"))))))))

(def chat/response (session source key grants)
  (let invocation (cwr/request--invocation session 'assistant 'respond_to--message
                    (record/create 'request_id key 'source_message_ref source) grants)
    (chat/result session invocation)))

(def chat/result (session invocation)
  (unless chat/writable (err 'graph-persistence-failed))
  (persistent/save hello/graph)
  (unless (record/get (cwr/read--resource session invocation) 'final_outcome_ref)
    (err 'response-pending))
  (let outcome (cwr/read--resource session (cwr/await--outcome session invocation))
    (unless (= (record/get outcome 'status_code) 200) (err (or chat/model-error 'response-failed)))
    (record/get (record/get outcome 'result) 'reply_message_ref)))

(def chat/post (session actor input ask json)
  (withs (grants (cwr/get--session-grants session)
          supplied (get 'request-id input)
          key (if supplied
                  (append (if ask "say:" "send:") (or (cadr supplied) (err 'empty-request-id)))
                  (cwr/create--message-id hello/graph actor (car (cwr/get--graph-state hello/graph)))))
    (when ask (cwr/authorize--operation session 'respond_to--message grants))
    (let receipt (cwr/send--message session hello/conversation
                   (record/create 'send_id key 'text (record/get input 'text)) grants)
      (withs (source (record/get receipt 'message_ref)
              ref (if ask (chat/response session source key grants)
                      (do (persistent/save hello/graph) source))
              message (chat/message session ref))
        (rbel/capability "cwr.unlock" 'null)
        (if chat/interactive (chat/finish message)
            (terminal/line (if json (rbel/json (list 'encode message))
                               (record/get (cdr message) "text"))))))))
```

## Select the command

A supplied request ID lets a caller recover a prior result. The runtime
rejects reuse with different text and derives authorship from the session.

```rbel code=command
(def chat/prepare (name args)
  (let actor (sym name)
    (set chat/session (cwr/open--session hello/graph actor))
    (set chat/history? (= args '("conversation" "history")))
    (set chat/ask (= (take args 2) '("assistant" "say")))
    (when chat/ask (cwr/authorize--operation chat/session 'respond_to--message
                     (cwr/get--session-grants chat/session)))
    (if chat/history? 'false
        (or chat/ask (= (take args 2) '("conversation" "send")))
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
        (chat/post chat/session (sym name) chat/input chat/ask json)))
  "ok")
```

## Interactive turns

Show pending responses alongside the transcript. Retry only the selected
pending invocation, under the same execution binding. The original source
and request receipt stay in the graph. A live process holds the response
lock even while the graph is available to other writers.

```rbel code=interactive
(def chat/open ()
  (set chat/session (cwr/open--session hello/graph 'you))
  (cwr/authorize--operation chat/session 'respond_to--message (cwr/get--session-grants chat/session))
  (set chat/interactive t)
  (xdr (get 'codex-app-server/on-delta globe id)
    (fn (text) (rbel/capability "cwr.stream" (list 'array 'false text))))
  "ok")

(def chat/finish (message)
  (rbel/capability "cwr.stream" (list 'array t (record/get (cdr message) "text"))))

(def chat/ask-line (text)
  (persistent/restore hello/graph)
  (chat/post chat/session 'you (record/create 'text text) t nil)
  "ok")

(def chat/pending (data)
  (and (id (record/get data 'state) 'pending)
       (id (record/get data 'action) 'respond_to--message)
       (id (record/get data 'caller_ref) 'you)
       (id (record/get data 'executor_ref) 'assistant)
       (id (record/get data 'execution_integration_ref) 'assistant/codex)
       (= (record/get data 'conversation_ref) hello/conversation)))

(def chat/show ()
  (persistent/restore hello/graph)
  (chat/history chat/session (cwr/read--resource chat/session hello/conversation) nil)
  (map (cadr (cwr/get--graph-state hello/graph))
    (fn ((ref version readers data))
      (when (and (pair ref) (id (cadr ref) 'response) (mem 'you readers)
                 (chat/pending data))
        (let source (cwr/read--resource chat/session (record/get data 'source_message_ref))
          (terminal/line (append "Pending: " (record/get source 'text)
                                "  /retry " (rbel/integer/to-text (caddr ref))))))))
  "ok")

(def chat/retry (number)
  (persistent/restore hello/graph)
  (withs (checkpoint (rbel/integer/from-text number)
          invocation (cwr/create--ref hello/graph 'response checkpoint)
          data (cwr/read--resource chat/session invocation)
          executor (cwr/open--session hello/graph 'assistant 'assistant/codex)
          handler (record/get (record/get (car hello/graph) 'software_responses)
                              '(assistant assistant/codex)))
    (unless (chat/pending data) (err 'response-not-pending))
    (chat/claim checkpoint)
    (set chat/retrying t)
    (safe (handler executor invocation (record/get data 'source_message_ref) hello/conversation))
    (cwr/fail--unfinished-response hello/graph 'assistant invocation)
    (let message (chat/message chat/session (chat/result chat/session invocation))
      (rbel/capability "cwr.unlock" 'null)
      (chat/finish message)))
  "ok")
```
