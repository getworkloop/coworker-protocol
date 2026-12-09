# Check the CWR coworker's action

```rbel code=check
(load "fixture.rbel.md")
(context-check/require
  (and (id 'delivery-outcome-unknown
           (cwr/adapter-failure-reason (cwr/adapters/codex/map-failure 'codex-delivery-outcome-unknown) 'fallback))
       (id 'working-context-unavailable
           (cwr/adapter-failure-reason (cwr/adapters/codex/map-failure 'codex-working-context-unavailable) 'fallback))
       (id 'delivery-capacity-exceeded
           (cwr/adapter-failure-reason (cwr/adapters/codex/map-failure 'request-exceeds-codex-delivery-capacity) 'fallback))
       (id 'execution-interrupted
           (cwr/adapter-failure-reason (cwr/adapters/codex/map-failure 'codex-turn-interrupted) 'fallback))
       (id 'execution-failed
           (cwr/adapter-failure-reason (cwr/adapters/codex/map-failure 'codex-turn-failed) 'fallback))
       (id 'result-unavailable
           (cwr/adapter-failure-reason (cwr/adapters/codex/map-failure 'codex-completed-without-reply) 'fallback))
       (id 'fallback (cwr/adapter-failure-reason 'unexpected-error 'fallback))
       (id 'fallback (cwr/adapter-failure-reason '(adapter-failure unrecognized) 'fallback)))
  'adapter-failure-mapping-invalid)
(context-check/post "old" "ARCHIVE")
(set context-check/source (context-check/post "new" "Read archive"))
(let recent (cwr/read-recent-records context-check/reader (list context-check/source) 1
               (caddr context-check/source) '(reader-grant))
  (context-check/require
    (and (= context-check/source (std/field (car recent) 'ref))
         (= "Read archive" (std/field (std/field (car recent) 'data) 'text)))
    'recent-record-not-returned-as-data))
(set context-check/parent (std/field (cwr/demo-admit-response context-check/graph 'player 'reader 'reader-codex
  (list '(request_id "check") (list 'source_message_ref context-check/source))
  '(respond_to--message player "check")) 'invocation_ref))
(let result (cwr/adapters/codex/dispatch-tool-call context-check/reader context-check/parent nil '(reader-grant) nil nil
               "cwr.browse_conversation" "call" '(object ("index" 1)))
  (context-check/require (and (car result) (context-check/contains (cadr result) "ARCHIVE"))
                         (list 'browse-failed result)))
(let denied (cwr/adapters/codex/dispatch-tool-call context-check/reader context-check/parent nil '(player-grant) nil nil
               "cwr.browse_conversation" "denied" '(object ("index" 1)))
  (context-check/require (no (car denied)) 'browse-without-read-grant-succeeded))
(let parent (context-check/read context-check/reader context-check/parent 'reader-grant)
  (let child (car (std/field parent 'delegated_invocation_refs))
    (let action (context-check/read context-check/reader child 'reader-grant)
      (context-check/require
        (and (id 'cwr (std/field action 'target_ref))
             (= context-check/parent (std/field action 'parent_invocation_ref)))
        'cwr-action-provenance-missing))))
(let forged (cwr/request-invocation context-check/reader 'cwr 'browse_conversation
               (list '(request_id "forged-parent") '(parent_invocation_ref unrelated)
                     (list 'input (list (list 'parent context-check/parent) '(index 1))))
               '(reader-grant))
  (let executor (cwr/open-session 'local-context-check context-check/graph 'cwr 'cwr-software)
    (let outcome-ref (cwr/run-invocation executor forged '(cwr-grant))
      (context-check/require
        (= 500 (std/field (context-check/read context-check/reader outcome-ref 'reader-grant)
                          'status_code))
        'forged-parent-succeeded))))
(context-check/report "Verified CWR browsing uses the caller's read grant")
(codex-app-server/shutdown)
```
