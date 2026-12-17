# Coworker constructor checks

Roller carries its dice contract, software integration, default route, and
handler binding. Invalid contracts or connections are rejected before execution.

```rbel code=coworker-definition-checks
(require "~@/areas/cwp/roller/pack.rbel.md")
(if (not (identical? roller/coworker (cwp/define--coworker roller/coworker)))
    (error 'coworker-constructor-replaced-value))
(define-function coworker-check/reject (declaration)
  (if (safe (list (cwp/define--coworker declaration)))
      (error 'invalid-coworker-accepted)))
(coworker-check/reject nil)
(coworker-check/reject (bel/join '(ref duplicate) roller/coworker))
(coworker-check/reject (put 'default_integration '(missing) roller/coworker))
(coworker-check/reject (put 'integrations '(((software adapter invalid-mode))) roller/coworker))
(coworker-check/reject (put 'integrations '(((software adapter action) (software adapter action))) roller/coworker))
(coworker-check/reject
  (put 'actions '(((roll--die ((capability roll--die) (input_valid invalid) (output_valid invalid)))))
    roller/coworker))
(coworker-check/reject
  (put 'action_bindings '(((missing roll--die))) roller/coworker))
(coworker-check/reject
  (put 'action_bindings '(((coworker/integration/software missing))) roller/coworker))
(coworker-check/reject
  (put 'action_bindings '(((coworker/integration/software roll--die invalid))) roller/coworker))
(coworker-check/reject
  (put 'action_bindings
    (list (list (first (record/get roller/coworker 'action_bindings))
                (first (record/get roller/coworker 'action_bindings)))) roller/coworker))
(set coworker-check/minimal-pack
  (cwp/define--pack (list '(ref minimal-roller) (list 'coworkers (list roller/coworker)))))
(if (not (contains? (record/get (cwp/compose--pack coworker-check/minimal-pack) 'capabilities) 'roll--die))
    (error 'coworker-capability-not-derived))
'coworker-definition-checks-passed
```
