# Custom action test fixture

The custom action exercises provider dispatch and validation independently of
Abracadabra's conversation response behavior.

```rbel code=fixture
(load "host.rbel.md")
(set probe/action
  (list '(capability propose--work)
        (list 'input_valid (fn (input) (string (record/get input 'text))))
        (list 'output_valid (fn (input output) (string (record/get output 'text))))))
(set abracadabra/pack
  (put 'capabilities
    (list (append (record/get abracadabra/pack 'capabilities) '(propose--work)))
    (put 'coworkers
      (list (map (fn (coworker)
        (if (id (record/get coworker 'ref) 'proposer)
            (put 'actions (list (list (list 'propose--work probe/action))) coworker)
            coworker)) (record/get abracadabra/pack 'coworkers)))
      abracadabra/pack)))
(set abracadabra/setup
  (put 'grants
    (list (map (fn (grant)
      (if (id (car grant) 'caller-invoke)
          (list (car grant) (cadr grant) (append (caddr grant) '(propose--work)))
          grant)) (record/get abracadabra/setup 'grants)))
    abracadabra/setup))
```
