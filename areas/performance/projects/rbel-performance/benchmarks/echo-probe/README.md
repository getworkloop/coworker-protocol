# Echo benchmarks

From the repository root, run all Echo workloads on the optimized native
evaluator. Redirect to a new file for each revision.

```sh
direnv exec . python3 areas/performance/projects/rbel-performance/benchmarks/echo-probe/measure.py > /tmp/echo.csv
```

The CSV contains milliseconds per operation, including all five samples.
Each document loads its own prepared inputs and checks expected values
before timing. Compare runs on the same idle machine with the same
fixtures, iteration counts and compiler settings. See the
[experiment plan](../../echo-performance.md) for paired comparisons.

| Document | Question |
| --- | --- |
| [CWR records](benchmark-echo-find-record.rbel.md) | Does the exported lookup return the correct version and preserve record identity? |
| [Full scans](benchmark-echo-search.rbel.md) | Can last and missing searches meet 1 ms in the standard suite? |
| [Short controls](benchmark-echo.rbel.md) | What do early exit, reversal and a smaller search cost? |
| [Scaling](benchmark-echo-scaling.rbel.md) | How do length, key values, equality and capture affect a search? |
| [Deep reversal](benchmark-echo-depth.rbel.md) | Can an ordinary list of 5,500 elements reverse successfully? |
| [Closure](bootstrap-test.rbel.md) | Can a Bel function reverse its argument and read the first result? |
| [One reference](benchmark-echo-pack.rbel.md) | What does tagging one message reference cost? |
| [Complete writes](benchmark-echo-turns.rbel.md) | What does packing all three writes cost at turns 1 and 20? |

## Fixture origin

The turn data comes from a fresh local Echo project after 20 identical
`(ask 'echo "hello")` requests. All returned "HELLO". The source was
a development checkout based on `7a0cb2e2` with local changes. The
rbel-log capture binary had SHA-256
`28940753425875daff1a6a6778ce5ab97578994a01d34e04ba64ce061aadf4e6`.

Read the log in position order. The first two entries initialize the
project. Positions 3–5 and 60–62 hold the two sets of writes. For input,
turn each tagged list into a quoted Bel list, restore symbols and integers,
keep strings and map null to nil. For expected output, keep every tag and
convert JSON arrays to Bel arrays. The [packer](pack-setup.rbel.md)
uses the app's packing definition with a local function name. The fixture
contains no dependency on the host or the app at measurement time.

## Continuous durable conversation

From the repository root in the development shell, run one fresh session.
Choose a new output directory for each trial.

```sh
python3 -B areas/performance/projects/rbel-performance/benchmarks/echo-probe/conversation.py \
  --out tmp/echo-1 --turns 1000
```

The [conversation probe](conversation.py) runs `coworkers/bin/rbel run projects/echo`
with an isolated SQLite log. To test a prebuilt host, add
`--host /path/to/rbel-log`. Keep the route consistent across a comparison.
`run.json` identifies the checkout and the file invoked. For launcher runs
its digest covers the launcher script. Record the host build revision,
flags and training inputs separately.

After checking `(coworkers)`, the probe times each request from writing
`(ask 'echo "hello")` through reading its printed reply over pipes. It checks
for `"HELLO"` and flushes one row per successful turn to `turns.csv`. The
SQLite size and host resident memory samples fall outside the timer.
Memory is sampled after turns 1, 10, 20, every hundredth turn and the last
turn. These samples can miss transient peaks.

The probe restarts against the same database and checks the graph checkpoint,
receipt count and complete ordered history. Only a successful restart produces
`summary.json`. An incomplete run leaves the checked prefix, database and
`stderr.log` for diagnosis. Report the last completed turn and exclude that
session from acceptance. One session describes growth across turns. Follow
the [experiment protocol](../../experiment-protocol.md) for repeated trials.
