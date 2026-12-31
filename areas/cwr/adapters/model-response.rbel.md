# Model conversation response

Hello Assistant uses `cwr/local-response-provider` below to route explicit operations to CWR.

## Text adapter for earlier callers

`cwr/generate--model-response` produces a coworker reply from a conversation and a model
turn function. A response adapter calls it with the invocation and source
conversation, the coworker's instructions, and the grants needed to read the
conversation and submit the reply. The model function receives a session key,
a prompt containing conversation history, and the instructions.

The function reads the conversation under the supplied read grants and includes
messages through the requested source message. It formats that history into a
prompt, calls the model, and submits
the returned text as a reply that fulfills the response invocation. It reports
stage names through the supplied trace function; the host can use a no-op when
tracing is not needed.

The model must return a nonempty string. If it does not, the function raises
`missing-proposal-response` without submitting a reply. The session key combines
the host's session identity with the conversation reference, so a model host
can keep conversations separate. Context limits and recovery are left to the
host and model adapter.

## Respond to a conversation

The caller supplies a `model-turn` function that accepts the session
key, prompt and instructions. When the route specifies a model, CWR passes
its name as a fourth argument. `read-grants` and `reply-grants` authorize the
corresponding CWR operations; `trace` accepts one stage name. A successful call
returns the result of submitting `reply_to--message`.

```rbel code=model-response
(namespace cwr)
; Installed providers keep the host’s grant names and session keys.
; A registered coworker shares the adapter but has its own identity.
(define-function registered-responder (session)
  (let (actor graph) (cwr/resolve--session session)
    (let setup (second (record/get (first graph) 'assembly_inputs))
      (when (contains? (record/get setup 'copies) actor) actor))))

(define-function response-grants (session installed)
  (if (registered-responder session) (cwr/get--session-grants session) installed))

(define-function collect--history (refs source)
  (if (not refs) (error 'source-message-not-in-conversation)
      (if (= (first refs) source) (list (first refs))
          (prepend (collect--history (rest refs) source) (first refs)))))

(define-function generate--model-response (model-turn session-id session invocation source conversation instructions read-grants reply-grants trace)
  (trace "response_start")
  (with (registered (registered-responder session)
          reads (if registered (cwr/get--session-grants session) read-grants)
          thread (cwr/read--adapter-resource session conversation reads)
          history (map (collect--history (record/get thread 'message_refs) source)
            (function (ref)
            (cwr/read--adapter-resource session ref reads)))
          traced (trace "history_ready")
          history-text (to-text history)
          history-serialized (trace "history_serialized")
          key (to-text (list 'model-session (if registered (list session-id registered) session-id) conversation))
          key-ready (trace "key_ready")
          prompt (append "Conversation through the message to respond to: " history-text)
          prompt-ready (trace "prompt_ready")
          settings (cwr/session-settings session)
          prompt-instructions (or (record/get settings 'instructions) instructions)
          model (record/get (record/get settings 'preferences) 'model)
          text (if model (model-turn key prompt prompt-instructions model)
                         (model-turn key prompt prompt-instructions)))
    (trace "model_returned")
    (if (not (and text (string? text))) (error 'missing-proposal-response))
    (cwr/request--invocation session conversation 'reply_to--message
      (list (list 'request_id (to-text invocation))
            (list 'fulfills_invocation_ref invocation)
            (list 'reply (list (list 'text text))))
      (if registered reads reply-grants))))
(export collect--history)
(export generate--model-response)
```

## Handle a coworker action

A model provider uses the same entry point for conversation responses and
custom actions. CWR supplies the action name, input and contract. The response
path submits a reply; the custom path returns text for CWR to validate against
the coworker's contract. The contract's predicates remain runtime checks; they
are not yet a model-readable schema.

```rbel code=model-provider
(define-function create--model-provider (model-turn session-id instructions read-grants reply-grants trace)
  (function (session invocation action input contract)
    (if (identical? action 'respond_to--message)
        (generate--model-response model-turn session-id session invocation
          (record/get input 'source_message_ref) (record/get input 'conversation_ref)
          instructions read-grants reply-grants trace)
        (list (list 'text
          (model-turn (to-text (list 'model-action session-id invocation))
            (append "Action: " (to-text action) " Input: " (to-text input)) instructions))))))
(export create--model-provider)
```

## Explicit conversation operations

This provider lets the model request operations through a scoped callback.
Only CWR can bind the reply to the pending invocation. An adapter returning
text without calling the callback leaves the invocation unfinished.

