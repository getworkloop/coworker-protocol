# Native profile-guided compilation on merged #95

On Apple Silicon, profile-guided compilation reduced median Dungeon bell latency from **110 to 84 ms** and exit latency from **120 to 95 ms** on the same RBel revision. Both moves and adventure load improved in all five measured pairs. The guided build still exceeded the 20 ms move target and the 1 ms checked-submission target. [Project targets](../../../INTENT.md) · [Original paired replay data](moves/runs.tsv)

| Held-out workload | Stock median | Guided median | Median paired saving |
|---|---:|---:|---:|
| Direct executable initial prompt | 22 ms | 20 ms | 2 ms |
| Adventure load | 9.629 s | 7.726 s | 1.903 s |
| Examine bell | 110 ms | 84 ms | 26 ms |
| Leave crypt | 120 ms | 95 ms | 25 ms |
| Nested argument evaluation | 110.849 µs | 86.118 µs | 23.341 µs |
| One submission of 256 checked examples | 12.764 ms | 10.917 ms | 1.681 ms |

Bell saved 18, 26, 28, 25 and 27 ms in pair order. Exit saved 24, 25, 34, 23 and 27 ms. Each move interval starts with its submitted source and ends when the next prompt returns. The direct initial prompt starts at process launch. Each executable had one excluded prime, then five measured runs with alternating arm order. All twelve terminals matched every phase name, submitted source and rendered output in the frozen fixture. The runner records zero provider calls for this provider-free fixture. Its checkout metadata describes the replay driver. [Raw replay files and checksums](moves/) · [Frozen reference](../merged-main-4a4f8b3/warm-runs/run-0.json) · [Prepared and checked samples](screen.tsv)

## Build and training

Both optimized, uninstrumented releases used source commit `5210e5e1a2683cdb2063be7a95fceefaa3f33841`, Rust 1.100.0, LLVM 23.1.5 and the same generated Rust and startup images. The build kept the default code-generation units. A separate instrumented executable ran two training documents three times each. The synthetic document exercises public lists, sequential bindings and a 64-line checked submission with different text. The zero-nano training file is the frozen #94 version. The official #95 nested-argument and 256-line cases, the new fixed-branch benchmark and both original Dungeon moves were held out. [Build details and SHA-256 values](build.json) · [Synthetic training document](../../../../../../../coworkers/rbel-bootstrap/pgo/training.rbel.md) · [Frozen zero-nano training document](../../../../../../../coworkers/rbel-bootstrap/pgo/training-zero-nano.rbel.md)

Generating Rust, compiling the image builder and generating the images took 27.62 s in total for either route. The stock final compile took 11.38 s. The guided route took 15.50 s to compile the instrumented release, 10.21 s to train it, 0.02 s to merge profiles and 13.98 s to compile the guided release. The incremental cost was **28.33 s per clean release**, excluding acquisition of the pinned tools. At the observed paired savings this equals about 15 adventure loads or 1,100 moves across installations. The guided release compiler reported four missing profile entries, each with a zero discarded-count bound, and no control-flow hash mismatch. [Measured build times and diagnostics](build.json)

## Wider results and rechecks

All 850 workload expectations passed over 85 IDs, five pairs per ID. Stock met 76 targets and guided met 78 in that sweep. Every workload that met its target on stock also met it on guided. The locked eight-cell write crossed below 1 ms in the wider run (1.105 to 0.850 ms) and on repeat (1.080 to 0.848 ms). GM authorization reached 0.999 ms in the wider run and 1.047 ms on repeat, leaving that target unconfirmed. The locked Dungeon read improved from 3.012 to 2.314 ms on repeat. [Raw wider samples](wider.tsv) · [Recheck samples](rechecks.tsv) · [Benchmark inputs and tiers](../../../../../../rbel/benchmark.rbel.md)

