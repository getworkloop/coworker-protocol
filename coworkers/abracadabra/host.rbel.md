# Local Abracadabra host

This host supplies the runtime, providers, grants, and a small client for the
Abracadabra graph. Its provider configuration and selection are local host
behavior; general provider discovery and policy remain future work. This host
registers one integration per adapter; multiple differently configured
integrations using the same adapter need runtime support. Live Codex turns are
pending. Supply a model function or select Apple.

```rbel code=load
(namespace nil)
(load "../../areas/cwr/runtime.rbel.md")
(load "../../areas/cwr/trace.rbel.md")
(load "../../experiments/apple-model-host/apple.rbel.md")
(load "../../areas/cwr/adapters/model-response.rbel.md")
(load "abracadabra-graph.rbel.md")
```

```rbel code=proposal-setup
(set abracadabra/setup
  '((ref abracadabra-instance) (runtime_ref abracadabra-runtime) (owner_ref user) (parameters nil)
    (grants ((caller-invoke user (create--conversation send-message read-resource respond_to--message))
             (proposal-read proposer (read-resource))
             (proposal-reply proposer (reply_to--message))
             (proposal-execute proposer (execute--invocation complete--invocation))))
    (execution_grants (((proposer proposer-codex) (proposal-execute))
                       ((proposer proposer-apple) (proposal-execute))))))
(set abracadabra/session-id 'local)

```

```rbel code=open-conversation
(def abracadabra/open ((o model-turn nil) (o session-id abracadabra/session-id)
                       (o selected-integration (record/get abracadabra/proposer 'default_integration))
                       (o apple-turn apple/turn))
  (withs (all-preferences (record/get abracadabra/proposer 'integration_preferences)
          overrides (record/get abracadabra/proposer 'integration_instructions)
          factories
            (list
              (list 'codex-response
                (fn (preferences)
                  (if (no (all (fn (entry) (mem (car entry) '(model reasoning-effort))) preferences))
                      (err 'unsupported-provider-preference))
                  (or model-turn
                    (fn (key prompt instructions)
                      (err 'codex-turn-pending)))))
              (list 'apple-response
                (fn (preferences)
                  (if preferences (err 'unsupported-provider-preference))
                  apple-turn)))
          adapters
            (cons '(rbel-session session nil)
              (map (record/get abracadabra/proposer 'integrations)
                (fn ((ref adapter mode))
                (let factory (cadr (get adapter factories))
                  (if (no factory) (err 'unavailable-provider-adapter))
                  (list adapter 'provider
                    (cwr/create--model-provider (factory (record/get all-preferences ref)) session-id
                      (or (record/get overrides ref) (record/get abracadabra/proposer 'instructions))
                      '(proposal-read) '(proposal-reply) cwr/trace--event))))))
          pack (put 'coworkers
                 (list (map (record/get abracadabra/pack 'coworkers) (fn (coworker)
                   (if (id (record/get coworker 'ref) 'proposer)
                       (put 'default_integration (list selected-integration) coworker)
                       coworker))))
                 abracadabra/pack)
          graph (cwr/create--graph pack abracadabra/setup adapters)
          session (cwr/open--session 'abracadabra-runtime graph 'user 'user-session)
          creation (cwr/invoke--action session (cwr/get--graph-resource-ref graph 'conversations)
                               'create--conversation nil '(caller-invoke))
          outcome (record/get (cwr/read--resource session (cwr/await--outcome session creation)
                                               'latest '(caller-invoke)) 'data))
    (list session (record/get (record/get outcome 'result) 'conversation_ref) (list 0))))
```

```rbel code=propose
(def abracadabra/propose (conversation text)
  (cwr/trace--event "propose_start")
  (let (session ref counter) conversation
    (let number (xar counter (+ 1 (car counter)))
      (withs (post (cwr/send--message session ref
                     (list (list 'send_id (append "transcript-" (prs (car counter))))
                           (list 'text text)) '(caller-invoke))
              sent (cwr/trace--event "transcript_saved")
              invocation (cwr/request--invocation session 'proposer 'respond_to--message
                           (list (list 'request_id (append "proposal-" (prs (car counter))))
                                 (list 'source_message_ref (record/get post 'message_ref)))
                           '(caller-invoke))
              dispatched (cwr/trace--event "invocation_returned")
              outcome (record/get (cwr/read--resource session (cwr/await--outcome session invocation)
                                                  'latest '(caller-invoke)) 'data))
        (if (no (= 200 (record/get outcome 'status_code))) (err 'proposal-turn-failed))
        (record/get
          (record/get (cwr/read--resource session
            (record/get (record/get outcome 'result) 'reply_message_ref)
            'latest '(caller-invoke)) 'data) 'text)))))
```
