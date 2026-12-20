# Live custom action

The caller asks the proposer to change a heading through the
[custom action](action-fixture.rbel.md). Set `ABRACADABRA_PROVIDER`
to `apple` to select the Apple integration. Other values select the
Codex integration. The program prints the outcome the caller can read.

```rbel code=probe
(namespace nil)
(require "action-fixture.rbel.md")
(set probe/choice (if (= (rbel/getenv "ABRACADABRA_PROVIDER") "apple") 'proposer-apple 'proposer-codex))
(set probe/conversation (abracadabra/open nil "custom-probe" probe/choice))
(let (session thread counter) probe/conversation
  (with (graph (second (cwr/resolve--session session))
          invocation (cwr/request--invocation session 'proposer 'propose--work
            '((request_id "custom-live") (input ((text "Please change the heading to Abracadabra Live.")))) '(caller-invoke))
          executor (cwr/open--session graph 'proposer probe/choice)
          outcome (cwr/run--invocation executor invocation '(proposal-execute))
          result (cwr/read--resource session outcome '(caller-invoke)))
    (rbel/write-text (to-text result) rbel/stdout)))
(apple/shutdown)
```
