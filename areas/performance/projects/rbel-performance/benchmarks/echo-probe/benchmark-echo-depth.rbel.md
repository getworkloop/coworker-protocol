# Long list reversal

A standalone reproduction for the evaluation depth failure during Echo
history scans. Build 5,500 cells iteratively so setup needs no reversal.
The expected result remains a successful reversal even on builds that
currently fail. Keep this outside the latency buckets until it passes.

```rbel code=setup
(namespace nil)
(set bench/deep '(oldest))
(repeat 54 (repeat 100 (push 'row bench/deep)))
(repeat 99 (push 'row bench/deep))
```

```rbel id=echo-rev-5500 example
(car (reverse bench/deep))
=> oldest
```
