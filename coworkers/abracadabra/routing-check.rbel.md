# Host-selected response integration

Which instructions reach the proposer when the host selects Apple?
The check first reads the declared preferences. Local functions then
stand in for Codex and Apple. Each rejects the wrong instructions
and returns a distinct label so a routing mistake is visible.

The [custom action](action-fixture.rbel.md) also checks who supplied
invalid data. A caller sending a number instead of text gets 400.
A provider returning a number instead of text produces 500.

```rbel code=check
(namespace nil)
(require "action-fixture.rbel.md")
(set probe/preferences (record/get (record/get abracadabra/proposer 'integration_preferences) 'proposer-codex))
(if (not (= (record/get probe/preferences 'model) "gpt-6.1-terra")) (error 'model-preference-lost))
(if (not (identical? (record/get probe/preferences 'reasoning-effort) 'low)) (error 'effort-preference-lost))
(set probe/override "Apple-specific instructions")
(set probe/declared
  (cwp/define--coworker
    (list '(ref test) (list 'instructions abracadabra/instructions)
          (list 'integrations
            (list (list 'test-apple '(adapter apple-response) '(config)
                        (list 'instructions probe/override))))
          '(default_integration test-apple))))
(if (not (= (record/get (record/get probe/declared 'integration_instructions) 'test-apple) probe/override))
    (error 'integration-instructions-lost))
(set probe/apple-instructions
  (record/get (record/get abracadabra/proposer 'integration_instructions) 'proposer-apple))
(if (or (not probe/apple-instructions) (= probe/apple-instructions abracadabra/instructions))
    (error 'missing-apple-override))
(define-function probe/codex (key prompt instructions)
  (if (not (= instructions abracadabra/instructions)) (error 'wrong-codex-instructions))
  "codex-route")
(define-function probe/apple (key prompt instructions)
  (if (not (= instructions probe/apple-instructions)) (error 'wrong-apple-instructions))
  "apple-route")
(set probe/codex-graph (abracadabra/open probe/codex "codex" 'proposer-codex probe/apple))
(set probe/apple-graph (abracadabra/open probe/codex "apple" 'proposer-apple probe/apple))
(if (not (= (abracadabra/propose probe/codex-graph "first") "codex-route")) (error 'wrong-codex-route))
(if (not (= (abracadabra/propose probe/apple-graph "first") "apple-route")) (error 'wrong-apple-route))
(if (not (= (abracadabra/propose probe/codex-graph "second") "codex-route")) (error 'route-changed))
(define-function probe/custom (conversation integration expected)
  (let (session thread counter) conversation
    (with (graph (second (cwr/resolve--session session))
            invocation (cwr/request--invocation session 'proposer 'propose--work
              '((request_id "custom-1") (input ((text "example")))) '(caller-invoke))
            executor (cwr/open--session graph 'proposer integration)
            outcome (cwr/run--invocation executor invocation '(proposal-execute))
            result (record/get (cwr/read--resource session outcome '(caller-invoke)) 'result))
      (if (not (= (record/get result 'text) expected)) (error 'wrong-custom-route)))))
(probe/custom probe/codex-graph 'proposer-codex "codex-route")
(probe/custom probe/apple-graph 'proposer-apple "apple-route")
(let (session thread counter) probe/codex-graph
  (with (bad (cwr/request--invocation session 'proposer 'propose--work
                 '((request_id "invalid-input") (input ((text 7)))) '(caller-invoke))
          outcome (cwr/await--outcome session bad)
          result (cwr/read--resource session outcome '(caller-invoke)))
    (if (not (= 400 (record/get result 'status_code))) (error 'invalid-input-accepted))))
(define-function probe/bad-output (key prompt instructions) 7)
(set probe/bad-graph (abracadabra/open probe/bad-output "bad-output"))
(let (session thread counter) probe/bad-graph
  (with (graph (second (cwr/resolve--session session))
          invocation (cwr/request--invocation session 'proposer 'propose--work
              '((request_id "invalid-output") (input ((text "example")))) '(caller-invoke))
          executor (cwr/open--session graph 'proposer 'proposer-codex)
          outcome (cwr/run--invocation executor invocation '(proposal-execute))
          result (cwr/read--resource session outcome '(caller-invoke)))
    (if (not (= 500 (record/get result 'status_code))) (error 'invalid-output-accepted))))
(rbel/write-text "routing-check-passed\n" rbel/stdout)
```
