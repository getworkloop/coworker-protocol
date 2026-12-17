# Pack constructor checks

Packs collect coworker resources. Their actions, integrations, and default
routes belong to those coworkers. The constructor returns the declaration
without executing validators or requiring installed adapters.

```rbel code=pack-definition-checks
(require "~@/areas/cwp/roller/pack.rbel.md")
(if (not (identical? roller/pack (cwp/define--pack roller/pack)))
    (error 'pack-constructor-replaced-value))
(define-function pack-definition-check/reject (declaration)
  (if (safe (list (cwp/define--pack declaration))) (error 'invalid-pack-accepted)))
(pack-definition-check/reject nil)
(pack-definition-check/reject '((ref broken) . malformed))
(pack-definition-check/reject (bel/join '(ref duplicate) roller/pack))
(pack-definition-check/reject
  (put 'coworkers (list (list roller/coworker roller/coworker)) roller/pack))
(pack-definition-check/reject (put 'coworkers '((bare-name)) roller/pack))
(pack-definition-check/reject (put 'actions '(nil) roller/pack))
(pack-definition-check/reject (put 'integrations '(nil) roller/pack))
(pack-definition-check/reject (put 'bindings '(nil) roller/pack))
(pack-definition-check/reject (put 'action_bindings '(nil) roller/pack))
(pack-definition-check/reject (put 'resources '(((state ((readers (coworker)))))) roller/pack))
(pack-definition-check/reject (put 'required_grants '(((grant coworker))) roller/pack))
(set pack-definition-check/contract
  (list '(capability roll--die)
        (list 'input_valid (function (input) (error 'constructor-called-input-validator)))
        (list 'output_valid (function (input output) (error 'constructor-called-output-validator)))))
(set pack-definition-check/coworker
  (cwp/define--coworker
    (put 'actions (list (list (list 'roll--die pack-definition-check/contract)))
      (put 'integrations '(((coworker/integration/software uninstalled-adapter action))) roller/coworker))))
(set pack-definition-check/declaration
  (put 'coworkers (list (list pack-definition-check/coworker)) roller/pack))
(if (not (identical? pack-definition-check/declaration
             (cwp/define--pack pack-definition-check/declaration)))
    (error 'pack-constructor-required-execution))
'pack-definition-checks-passed
```
