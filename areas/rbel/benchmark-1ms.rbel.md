# RBel benchmarks with a 1 ms target

These cases exercise the REPL and a record history lookup. The [authorized graph cases](benchmark-graph.rbel.md) and [public text serialization cases](benchmark-text.rbel.md) share the 1 ms target and its 1 ms reporting buffer.

Run `direnv exec . ./coworkers/rbel-bootstrap/bench.sh 1ms` from the repository root.

## Search a record history

All 128 versions for the requested record are newer than the checkpoint.
Build checkpoint 4,096 from a list before timing the lookup. Run this
case before the REPL submissions load their own evaluator state.

```rbel code
(set history-bound (length (bel/nof (rbel/integer/from-text "4096") t))
     history-newer (rbel/integer/from-text "4097"))
(set history-rows
  (map (bel/nof 128 nil) (fn (_) (list 'inbox history-newer nil nil))))
```

```rbel id=record-history-checkpoint-miss example
(with (ref 'inbox checkpoint history-bound)
  (find history-rows
    (function ((record-ref version readers data))
      (and (= ref record-ref) (<= version checkpoint)))))
=> nil
```

## Read a googol

Parse a 101-digit integer through the source reader. Compare this with
the [eight-digit revision and googol addition](benchmark-0-micro.rbel.md#read-and-increment-large-integers).

```rbel id=integer-read-googol example timing=read-one calls=10
"10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"
=> (lit num foreign integer (foreign-integer "10000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"))
```

## REPL reader and checked submissions

These cases exercise the REPL path from a checked single example through a complete 256-example submission. The reader-only case measures a paste of 2,000 examples.

```rbel id=repl-example-paste example timing=repl-reader lines=2000 calls=10
"ready => ready"
=> ready
```

```rbel id=repl-checked-submission example timing=repl-submit lines=256
"'ready => ready"
=> t
```

```rbel id=repl-checked-single example timing=repl-submit lines=1
"'ready => ready"
=> t
```
