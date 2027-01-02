# Codex conversation response

Hosted chat publishes the final assistant message after the turn succeeds.
Hello Assistant uses `codex-app-server/operation-runner` for explicit CWR
operations. A successful turn also needs CWR to accept `cwr_reply`.

## Conversation turns

A tool call must match the active thread and turn. Hosted chat accepts only
messages marked `final_answer`. Older text threads can omit the phase.
The app server can send a message or completion before it returns the turn
ID. The order of these events must not change the reply.

```rbel code=codex-model
(namespace codex-app-server)
(require "codex-app-server.rbel.md")
(define-function tool-request? (method params thread turn)
  (and (= method "item/tool/call") turn
       (= thread (record/get params "threadId"))
       (= turn (record/get params "turnId"))
       (not (record/get params "namespace"))
       (record/get params "callId")))

(define-function reply-message? (item hosted)
  (and (= (record/get item "type") "agentMessage")
       (let phase (record/get item "phase")
         (if hosted (= phase "final_answer") (not (= phase "commentary"))))))
```

### Match the answer to the turn

Before `turn/start` returns its ID, save answers and completions newest first.
When the ID arrives, look up the latest match in each list and discard the lists.
From then on, only a matching event can change the answer or finish the turn.
The [event checks](codex-manual-events-check.rbel.md) exercise both arrival orders.

```rbel code=await-text
(define-function await-text (thread-id request-id (optional observe) (optional handle-tool) (optional failure) (optional no-answer))
  (bel/with (turn-id nil text nil completed nil
             early-answers nil early-completions nil deadline (rbel/deadline 300))
    (while (not completed)
      (let message (codex-app-server/receive deadline)
        (bel/with (method (record/get message "method")
                   id (record/get message "id")
                   params (record/get message "params"))
          (when observe (observe message))
          (if (and method id)
                (if (and handle-tool (tool-request? method params thread-id turn-id))
                    (handle-tool id params)
                    (error 'codex-server-request-unhandled))
              (and id (= id request-id))
                (do (set turn-id (record/get (record/get (record/get message "result") "turn") "id"))
                    (unless turn-id (error 'codex-turn-start-failed))
                    (set text (record/get early-answers turn-id))
                    (set completed (record/get early-completions turn-id))
                    (set early-answers nil)
                    (set early-completions nil))
              (and (= method "item/completed") (= (record/get params "threadId") thread-id))
                (with (item (record/get params "item") turn (record/get params "turnId"))
                  (when (reply-message? item handle-tool)
                    (if (not turn-id)
                          (set early-answers (prepend early-answers (list turn (record/get item "text"))))
                        (= turn turn-id) (set text (record/get item "text")))))
              (and (= method "turn/completed") (= (record/get params "threadId") thread-id))
                (with (result (record/get params "turn") turn (record/get result "id"))
                  (if (not turn-id)
                        (set early-completions (prepend early-completions (list turn result)))
                      (= turn turn-id) (set completed result)))))))
    (unless (= (record/get completed "status") "completed")
      (when failure (failure completed))
      (error 'codex-turn-failed))
    (if (and text (string? text)) text
        (and (not text) no-answer) no-answer
        (error 'codex-missing-assistant-message))))
```

## Start a fresh text thread

`model-turn` starts and stops the app server for each request. The caller
supplies conversation history in the prompt and can select a model with
the fourth argument. For sequential calls, `reusing-model-turn` keeps the
server open between threads. Call `stop-model` when finished. A failed turn
stops the server so the next request starts a fresh one.

