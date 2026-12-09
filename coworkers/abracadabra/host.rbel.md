# Local Abracadabra host

This host supplies the runtime, providers, grants, and a small client for the
Abracadabra graph. Its provider configuration and selection are local host
behavior; general provider discovery and policy remain future work. This host
registers one integration per adapter; multiple differently configured
integrations using the same adapter need runtime support.

```rbel code=load
(load "../../areas/cwr/runtime.rbel.md")
(load "../../areas/cwr/trace.rbel.md")
(load "../../areas/cwr/adapters/codex.rbel.md")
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
                       (o selected-integration (std/field abracadabra/proposer 'default_integration))
                       (o apple-turn apple/turn))
  (withs (all-preferences (std/field abracadabra/proposer 'integration_preferences)
          overrides (std/field abracadabra/proposer 'integration_instructions)
          factories
            (list
              (list 'codex-response
                (fn (preferences)
                  (if (no (all (fn (entry) (mem (car entry) '(model reasoning-effort))) preferences))
                      (err 'unsupported-provider-preference))
                  (or model-turn
                    (fn (key prompt instructions)
                      (codex-app-server/turn key prompt nil nil nil codex-app-server/progress instructions preferences)))))
              (list 'apple-response
                (fn (preferences)
                  (if preferences (err 'unsupported-provider-preference))
                  apple-turn)))
          adapters
            (cons '(rbel-session session nil)
              (map (fn ((ref adapter mode))
                (let factory (cadr (get adapter factories))
                  (if (no factory) (err 'unavailable-provider-adapter))
                  (list adapter 'provider
                    (cwr/model-provider (factory (std/field all-preferences ref)) session-id
                      (or (std/field overrides ref) (std/field abracadabra/proposer 'instructions))
                      '(proposal-read) '(proposal-reply) cwr/trace))))
                (std/field abracadabra/proposer 'integrations)))
          pack (put 'coworkers
                 (list (map (fn (coworker)
                   (if (id (std/field coworker 'ref) 'proposer)
                       (put 'default_integration (list selected-integration) coworker)
                       coworker)) (std/field abracadabra/pack 'coworkers)))
                 abracadabra/pack)
          graph (cwr/create-graph pack abracadabra/setup adapters)
          session (cwr/open-session 'abracadabra-runtime graph 'user 'user-session)
          creation (cwr/invoke session (cwr/graph-resource-ref graph 'conversations)
                               'create--conversation nil '(caller-invoke))
          outcome (std/field (cwr/read-resource session (cwr/await-outcome session creation)
                                               'latest '(caller-invoke)) 'data))
    (list session (std/field (std/field outcome 'result) 'conversation_ref) (list 0))))
```

```rbel code=propose
(def abracadabra/propose (conversation text)
  (cwr/trace "propose_start")
  (let (session ref counter) conversation
    (let number (xar counter (+ 1 (car counter)))
      (withs (post (cwr/send-message session ref
                     (list (list 'send_id (append "transcript-" (prs (car counter))))
                           (list 'text text)) '(caller-invoke))
              sent (cwr/trace "transcript_saved")
              invocation (cwr/request-invocation session 'proposer 'respond_to--message
                           (list (list 'request_id (append "proposal-" (prs (car counter))))
                                 (list 'source_message_ref (std/field post 'message_ref)))
                           '(caller-invoke))
              dispatched (cwr/trace "invocation_returned")
              outcome (std/field (cwr/read-resource session (cwr/await-outcome session invocation)
                                                  'latest '(caller-invoke)) 'data))
        (if (no (= 200 (std/field outcome 'status_code))) (err 'proposal-turn-failed))
        (std/field
          (std/field (cwr/read-resource session
            (std/field (std/field outcome 'result) 'reply_message_ref)
            'latest '(caller-invoke)) 'data) 'text)))))
```