```rbel code=operation-response
; The current runtime selects one software tool per integration. Resolve
; again at dispatch so discovery confers no authority.
(define-function addressed-tool (session)
  (let (actor graph) (cwr/resolve--session session)
    (with (tool (cwr/resolve--tool session)
            contract (cwr/get--action-contract graph (record/get tool 'target) (record/get tool 'action)))
      (if (cwr/action-permitted? graph actor (record/get contract 'capability) (cwr/get--session-grants session))
          (list tool contract) (error 'unavailable-tool-action)))))

(define-function list--actions (session)
  (let selected (safe (addressed-tool session))
    (if selected
        (let (tool contract) selected
          (list (list (list 'address (append "@" (record/get tool 'name)))
                      (list 'description (record/get contract 'description))
                      (list 'input (record/get contract 'input))
                      (list 'output (record/get contract 'output))
                      (list 'progress (record/get contract 'progress))))))))
```

Use the action's declared symbols for model input. Keep unrecognized fields
so the action can reject them. A successful record result goes back to the
model with text keys. The graph keeps the original outcome.

```rbel code=addressed-action
(define-function action-input (fields input)
  (if (not (record? input)) input
      (map input (function ((name value))
        (let field (find fields (function (entry) (= name (symbol-to-text (first entry)))))
          (list (if field (first field) name) value))))))

(define-function model-outcome (outcome)
  (let result (record/get outcome 'result)
    (if (and result (= 200 (record/get outcome 'status_code)) (record? result))
        (record/with outcome 'result
          (map result (function ((key value))
            (list (if (symbol? key) (symbol-to-text key) key) value))))
        outcome)))

(define-function invoke--address (session parent call args)
  (with (tool (first (addressed-tool session))
          name (record/get tool 'name)
          target (record/get tool 'target)
          binding (record/get tool 'integration)
          graph (second (cwr/resolve--session session)))
    (if (not (and (= (length args) 2) (= (record/get args "address") (append "@" name))
                 (get "input" args))) (error 'invalid-action-request))
    (with (child (cwr/request--tool session parent (append "cwp." name) call
                    (action-input (record/get tool 'input) (record/get args "input"))
                    (cwr/get--session-grants session))
            outcome (or (safe (cwr/await--outcome session child))
                        (cwr/run--invocation (cwr/open--session graph target binding) child
                          (record/get (record/get (first graph) 'execution_grants) (list target binding)))))
      (model-outcome (cwr/read--resource session outcome)))))
(export list--actions)
(export invoke--address)

(define-function response-operation (session invocation conversation call name args)
  (let submission (to-text (list invocation call))
    (if (and (= name "cwr_list_actions") (not args))
        (list '(status_code 200) (list 'result (list--actions session)))
        (= name "cwr_invoke_action") (invoke--address session invocation call args)
        (= name "cwr_reply")
        (do
          (if (not (and (= (length args) 1) (record/get args "text")
                       (string? (record/get args "text")))) (error 'invalid-reply))
          (let action (cwr/request--invocation session conversation 'reply_to--message
                        (list (list 'request_id submission)
                              (list 'fulfills_invocation_ref invocation)
                              (list 'reply (list (list 'text (record/get args "text")))))
                        (response-grants session '(assistant-reply)))
            (cwr/read--adapter-resource session (cwr/await--outcome session action) (response-grants session '(assistant-read)))))
        (and (= name "cwr_progress") (not args))
        (cwr/publish--progress session invocation
          (list (list 'submission_id submission) (list 'audience_ref conversation)
                '(activity responding)) (response-grants session '(assistant-progress)))
        (error 'unsupported-response-operation))))

(define-function local-response-provider (run instructions)
  (function (session invocation action input contract)
    (if (not (identical? action 'respond_to--message)) (error 'unsupported-response-action))
    (with (conversation (record/get input 'conversation_ref)
            source (record/get input 'source_message_ref)
            settings (cwr/session-settings session)
            reads (response-grants session '(assistant-read))
            thread (cwr/read--adapter-resource session conversation reads)
            refs (collect--history (record/get thread 'message_refs) source)
            recent (reverse (take (reverse refs) 5))
            context (list (list 'model (record/get (record/get settings 'preferences) 'model)) (list 'action action) (list 'invocation_ref invocation)
                          (list 'source_message_ref source)
                          (list 'messages
                            (map recent (function (ref)
                              (list ref (cwr/read--adapter-resource session ref reads)))))))
      (let actor (registered-responder session)
        (run (if actor (list conversation actor) conversation) context
          (or (record/get settings 'instructions) instructions)
          (function (call name args)
            (response-operation session invocation conversation call name args)))))))
(export local-response-provider)
```