```rbel code
(define-function model-turn (key prompt instructions (optional model))
  (try result
    (do (codex-app-server/start)
        (codex-app-server/initialize)
        (with (thread (codex-app-server/start-thread model)
                thread-id (record/get (record/get thread "thread") "id"))
          (if (not thread-id) (error 'codex-missing-thread-id))
          (await-text thread-id
            (codex-app-server/start-turn thread-id (append instructions (list \lf) prompt)))))
    (do (safe (codex-app-server/stop)) (error result))
    (do (codex-app-server/stop) result)))

(if (not (get 'codex-app-server/initialized-model-server globe identical?))
    (set codex-app-server/initialized-model-server nil))

(define-function stop-model ()
  (set codex-app-server/initialized-model-server nil)
  (codex-app-server/stop))

(define-function reusing-model-turn (key prompt instructions (optional model))
  (try result
    (let server (codex-app-server/start)
      (if (not (identical? server codex-app-server/initialized-model-server))
          (do (codex-app-server/initialize)
              (set codex-app-server/initialized-model-server server)))
      (with (thread (codex-app-server/start-thread model)
              thread-id (record/get (record/get thread "thread") "id"))
        (if (not thread-id) (error 'codex-missing-thread-id))
        (await-text thread-id
          (codex-app-server/start-turn thread-id (append instructions (list \lf) prompt)))))
    (do (safe (stop-model)) (error result))
    result))
(export await-text)
(export model-turn)
(export stop-model)
(export reusing-model-turn)
```

## CWR operation turns

[Hosted chat](codex-hosted.rbel.md) sends messages and images. Hello
Assistant injects a function exchange and starts a turn with empty input.
Both use the same request schema so the host encodes empty input as `[]`.

### Describe tools and message content

The schema tells the JSON encoder which fields hold arrays, objects or
booleans. A tool description includes its own input schema. Message content
can carry text or an image attachment.

```rbel code=operation-wire
(define-function wire-object fields (list '("type" "object") (list "properties" fields)))
(define-function wire-array (items) (list '("type" "array") (list "items" items)))
(set wire-text '(("type" "string")))
(set wire-bool '(("type" "boolean")))
(set wire-empty '(("type" "array")))
(set wire-index (wire-object (list "type" wire-text) (list "minimum" '(("type" "integer")))))
(set wire-tool
  (wire-object (list "name" wire-text) (list "description" wire-text)
    (list "inputSchema"
      (wire-object (list "type" wire-text)
        (list "properties" (wire-object (list "address" (wire-object (list "type" wire-text)))
          (list "input" (wire-object (list "type" wire-text) (list "additionalProperties" wire-bool)))
          (list "text" (wire-object (list "type" wire-text)))
          (list "return_on" (wire-object (list "type" wire-text) (list "enum" (wire-array wire-text))))
          (list "request_id" (wire-object (list "type" wire-text)))
          (list "conversation_id" wire-index) (list "message_id" wire-index)
          (list "offset" wire-index) (list "branch_id" wire-index)
          (list "ancestors" (wire-object (list "default" '(("type" "integer")))
            (list "anyOf" (wire-array (wire-object (list "type" wire-text)
              (list "minimum" '(("type" "integer"))) (list "enum" (wire-array wire-text)))))))
          (list "ref" (wire-object (list "type" wire-text) (list "minLength" '(("type" "integer")))))
          (list "query" (wire-object (list "type" wire-text)
            (list "minLength" '(("type" "integer"))) (list "maxLength" '(("type" "integer")))))))
        (list "required" (wire-array wire-text)) (list "additionalProperties" wire-bool)))))
(set wire-image (wire-object (list "attachment" wire-text)))
(set wire-content
  (wire-array (wire-object (list "type" wire-text) (list "text" wire-text)
                           (list "url" wire-image) (list "image_url" wire-image))))
(set operation-schema
  (wire-object (list "id" wire-text) (list "method" wire-text)
    (list "params"
      (wire-object (list "threadId" wire-text) (list "turnId" wire-text)
        (list "baseInstructions" wire-text)
        (list "developerInstructions" wire-text) (list "cwd" wire-text)
        (list "model" wire-text) (list "ephemeral" wire-bool)
        (list "sandbox" wire-text) (list "approvalPolicy" wire-text)
        (list "environments" wire-empty) (list "runtimeWorkspaceRoots" wire-empty)
        (list "config" (wire-object
          (list "sandbox_workspace_write.exclude_slash_tmp" wire-bool)
          (list "sandbox_workspace_write.exclude_tmpdir_env_var" wire-bool)
          (list "features.shell_tool" wire-bool) (list "features.unified_exec" wire-bool)
          (list "features.multi_agent" wire-bool) (list "features.apps" wire-bool)
          (list "web_search" wire-text)))
        (list "dynamicTools" (wire-array wire-tool))
        (list "items" (wire-array
          (wire-object (list "type" wire-text) (list "name" wire-text)
                       (list "arguments" wire-text) (list "call_id" wire-text)
                       (list "output" wire-text) (list "role" wire-text)
                       (list "content" wire-content))))
        (list "input" wire-content)))))
```

