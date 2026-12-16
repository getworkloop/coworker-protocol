# Local Abracadabra host

This host supplies the runtime, providers, grants, and a small client for the
Abracadabra graph. Its provider configuration and selection are local host
behavior; general provider discovery and policy remain future work. This host
registers one integration per adapter; multiple differently configured
integrations using the same adapter need runtime support. Live Codex turns are
pending. Supply a model function or select Apple.

```rbel code=load
(namespace abracadabra)
(require "~@/areas/cwr/runtime.rbel.md")
(require "~@/areas/cwr/trace.rbel.md")
(require "~@/experiments/apple-model-host/apple.rbel.md")
(require "~@/areas/cwr/adapters/model-response.rbel.md")
(require "abracadabra-graph.rbel.md")
```

```rbel code=proposal-setup
(set setup
  '((ref abracadabra-instance) (runtime_ref abracadabra-runtime) (owner_ref user) (parameters nil)
    (grants ((caller-invoke user (create--conversation send-message read-resource respond_to--message))
             (proposal-read proposer (read-resource))
             (proposal-reply proposer (reply_to--message))
             (proposal-execute proposer (execute--invocation complete--invocation))))
    (execution_grants (((proposer proposer-codex) (proposal-execute))
                       ((proposer proposer-apple) (proposal-execute))))))
(set session-id 'local)

(export setup)
(export session-id)
```

```rbel code=open-conversation
(define-function open ((optional model-turn nil) (optional session-id abracadabra/session-id)
                       (optional selected-integration (record/get abracadabra/proposer 'default_integration))
                       (optional apple-turn apple/turn))
  (with (all-preferences (record/get abracadabra/proposer 'integration_preferences)
          overrides (record/get abracadabra/proposer 'integration_instructions)
          factories
            (list
              (list 'codex-response
                (function (preferences)
                  (if (not (all? preferences (function (entry) (contains? '(model reasoning-effort) (first entry)))))
                      (error 'unsupported-provider-preference))
                  (or model-turn
                    (function (key prompt instructions)
                      (error 'codex-turn-pending)))))
              (list 'apple-response
                (function (preferences)
                  (if preferences (error 'unsupported-provider-preference))
                  apple-turn)))
          adapters
            (prepend (map (record/get abracadabra/proposer 'integrations)
                (function ((ref adapter mode))
                (let factory (second (get adapter factories))
                  (if (not factory) (error 'unavailable-provider-adapter))
                  (list adapter 'provider
                    (cwr/create--model-provider (factory (record/get all-preferences ref)) session-id
                      (or (record/get overrides ref) (record/get abracadabra/proposer 'instructions))
                      '(proposal-read) '(proposal-reply) cwr/trace--event)))))
              '(rbel-session session nil))
          pack (put 'coworkers
                 (list (map (record/get abracadabra/pack 'coworkers) (function (coworker)
                   (if (identical? (record/get coworker 'ref) 'proposer)
                       (put 'default_integration (list selected-integration) coworker)
                       coworker))))
                 abracadabra/pack)
          graph (cwr/create--graph pack (record/get setup 'owner_ref) setup adapters)
          session (cwr/open--session graph 'user 'user-session)
          creation (cwr/invoke--action session (cwr/get--graph-resource-ref graph 'conversations)
                               'create--conversation nil '(caller-invoke))
          outcome (cwr/read--resource session (cwr/await--outcome session creation) '(caller-invoke)))
    (list session (record/get (record/get outcome 'result) 'conversation_ref) (list 0))))
(export open)
```

```rbel code=propose
(define-function propose (conversation text)
  (cwr/trace--event "propose_start")
  (let (session ref counter) conversation
    (let number (bel/xar counter (+ 1 (first counter)))
      (with (post (cwr/send--message session ref
                     (list (list 'send_id (append "transcript-" (to-text (first counter))))
                           (list 'text text)) '(caller-invoke))
              sent (cwr/trace--event "transcript_saved")
              invocation (cwr/request--invocation session 'proposer 'respond_to--message
                           (list (list 'request_id (append "proposal-" (to-text (first counter))))
                                 (list 'source_message_ref (record/get post 'message_ref)))
                           '(caller-invoke))
              dispatched (cwr/trace--event "invocation_returned")
              outcome (cwr/read--resource session (cwr/await--outcome session invocation) '(caller-invoke)))
        (if (not (= 200 (record/get outcome 'status_code))) (error 'proposal-turn-failed))
        (record/get
          (cwr/read--resource session
            (record/get (record/get outcome 'result) 'reply_message_ref) '(caller-invoke)) 'text)))))
(export propose)
```