The initial screen showed slower integer comparison and eight-item runtime append. Integer comparison improved on both short and long rechecks (1.583 to 1.375 µs and 1.324 to 1.139 µs). Runtime append measured 884 to 983 ns in the initial screen and 952 to 926 ns in the wider run. Integer formatting slowed by 26.4% in the wider run and improved on both rechecks (16.292 to 15.292 µs and 16.024 to 14.092 µs). [Screen samples](screen.tsv) · [Wider samples](wider.tsv) · [Rechecks](rechecks.tsv) · [Extra long recheck cases](inputs/long-rechecks.rbel.md)

The native test harness compiled with the same profile passed all 264 tests in the default AOT configuration. Adding `--test` changed generated control flow. Its compiler emitted 93 profile hash-mismatch warnings, including 44 with positive discarded-count bounds. The real PTY replays and benchmark expectations above exercised the uninstrumented guided release itself. The first cohort covered direct native startup. The packaged release checks below also exercise the ordinary cached launcher. [Test invocation and compiler diagnostics](build.json)

## Reading the evidence

The three benchmark tables store nanoseconds per operation, with the two columns at the same sample index forming one pair. The screen and wider sweep started with stock in odd-numbered pairs. The rechecks started with guided in odd-numbered pairs. The replay table records actual order and millisecond resolution, including both primes. The twelve original JSON files preserve the raw per-phase records, including the harness's post-measurement shutdown status. The benchmark TSVs preserve the numeric values from the raw files exactly. Host-local paths in the checksum manifests were replaced with artifact names. [Replay index](moves/runs.tsv) · [Build manifest](build.json)

## Packaged native build

The [documented native build](../../../../../../../coworkers/rbel-bootstrap/README.md#build-a-profile-guided-native-executable) regenerated its own images and profiles using the two frozen documents. Both training file hashes matched the original experiment. The integration check used a destination directory containing a space and the literal characters `%p`. The executable was the only file left there. The release compiler reported four missing profiles with zero discarded counts and no control-flow hash mismatches. Both declared Nix shells evaluated on Apple Silicon and x86-64 Linux. Runtime verification used an Apple Silicon Mac. [Packaged binary, source and checks](packaged/build-checks.json)

On the six native CLI cases, exit status, stdout and stderr matched stock for reading, branching with a captured binding, short circuiting, mapping, mutation and a reader error. The packaged executable, stock executable and ordinary cached launcher produced the same initial terminal bytes. The standard Wasm test build passed two focused branch tests in each AOT mode. The profile-compiled native test harness passed the two branch tests with AOT disabled. A three-expression CLI probe with AOT disabled exceeded 180 seconds on both native releases. End-to-end results for that mode remain inconclusive. [CLI cases](packaged/exact-release-parity.json) · [Initial prompt](packaged/prompt.json) · [Probe and test configurations](packaged/build-checks.json)

The first five packaged pairs repeated the original measured order. A second five started each measured pair with the opposite executable. File write times at acquisition verified the order, and all 24 terminals matched the frozen reference. Across ten measured pairs, bell fell from **106.5 to 86.5 ms**, exit from **119 to 96 ms**, and adventure load from **9.5545 to 7.996 s**. Every pair improved on all three. Median within-pair savings were **19.5 ms, 24.5 ms and 1.617 s**, respectively. The first five saved 20 ms on bell and 24 ms on exit. The reversed five saved 19 ms and 25 ms. [All ten pairs](packaged/combined.json) · [First order](packaged/same-order/runs.tsv) · [Reverse order](packaged/reverse-order/runs.tsv)

The raw terminal archives contain the original JSON bytes, indexed by SHA-256 in the corresponding run tables. To reproduce the reverse-order check, build stock and guided executables, then run the existing paired driver from the repository root with absolute paths to the executables and a new output directory. The driver creates that directory. [Original-order terminals](packaged/same-order/terminals.zip) · [Reverse-order terminals](packaged/reverse-order/terminals.zip) · [Paired driver](../private-or-tail-transfer/paired-replay-short-shutdown.py)

```sh
python3 projects/rbel-performance/results/dungeon-moves/private-or-tail-transfer/paired-replay-short-shutdown.py \
    /absolute/new/results-directory /absolute/path/to/guided /absolute/path/to/stock
```