### Encode a request

Use the method as the request ID. Most requests go straight to Codex.
Hosted chat keeps an encoded interrupt request ready so the host can
send it if the user stops the turn.

```rbel code=operation-request
(define-function operation-send (message schema)
  (codex-app-server/write-line (json/encode message schema)))

(define-function encode--operation (method params)
  (json/encode (record/create "id" method "method" method "params" params)
               operation-schema))

(define-function operation-request (method params)
  (codex-app-server/write-line (encode--operation method params)))

(export encode--operation)
(export operation-request)
```

For example, Hello Assistant has already supplied the context when it
starts a turn. The encoder writes its empty input as a JSON array.

```rbel example=empty-turn-input
(encode--operation "turn/start" (record/create "threadId" "abc" "input" nil))
=> "{\"id\":\"turn/start\",\"method\":\"turn/start\",\"params\":{\"threadId\":\"abc\",\"input\":[]}}"
```

### Match the response

While waiting for one response, skip notifications without an ID.
A server request, a different response ID or an error stops the exchange.

```rbel code=operation-result
(define-function operation-result (method)
  (with (deadline (rbel/deadline 300) message (codex-app-server/receive deadline))
    (while (and (record/get message "method") (not (record/get message "id")))
      (set message (codex-app-server/receive deadline)))
    (if (or (record/get message "method") (not (= (record/get message "id") method))
            (record/get message "error")) (error 'codex-operation-request-failed))
    (record/get message "result")))
```

### Open a thread for Hello Assistant

Give Codex the coworker instructions and the four CWR tools. The caller
can choose a model. Keep the thread ID for later turns.

```rbel code=operation-thread
(define-function working-options (instructions)
  (bel/cons (list "baseInstructions" instructions)
    '(("approvalPolicy" "never") ("sandbox" "read-only")
      ("environments" nil) ("runtimeWorkspaceRoots" nil)
      ("config" (("features.shell_tool" nil) ("features.unified_exec" nil)
                 ("features.apps" nil) ("features.multi_agent" nil) ("web_search" "disabled")))
      ("dynamicTools"
        ((("name" "cwr_reply") ("description" "Publish one final reply and complete the current request.")
          ("inputSchema" (("type" "object") ("properties" (("text" (("type" "string")))))
                          ("required" ("text")) ("additionalProperties" nil))))
         (("name" "cwr_list_actions") ("description" "List authorized software action addresses and contracts.")
          ("inputSchema" (("type" "object") ("properties" nil) ("additionalProperties" nil))))
         (("name" "cwr_invoke_action") ("description" "Run an authorized @coworker--action with its input object.")
          ("inputSchema" (("type" "object")
            ("properties" (("address" (("type" "string")))
                           ("input" (("type" "object") ("additionalProperties" t)))))
            ("required" ("address" "input")) ("additionalProperties" nil))))
         (("name" "cwr_progress") ("description" "Publish responding activity while working.")
          ("inputSchema" (("type" "object") ("properties" nil) ("additionalProperties" nil)))))))))
(define-function open-working-thread (instructions model)
  (let options (working-options instructions)
    (operation-request "thread/start" (if model (bel/cons (list "model" model) options) options)))
  (or (record/get (record/get (operation-result "thread/start") "thread") "id")
      (error 'codex-missing-thread-id)))
```

