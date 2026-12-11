# Non-tail recursive list copying

Prepared small list, representative of the recursion in JSON control-list
construction. The complete returned list is checked before timing.

```rbel code=setup
(def bench/non-tail-copy (items)
  (if (no items) nil
      (cons (car items) (bench/non-tail-copy (cdr items)))))
(set bench/items '(a b c d e f g h))
```

```rbel id=nontail-copy-8 example calls=10
(bench/non-tail-copy bench/items)
=> (a b c d e f g h)
```
