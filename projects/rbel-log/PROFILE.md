# Echo latency

On a warm development build, the first interactive `(ask 'echo "hello")`
took **288 ms** through `rbel run`. Two costs dominate at different points.
Tagging values for storage dominates the first exchange. Finding pending
work gets more expensive as the conversation grows.

These figures describe the original single-writer runner. The current probe
times two appends per turn. The first batches the post and admission, and
the second records the reply. Memory mode stages changes without SQLite.

## Measurements

Local medians in milliseconds, three fresh projects per mode. Each turn
adds a request and a reply. [Individual samples](https://github.com/getworkloop/coworker-protocol/blob/b57f9285cc94490506b5ea952db8d0d26199a54f/projects/rbel-log/echo-profile.csv) include
all 20 turns. Each column is a separate median.

| Turn | Memory | Durable | Instrumented durable | Pending work | Pack | JSON | SQLite host |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 1 | 49 | 288 | 283 | 16 | 219 | 0.36 | 2.01 |
| 10 | 143 | 449 | 425 | 101 | 270 | 0.39 | 2.14 |
| 20 | 325 | 674 | 714 | 292 | 353 | 0.79 | 2.55 |

Memory disconnects the graph writer after normal setup. Durable keeps it
attached. Both time the entire form including evaluation and printing.
The last four columns come from the instrumented run. Markers add some
overhead. Other work includes sending, admission and completion.

- [The runner](runner.rbel.md) checks Echo twice and Mirror once. Each
  [pending-work lookup](../../areas/cwr/runtime.rbel.md#L577) reverses the
  history and rechecks the current state of matching past admissions.
  Each current-state lookup searches the version list again. This gives
  quadratic work for a growing history of completed Echo requests.
- At the measured revision, packing walked Bel values and added type tags. The
  conversation records include a growing list of message references.
  JSON measures encoding the tagged data. The SQLite host time includes
  request parsing, checking the log position, insertion and commit.
  Times sum the three writes within each request. The CSV also separates
  writer preparation, the host call boundary and return from the writer.
  The current [log codec](log.rbel.md#preserve-data) performs both steps in
  one host call. New runs leave Pack blank and report the total in JSON.
- Separate probes after turn one in memory took 0.61 ms for the Echo
  transform, 1.18 ms for authorization and 1.79 ms for a conversation read
  including authorization. These include evaluator entry and printing.
  The two empty worker checks are also independent probes.
- The first prompt took 1,343 ms via the launcher and 1,131 ms via the
  prebuilt host. Both used fresh databases. The terminal emitted an
  `stty` warning during testing. All measured prompts, replies and exits
  succeeded.

## Longer histories

One continuous memory run took 1.66 seconds on turn 50. For longer tests,
[the history probe](history_probe.py) expands three commits from a real
Echo exchange into a temporary in-memory graph. It adjusts references,
checkpoints, retry keys and conversation lists. It checks the checkpoint,
message count and receipt count before timing one real request over a pipe.
Setup time is excluded. These are single samples with synthetic prior
history. They do not measure replay or guarantee an exact failure threshold.

| Prior exchanges | Reply message number | Time with writer disabled |
| ---: | ---: | ---: |
| 19 | 40 | 336 ms |
| 99 | 200 | 5.83 s |
| 199 | 400 | 27.39 s |
| 499 | 1,000 | Bootstrap evaluation depth exceeded |

A separate check with 499 prior exchanges succeeded through message ID
creation, send and invocation admission. Evaluating just
`(rev (cadr (cwr/get--graph-state runner/graph)))` then hit the evaluator
depth limit. This is the reversal in `next--response`. Run the last command
below with `--reversal` to isolate it.

## Reproduce

From the repository root in the development shell, run the profiler first
to warm the host build. The last command probes the previous failure threshold.

```sh
python3 projects/rbel-log/profile_echo.py > /tmp/echo-timings.csv
python3 projects/rbel-log/history_probe.py 19
python3 projects/rbel-log/history_probe.py 99
python3 projects/rbel-log/history_probe.py 199
python3 projects/rbel-log/history_probe.py 499
```

For a quick check with an existing build, pass
`--runs 1 --turns 2 --modes ram disk timed` to the profiler.
