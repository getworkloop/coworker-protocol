# RBel benchmarks with a 1 ms target

These cases exercise an entire REPL or authorization path. The [authorized graph cases](benchmark-graph.rbel.md) and [public text serialization cases](benchmark-text.rbel.md) share the 1 ms target and its 1 ms reporting buffer.

Run `direnv exec . ./coworkers/rbel-bootstrap/bench.sh 1ms` from the repository root.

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
