# Live custom action

```rbel code=probe
(namespace nil)
(require "action-fixture.rbel.md")
(set probe/choice (if (= (rbel/getenv "ABRACADABRA_PROVIDER") "apple") 'proposer-apple 'proposer-codex))
(set probe/conversation (abracadabra/open nil "custom-probe" probe/choice))
(let (session thread counter) probe/conversation
  (withs (graph (second (cwr/resolve--session session))
          invocation (cwr/request--invocation session 'proposer 'propose--work
            '((request_id "custom-live") (input ((text "Please change the heading to Abracadabra Live.")))) '(caller-invoke))
          executor (cwr/open--session graph 'proposer probe/choice)
          outcome (cwr/run--invocation executor invocation '(proposal-execute))
          result (cwr/read--resource session outcome '(caller-invoke)))
    (rbel/write-text (to-text result) rbel/stdout)))
(apple/shutdown)
```
