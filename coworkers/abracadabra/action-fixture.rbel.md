# Custom action test fixture

The custom action exercises provider dispatch and validation independently of
Abracadabra's conversation response behavior.

```rbel code=fixture
(namespace nil)
(require "host.rbel.md")
(set probe/action
  (list '(capability propose--work)
        (list 'input_valid (fn (input) (string? (record/get input 'text))))
        (list 'output_valid (fn (input output) (string? (record/get output 'text))))))
(set abracadabra/pack
  (put 'capabilities
    (list (append (record/get abracadabra/pack 'capabilities) '(propose--work)))
    (put 'coworkers
      (list (map (record/get abracadabra/pack 'coworkers) (fn (coworker)
        (if (identical? (record/get coworker 'ref) 'proposer)
            (put 'actions (list (list (list 'propose--work probe/action))) coworker)
            coworker))))
      abracadabra/pack)))
(set abracadabra/setup
  (put 'grants
    (list (map (record/get abracadabra/setup 'grants) (fn (grant)
      (if (identical? (first grant) 'caller-invoke)
          (list (first grant) (second grant) (append (third grant) '(propose--work)))
          grant))))
    abracadabra/setup))
```
