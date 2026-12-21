# RBel benchmarks with a 20 ms target

Run this tier with `direnv exec . ./coworkers/rbel-bootstrap/bench.sh 20ms`. The executable examples below use an already-built native binary. The runner labels each five-sample median.

| Median | Report label |
| --- | --- |
| At or below 20 ms | meets target |
| Above 20 ms through 25 ms | uses buffer |
| Above 25 ms | exceeds buffer |

## Cold startup

Measure from launching an already-built RBel executable to its exit after loading the bootstrap and evaluating one expression. Use a fresh process for each sample. This captures startup and evaluation with the same generated image as the repository launcher.

```rbel id=cold-startup example timing=cold
(bel/id 'ready 'ready)
=> t
```

## Piped standard input

These native cases run one `rbel --eval` expression in a fresh process.
Each child receives the same input, `a` followed by a newline, on a pipe.
The reported wall-clock time includes process startup, stream reading and
printing. The runner checks the printed result after timing.

```rbel id=bel-stdin-rdc example timing=stdin input=a
(bel/rdc)
=> \a
```

```rbel id=bel-stdin-peek example timing=stdin input=a
(bel/peek)
=> \a
```

```rbel id=bel-stdin-read example timing=stdin input=a
(bel/read)
=> a
```

## Numeric CLI output

Measure fresh CLI invocations from process launch through reading,
evaluation, and printing. The runner compares the exact output bytes
after timing.

```rbel id=cold-print-integer example timing=cold-text
1
=> "1"
```

```rbel id=cold-add-and-print example timing=cold-text
(+ 1 1)
=> "2"
```

```rbel id=cold-read-and-print-decimal example timing=cold-text
1.5
=> "3/2"
```

## Complete Dungeon moves

The same tier includes `examine_bell` and `leave_crypt` from the [provider-free PTY reproducer](../../projects/cwp-launch/repro-dungeon-repl.py). Each timer starts when the driver submits the move and ends at the next prompt. The [workflow tier](benchmark-workflows.md) reports the startup and load phases from that session.