The outer ID identifies the request. The inner ID identifies the thread.

```rbel example=thread-start-reply
(pipeline (json/decode
            "{\"id\":\"thread/start\",\"result\":{\"thread\":{\"id\":\"abc\"}}}"
            codex-app-server/response-schema)
  (record/get "result")
  (record/get "thread")
  (record/get "id"))
=> "abc"
```

### Deliver the invocation

Pair the injected `cwr_deliver` call with its output using the same call ID.
Wait for Codex to acknowledge the pair before starting the turn.

```rbel code=operation-delivery
(define-function deliver (thread context)
  (let call (append "delivery-" (to-text (record/get context 'invocation_ref)))
    (operation-request "thread/inject_items"
      (list (list "threadId" thread)
            (list "items"
              (list (list '("type" "function_call") '("name" "cwr_deliver")
                          '("arguments" "{}") (list "call_id" call))
                    (list '("type" "function_call_output") (list "call_id" call)
                          (list "output" (to-text context)))))))
    (operation-result "thread/inject_items")
    (operation-request "turn/start" (list (list "threadId" thread) '("input" nil)))))
```

Conversation reads supply RBel data in `output_text`. Send it directly so
Codex can use the returned IDs in the next call. For other operations,
show the full CWR outcome.

```rbel code=operation-loop
(define-function acknowledge (rpc outcome)
  (with (ok (= 200 (record/get outcome 'status_code))
         text (if outcome (or (record/get outcome 'output_text) (to-text outcome))
                          "Operation rejected by CWR."))
    (operation-send
      (list (list "id" rpc)
        (list "result" (list (list "success" ok)
          (list "contentItems" (list (list '("type" "inputText")
            (list "text" text)))))))
      (wire-object (list "id" (if (integer? rpc) '(("type" "integer")) wire-text))
        (list "result" (wire-object (list "success" wire-bool)
          (list "contentItems" (wire-array
            (wire-object (list "type" wire-text) (list "text" wire-text))))))))))

(define-function await-chat (thread perform observe (optional failure) (optional no-answer))
  (await-text thread "turn/start" observe
    (function (rpc params)
      (acknowledge rpc (safe (perform (record/get params "callId")
        (record/get params "tool") (record/get params "arguments")))))
    failure no-answer))
(export await-chat)

(define-function await-operation (thread perform (optional observe))
  (bel/with (deadline (rbel/deadline 300) turn nil completed nil accepted nil)
    (while (not (and turn completed))
      (with (message (codex-app-server/receive deadline)
              method (record/get message "method")
              rpc (record/get message "id")
              params (record/get message "params")
              same (= thread (record/get params "threadId")))
        (when observe (observe message))
        (if (and method rpc)
              (if (tool-request? method params thread turn)
                  (with (name (record/get params "tool")
                          outcome (and (not accepted)
                            (safe (perform (record/get params "callId") name
                                           (record/get params "arguments")))))
                    (if (and (= name "cwr_reply") (= 200 (record/get outcome 'status_code))
                             (record/get outcome 'complete))
                        (set accepted t))
                    (acknowledge rpc outcome))
                  (error 'unexpected-codex-request))
            (= rpc "turn/start")
              (set turn (or (record/get (record/get (record/get message "result") "turn") "id")
                            (error 'codex-turn-start-failed)))
            (and same (= method "turn/completed"))
              (let result (record/get params "turn")
                (if (or (not turn) (= turn (record/get result "id")))
                    (set completed result))))
        (if (and turn completed (not (= turn (record/get completed "id"))))
            (set completed nil))))
    (if (not (= (record/get completed "status") "completed")) (error 'codex-turn-failed))
    (if (not accepted) (error 'missing-cwr-reply))
    accepted))

(define-function thread-runner ()
  (bel/with (owner nil threads nil)
    (function (conversation instructions saved-id exchange (optional model nil))
      (try result
        (let server (codex-app-server/start)
          (if (not (identical? owner server))
              (do (codex-app-server/initialize t)
                  (set threads nil)
                  (set owner server)))
          (let thread (or (record/get threads conversation)
                           (let fresh (if saved-id
                                         (record/get (record/get (codex-app-server/resume-thread saved-id) "thread") "id")
                                         (open-working-thread instructions model))
                             (unless fresh (error 'codex-missing-thread-id))
                             (set threads (bel/cons (list conversation fresh) threads))
                             fresh))
            (when (and saved-id (not (= saved-id thread))) (error 'wrong-codex-thread))
            (exchange thread)))
        (do (safe (stop-model)) (error result))
        result))))
(define-function operation-runner ()
  (let run (thread-runner)
    (function (conversation context instructions perform)
      (let model (record/get context 'model)
        (run (list conversation instructions model) instructions nil
          (function (thread)
            (deliver thread (record/without context 'model))
            (await-operation thread perform))
          model)))))
(export operation-runner)
```

