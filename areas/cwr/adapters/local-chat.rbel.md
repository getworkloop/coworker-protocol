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
(namespace chat)
(set model-turn hello/model-turn)
(set writable t)
(set model-error nil)
(set interactive nil)
(set retrying nil)
(def claim (number)
  (unless (id t (rbel/capability "cwr.claim" (rbel/integer/to-text number)))
    (err 'response-in-progress)))
(def respond (key prompt instructions)
  (set writable nil)
  (unless retrying (claim (car (cwr/get--graph-state hello/graph))))
  (persistent/save hello/graph)
  (rbel/capability "cwr.unlock" 'null)
  (let answer (eif result (model-turn key prompt instructions (rbel/getenv "CWR_CODEX_MODEL"))
                (do (set model-error result) nil) result)
    (safe (hello/stop))
    (persistent/restore hello/graph)
    (set writable t)
    answer))
(xdr (get 'hello/model-turn globe id) respond)
```

## Read and send

Check access to the conversation and to each message as the selected
participant. Preserve message references and reply links for JSON clients.

```rbel code=messages
(def read-message (session ref)
  (withs (message (cwr/read--resource session ref)
          reply (record/get message 'reply_to_message_ref))
    (list 'object (list "ref" (prs ref))
                  (list "author" (nom (record/get message 'author_ref)))
                  (list "text" (record/get message 'text))
                  (list "reply_to" (if reply (prs reply) 'null)))))

(def history (session thread json)
  (rbel/capability "cwr.unlock" 'null)
  (let messages (map (record/get thread 'message_refs) (fn (ref) (read-message session ref)))
    (if json (terminal/line (rbel/json (list 'encode (cons 'array messages))))
        (map messages (fn ((tag . fields))
          (terminal/line (append (record/get fields "author") ": " (record/get fields "text"))))))))

(def response-result (session invocation)
  (unless writable (err 'graph-persistence-failed))
  (persistent/save hello/graph)
  (unless (record/get (cwr/read--resource session invocation) 'final_outcome_ref)
    (err 'response-pending))
  (let outcome (cwr/read--resource session (cwr/await--outcome session invocation))
    (unless (= (record/get outcome 'status_code) 200) (err (or model-error 'response-failed)))
    (record/get (record/get outcome 'result) 'reply_message_ref)))

(def response (session source key grants)
  (let invocation (cwr/request--invocation session 'assistant 'respond_to--message
                    (record/create 'request_id key 'source_message_ref source) grants)
    (response-result session invocation)))

(def finish (message)
  (rbel/capability "cwr.stream" (list 'array t (record/get (cdr message) "text"))))

(def post (session actor input ask json)
  (withs (grants (cwr/get--session-grants session)
          supplied (get 'request-id input)
          key (if supplied
                  (append (if ask "say:" "send:") (or (cadr supplied) (err 'empty-request-id)))
                  (cwr/create--message-id hello/graph actor (car (cwr/get--graph-state hello/graph)))))
    (when ask (cwr/authorize--operation session 'respond_to--message grants))
    (let receipt (cwr/send--message session hello/conversation
                   (record/create 'send_id key 'text (record/get input 'text)) grants)
      (withs (source (record/get receipt 'message_ref)
              ref (if ask (response session source key grants)
                      (do (persistent/save hello/graph) source))
              message (read-message session ref))
        (rbel/capability "cwr.unlock" 'null)
        (if interactive (finish message)
            (terminal/line (if json (rbel/json (list 'encode message))
                               (record/get (cdr message) "text"))))))))
```

## Select the command

A supplied request ID lets a caller recover a prior result. The runtime
rejects reuse with different text and derives authorship from the session.

```rbel code=command
(set active-session nil show-history? nil ask-assistant nil request-input nil)

(def prepare (name args)
  (let actor (sym name)
    (set active-session (cwr/open--session hello/graph actor))
    (set show-history? (= args '("conversation" "history")))
    (set ask-assistant (= (take args 2) '("assistant" "say")))
    (when ask-assistant (cwr/authorize--operation active-session 'respond_to--message
                     (cwr/get--session-grants active-session)))
    (if show-history? 'false
        (or ask-assistant (= (take args 2) '("conversation" "send")))
          (do (set request-input (terminal/input '((text (string) (required)) (request-id (string)))
                                              (cddr args)))
              (unless (record/get request-input 'text) (err 'expected-message))
              (when (and (get 'request-id request-input) (no (record/get request-input 'request-id)))
                (err 'empty-request-id))
              (cwr/authorize--operation active-session 'send-message (cwr/get--session-grants active-session))
              t)
        (err 'unknown-command-or-permission-denied))))

(def main (name json)
  (persistent/restore hello/graph)
  (let thread (cwr/read--resource active-session hello/conversation)
    (if show-history?
        (history active-session thread json)
        (post active-session (sym name) request-input ask-assistant json)))
  "ok")
(export prepare)
(export main)
```

## Interactive turns

Show pending responses alongside the transcript. Retry only the selected
pending invocation, under the same execution binding. The original source
and request receipt stay in the graph. A live process holds the response
lock even while the graph is available to other writers.

```rbel code=interactive
(def open ()
  (set active-session (cwr/open--session hello/graph 'you))
  (cwr/authorize--operation active-session 'respond_to--message (cwr/get--session-grants active-session))
  (set interactive t)
  (set-unsafe codex-app-server/on-delta
    (fn (text) (rbel/capability "cwr.stream" (list 'array 'false text))))
  "ok")

(def ask-line (text)
  (persistent/restore hello/graph)
  (post active-session 'you (record/create 'text text) t nil)
  "ok")

(def pending (data)
  (and (id (record/get data 'state) 'pending)
       (id (record/get data 'action) 'respond_to--message)
       (id (record/get data 'caller_ref) 'you)
       (id (record/get data 'executor_ref) 'assistant)
       (id (record/get data 'execution_integration_ref) 'assistant/codex)
       (= (record/get data 'conversation_ref) hello/conversation)))

(def show ()
  (persistent/restore hello/graph)
  (history active-session (cwr/read--resource active-session hello/conversation) nil)
  (map (cadr (cwr/get--graph-state hello/graph))
    (fn ((ref version readers data))
      (when (and (pair ref) (id (cadr ref) 'response) (mem 'you readers)
                 (pending data))
        (let source (cwr/read--resource active-session (record/get data 'source_message_ref))
          (terminal/line (append "Pending: " (record/get source 'text)
                                "  /retry " (rbel/integer/to-text (caddr ref))))))))
  "ok")

(def retry (number)
  (persistent/restore hello/graph)
  (withs (checkpoint (rbel/integer/from-text number)
          invocation (cwr/create--ref hello/graph 'response checkpoint)
          data (cwr/read--resource active-session invocation)
          executor (cwr/open--session hello/graph 'assistant 'assistant/codex)
          handler (record/get (record/get (car hello/graph) 'software_responses)
                              '(assistant assistant/codex)))
    (unless (pending data) (err 'response-not-pending))
    (claim checkpoint)
    (set retrying t)
    (safe (handler executor invocation (record/get data 'source_message_ref) hello/conversation))
    (cwr/fail--unfinished-response hello/graph 'assistant invocation)
    (let message (read-message active-session (response-result active-session invocation))
      (rbel/capability "cwr.unlock" 'null)
      (finish message)))
  "ok")
(export open)
(export ask-line)
(export show)
(export retry)
```
