# Provider-free fixture capture

```rbel code
(set bench/reply "[{\"title\":\"Change the demo heading to Abracadabra Live\",\"timestamp\":\"00:00:03\",\"speaker\":\"me\",\"quote\":\"Please change the demo heading to Abracadabra Live.\",\"detail\":\"[ui_morph] Set the demo heading text to \\\"Abracadabra Live\\\".\",\"category\":\"ui_morph\",\"confidence\":1.0}]")
(load "../../../../areas/cwr/runtime.rbel.md")
(set abracadabra/prompt "Find concrete requests for work in the conversation. Propose an action only
when someone asks for it now. Return [] for discussion, acknowledgements,
vague future ideas, or work already proposed. Do not invent requests or use
tools.

Return only a JSON array. Each proposal needs title, category, timestamp,
speaker, quote, detail, and confidence. Use the speaker's exact words for
quote. Use lookup, ui_morph, code_edit, or ops_action for category. Include
only proposals with confidence of at least 0.7.
")
(set abracadabra/trace nil)

(def abracadabra/trace-stage (name)
  (if abracadabra/trace
      (rbel/write-text (append "CWR_TRACE " name (list \lf)) rbel/stderr)))

(def abracadabra/respond (session invocation source conversation)
  (abracadabra/trace-stage "response_start")
  (withs (thread (std/field (cwr/read-resource session conversation 'latest '(proposal-read)) 'data)
          history (map (fn (ref)
            (std/field (cwr/read-resource session ref 'latest '(proposal-read)) 'data))
            (std/field thread 'message_refs))
          traced (abracadabra/trace-stage "history_ready")
          history-text (prs history)
          history-serialized (do (set bench/history-text history-text) (abracadabra/trace-stage "history_serialized"))
          key (prs (list 'abracadabra abracadabra/session-id conversation))
          key-ready (do (set bench/key-text key) (abracadabra/trace-stage "key_ready"))
          prompt (append abracadabra/prompt (list \lf) "Conversation: " history-text)
          prompt-ready (abracadabra/trace-stage "prompt_ready")
          text bench/reply)
    (abracadabra/trace-stage "model_returned")
    (if (no (and text (string text))) (err 'missing-proposal-response))
    (cwr/request-invocation session conversation 'reply_to--message
      (list (list 'request_id (prs invocation))
            (list 'fulfills_invocation_ref invocation)
            (list 'reply (list (list 'text text))))
      '(proposal-reply))))

(set abracadabra/response-action
  (list '(capability respond_to--message)
        (list 'input_valid (fn (input) (std/field input 'source_message_ref)))
        (list 'output_valid (fn (input output) (std/field output 'reply_message_ref)))))

(set abracadabra/pack
  (cwp/define-pack
    (list '(ref abracadabra)
          (list 'coworkers
            (list (cwp/define-coworker
                    '((ref caller) (integrations ((caller-session rbel-session session)))
                      (default_integration caller-session)))
                  (cwp/define-coworker
                    (list '(ref proposer)
                          (list 'actions (list (list 'respond_to--message abracadabra/response-action)))
                          '(integrations ((proposer-codex codex-response response)))
                          '(default_integration proposer-codex)))))
          '(parameters nil)
          '(resources
            ((conversations
              ((data ((action create--conversation)
                      (participants ((cwp/ref caller) (cwp/ref proposer)))
                      (inboxes (((cwp/ref proposer) (cwr/resource proposer-inbox))))))
               (readers (caller))))
             (proposer-inbox ((data ((items nil))) (readers (proposer))))))
          '(capabilities (create--conversation send-message read-resource respond_to--message reply_to--message)))))

(set abracadabra/setup
  '((ref abracadabra-instance) (runtime_ref abracadabra-runtime) (owner_ref caller) (parameters nil)
    (grants ((caller-invoke caller (create--conversation send-message read-resource respond_to--message))
             (proposal-read proposer (read-resource))
             (proposal-reply proposer (reply_to--message))))))
(set abracadabra/session-id 'local)
(set abracadabra/adapters
  (list '(rbel-session session nil) (list 'codex-response 'response abracadabra/respond)))

(def abracadabra/open ()
  (withs (graph (cwr/create-graph abracadabra/pack abracadabra/setup abracadabra/adapters)
          session (cwr/open-session 'abracadabra-runtime graph 'caller 'caller-session)
          creation (cwr/invoke session (cwr/graph-resource-ref graph 'conversations)
                               'create--conversation nil '(caller-invoke))
          outcome (std/field (cwr/read-resource session (cwr/await-outcome session creation)
                                               'latest '(caller-invoke)) 'data))
    (list session (std/field (std/field outcome 'result) 'conversation_ref) (list 0))))

(def abracadabra/propose (conversation text)
  (abracadabra/trace-stage "propose_start")
  (let (session ref counter) conversation
    (let number (xar counter (+ 1 (car counter)))
      (withs (post (cwr/send-message session ref
                     (list (list 'send_id (append "transcript-" (prs (car counter))))
                           (list 'text text)) '(caller-invoke))
              sent (abracadabra/trace-stage "transcript_saved")
              invocation (cwr/request-invocation session 'proposer 'respond_to--message
                           (list (list 'request_id (append "proposal-" (prs (car counter))))
                                 (list 'source_message_ref (std/field post 'message_ref))
                                 '(required_execution_integration_ref proposer-codex))
                           '(caller-invoke))
              dispatched (abracadabra/trace-stage "invocation_returned")
              outcome (std/field (cwr/read-resource session (cwr/await-outcome session invocation)
                                                  'latest '(caller-invoke)) 'data))
        (if (no (= 200 (std/field outcome 'status_code))) (err 'proposal-turn-failed))
        (std/field
          (std/field (cwr/read-resource session
            (std/field (std/field outcome 'result) 'reply_message_ref)
            'latest '(caller-invoke)) 'data) 'text)))))

(set abracadabra/session-id "/tmp/abracadabra-latency-fixture")
(set bench/session (abracadabra/open))
(abracadabra/propose bench/session "**[00:00:03] me:** Please change the demo heading to Abracadabra Live. 
")
(rbel/write-text "
HISTORY_1_BEGIN
" rbel/stdout)
(rbel/write-text bench/history-text rbel/stdout)
(rbel/write-text "
HISTORY_1_END
" rbel/stdout)
(abracadabra/propose bench/session "**[00:00:08] me:** Also make that heading blue. 
")
(rbel/write-text "
HISTORY_2_BEGIN
" rbel/stdout)
(rbel/write-text bench/history-text rbel/stdout)
(rbel/write-text "
HISTORY_2_END
" rbel/stdout)
(rbel/write-text "KEY_BEGIN
" rbel/stdout)
(rbel/write-text bench/key-text rbel/stdout)
(rbel/write-text "
KEY_END
" rbel/stdout)
```
