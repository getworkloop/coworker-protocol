# Host-selected response integration

```rbel code=check
(namespace nil)
(load "action-fixture.rbel.md")
(set probe/preferences (record/get (record/get abracadabra/proposer 'integration_preferences) 'proposer-codex))
(if (no (= (record/get probe/preferences 'model) "gpt-6.1-terra")) (err 'model-preference-lost))
(if (no (id (record/get probe/preferences 'reasoning-effort) 'low)) (err 'effort-preference-lost))
(set probe/override "Apple-specific instructions")
(set probe/declared
  (cwp/define--coworker
    (list '(ref test) (list 'instructions abracadabra/instructions)
          (list 'integrations
            (list (list 'test-apple '(adapter apple-response) '(config)
                        (list 'instructions probe/override))))
          '(default_integration test-apple))))
(if (no (= (record/get (record/get probe/declared 'integration_instructions) 'test-apple) probe/override))
    (err 'integration-instructions-lost))
(set probe/apple-instructions
  (record/get (record/get abracadabra/proposer 'integration_instructions) 'proposer-apple))
(if (or (no probe/apple-instructions) (= probe/apple-instructions abracadabra/instructions))
    (err 'missing-apple-override))
(def probe/codex (key prompt instructions)
  (if (no (= instructions abracadabra/instructions)) (err 'wrong-codex-instructions))
  "codex-route")
(def probe/apple (key prompt instructions)
  (if (no (= instructions probe/apple-instructions)) (err 'wrong-apple-instructions))
  "apple-route")
(set probe/codex-graph (abracadabra/open probe/codex "codex" 'proposer-codex probe/apple))
(set probe/apple-graph (abracadabra/open probe/codex "apple" 'proposer-apple probe/apple))
(if (no (= (abracadabra/propose probe/codex-graph "first") "codex-route")) (err 'wrong-codex-route))
(if (no (= (abracadabra/propose probe/apple-graph "first") "apple-route")) (err 'wrong-apple-route))
(if (no (= (abracadabra/propose probe/codex-graph "second") "codex-route")) (err 'route-changed))
(def probe/custom (conversation integration expected)
  (let (session thread counter) conversation
    (withs (graph (cadr (cwr/resolve--session session))
            invocation (cwr/request--invocation session 'proposer 'propose--work
              '((request_id "custom-1") (input ((text "example")))) '(caller-invoke))
            executor (cwr/open--session 'abracadabra-runtime graph 'proposer integration)
            outcome (cwr/run--invocation executor invocation '(proposal-execute))
            result (record/get (record/get (cwr/read--resource session outcome 'latest '(caller-invoke)) 'data) 'result))
      (if (no (= (record/get result 'text) expected)) (err 'wrong-custom-route)))))
(probe/custom probe/codex-graph 'proposer-codex "codex-route")
(probe/custom probe/apple-graph 'proposer-apple "apple-route")
(let (session thread counter) probe/codex-graph
  (withs (bad (cwr/request--invocation session 'proposer 'propose--work
                 '((request_id "invalid-input") (input ((text 7)))) '(caller-invoke))
          outcome (cwr/await--outcome session bad)
          result (record/get (cwr/read--resource session outcome 'latest '(caller-invoke)) 'data))
    (if (no (= 400 (record/get result 'status_code))) (err 'invalid-input-accepted))))
(def probe/bad-output (key prompt instructions) 7)
(set probe/bad-graph (abracadabra/open probe/bad-output "bad-output"))
(let (session thread counter) probe/bad-graph
  (withs (graph (cadr (cwr/resolve--session session))
          invocation (cwr/request--invocation session 'proposer 'propose--work
              '((request_id "invalid-output") (input ((text "example")))) '(caller-invoke))
          executor (cwr/open--session 'abracadabra-runtime graph 'proposer 'proposer-codex)
          outcome (cwr/run--invocation executor invocation '(proposal-execute))
          result (record/get (cwr/read--resource session outcome 'latest '(caller-invoke)) 'data))
    (if (no (= 500 (record/get result 'status_code))) (err 'invalid-output-accepted))))
(rbel/write-text "routing-check-passed\n" rbel/stdout)
```
