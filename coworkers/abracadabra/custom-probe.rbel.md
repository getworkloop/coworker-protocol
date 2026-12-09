# Live custom action

```rbel code=probe
(load "action-fixture.rbel.md")
(set probe/choice (if (= (rbel/getenv "ABRACADABRA_PROVIDER") "apple") 'proposer-apple 'proposer-codex))
(set probe/conversation (abracadabra/open nil "custom-probe" probe/choice))
(let (session thread counter) probe/conversation
  (withs (graph (cadr (cwr/demo-session session))
          invocation (cwr/request-invocation session 'proposer 'propose--work
            '((request_id "custom-live") (input ((text "Please change the heading to Abracadabra Live.")))) '(caller-invoke))
          executor (cwr/open-session 'abracadabra-runtime graph 'proposer probe/choice)
          outcome (cwr/run-invocation executor invocation '(proposal-execute))
          result (std/field (cwr/read-resource session outcome 'latest '(caller-invoke)) 'data))
    (rbel/write-text (prs result) rbel/stdout)))
(apple/shutdown)
(codex-app-server/shutdown)
```