## Recover a queued reply

Use one runner per graph, with one outstanding request per conversation.
The host owns storage. Load returns nil or a list of thread ID, last delivered
message number, reply protocol and optional answer. Save must atomically replace that
conversation’s checkpoint. Use a stable Codex home and a single writer.

The queue commits the returned answer against its original invocation.
If the process exits after saving but before that commit, retrying the same
source returns the saved answer without another turn. A crash before the
save may repeat model work. A missing or mismatched resumed thread is an
error. Never send context to a different thread as a fallback.

Existing text threads were created without dynamic tools. Only those
threads use the earlier text adapter. Never treat private model text as a
reply when a CWR operation fails.

```rbel code=queued
(define-function await-reply (thread perform (optional observe))
  (bel/with (answer nil)
    (await-operation thread
      (function (call name args)
        (if (= name "cwr_reply")
            (let text (record/get args "text")
              (unless (and (= (length args) 1) text (string? text))
                (error 'invalid-reply))
              (set answer text)
              '((status_code 200) (complete t)))
            (perform call name args))) observe)
    answer))

(define-function with-checkpoint (load conversation source exchange)
  (with (saved (load conversation)
          through (if saved (second saved) 0)
          protocol (if saved (third saved) "cwr")
          cached (first (drop saved 3)))
    (unless (and (integer? source) (integer? through))
      (error 'invalid-codex-checkpoint))
    ; Compare compact positions even when the wire reader supplied unary IDs.
    (set source (rbel/integer/from-text (rbel/integer/to-text source))
         through (rbel/integer/from-text (rbel/integer/to-text through)))
    (when (or (< source 0) (< through 0)
              (not (contains? '("text" "cwr") protocol))
              (and saved (not (and (string? (first saved)) (first saved)))))
      (error 'invalid-codex-checkpoint))
    (if (= source 0) (exchange (first saved) protocol through)
        (< source through) (error 'stale-codex-request)
        (= source through)
        (if (and cached (string? cached)) cached (error 'missing-codex-reply))
        (exchange (first saved) protocol through))))

(define-function queued-runner (load save)
  (let run (thread-runner)
    (function (conversation source context-after instructions perform)
      (unless (and (integer? source) (> source 0)) (error 'missing-source))
      (with-checkpoint load conversation source
        (function (saved protocol through)
          (let context (context-after through)
            (run conversation instructions saved
              (function (thread)
                (unless saved (save conversation thread 0 protocol nil))
                (let answer (if (= protocol "text")
                              (await-text thread (codex-app-server/start-turn thread (to-text context)))
                              (do (deliver thread context) (await-reply thread perform)))
                  (unless (and answer (string? answer)) (error 'invalid-reply))
                  (save conversation thread source protocol answer)
                  answer)))))))))
(export queued-runner)
(export with-checkpoint)
(define-function action-tools ()
  (filter (record/get (working-options "") "dynamicTools")
    (function (tool)
      (contains? '("cwr_list_actions" "cwr_invoke_action") (record/get tool "name")))))
(export action-tools)
(export operation-result)
(export await-reply)
```
