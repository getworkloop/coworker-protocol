# Adventure graph setup

The owner supplies the stock pack's grants. Scenario data does not select
coworkers or adapters. Adventures can extend their graph after instantiation.

```rbel code=adventure-setup
(namespace text-adventuring)
(define-function setup (ref runtime scenario)
  (list (list 'ref ref) (list 'runtime_ref runtime) '(owner_ref you)
        (list 'parameters (list (list 'scenario scenario)))
        '(execution_grants (((roller/coworker roller/coworker/integration/software) (roller-execute-grant))))
        (list 'grants text-adventuring/required-grants)))
(export setup)
```
