# RBel performance experiment log

Record trials as they happen, including failed, inconclusive, and time-limited attempts. Keep raw results or durable links alongside the decision. Use the [experiment protocol](experiment-protocol.md) to decide when to keep a candidate and how to confirm it.

## E01 Initial benchmark survey

**Date and status:** November 30, 2026. Completed. Preliminary baseline.

**Method:** Ran `direnv exec . ./coworkers/rbel-bootstrap/bench.sh` on the development Mac. The runner compiled optimized binaries, then ran five suite samples and five samples per workload. Another RBel benchmark process overlapped the run. The exact revision and compiler version were not captured in the run output.

All five correctness suite runs passed. Samples in run order were **69.51, 84.14, 71.35, 77.04, and 52.57 s**. The median was **71.35 s**, with a range of **52.57–84.14 s**. The runner printed these workload summaries. The complete per-workload raw samples were not retained.

| Workload | Median | Range |
| --- | ---: | ---: |
| Cold startup | 15.700 s | 15.624–19.627 s |
| Bootstrap closure calls | 308 ns | 305–481 ns |
| Bootstrap nested arguments | 314.9 µs | 312.1–323.6 µs |
| Bel list traversal, 8 elements | 0.965 s | 0.962–1.121 s |
| Bel list traversal, 16 elements | 1.940 s | 1.915–2.999 s |
| Bel list traversal, 32 elements | 4.012 s | 3.833–5.981 s |
| Bel list allocation | 128.7 ms | 117.5–169.5 ms |
| Bel string concatenation, 5-character prefix | 2.308 s | 2.174–2.904 s |
| Bel string concatenation, 25-character prefix | 9.899 s | 9.763–14.500 s |
| REPL example paste, 2,000 examples | 0.762 ms | 0.745–1.822 ms |
| REPL checked submission, 256 examples | 9.649 s | 9.438–11.732 s |

**Decision:** Use the survey to prioritize work. Collect a clean baseline with the revision, compiler, and raw samples before estimating a patch's effect. [Benchmark definitions](../../areas/rbel/benchmark.rbel.md)

## E02 Startup sample and code inspection

**Status:** Diagnostic. No candidate patch.

- The cold command builds one evaluator for the Bel CLI router and a second for `--eval`. Both start Bel and install the reader. Time those phases separately, then test reusing initialization while preserving the document's bindings and source context. [CLI dispatch](../../coworkers/rbel-bootstrap/bootstrap.rs#L269) · [Bootstrap initialization](../../coworkers/rbel-bootstrap/base.rs#L208)
- A five-second macOS CPU sample of an optimized build with debug symbols during `--eval "(id (quote ready) (quote ready))"` showed evaluator dispatch, list-to-vector conversion, frame handling, and allocation. The command returned `t`. This sampled a cold CLI process. Collect a warm profile before ranking those costs for repeated evaluation.
- Warm traversal time roughly doubled as the list length doubled. Dynamic binding lookup currently maps and filters the expression stack before searching it. A single walk is a candidate if the warm profile supports it. Preserve binding order and shadowing. [Bel lookup](../../areas/rbel/bel.rbel.md#L3259)
- The reader-only paste and full checked submission use different paths. Split the full submission into scan and validation, evaluation and expectation checking, and transcript assembly before choosing a REPL optimization. [REPL submission](../../areas/rbel/repl.rbel.md#L289)

## Trial entry template

Copy this template for each new trial. Start the entry before editing and update it before switching candidates.

- **ID, date, and status:** Planned, running, kept, rejected, inconclusive, or unconfirmed.
- **Hypothesis and budget:** Expected mechanism, primary workload, predicted effect, stop rule, and behavior at risk.
- **Candidate:** Baseline revision, candidate commit or patch, and what changed. For any Rust addition, record why Bel alone is insufficient and what reusable capability it provides.
- **Reproduction:** Machine and load, toolchain, build flags, commands, workload inputs, timing boundaries, sample order, and links to retained output or profiles.
- **Results:** Raw baseline and candidate samples, units, medians, ranges, percent change, guardrail results, and elapsed time.
- **Correctness:** Checks run, results, and anything still unverified. For breakage, capture the original failing workload, baseline behavior, root cause if known, and the result of rerunning the original workload after the fix.
- **Decision and follow-up:** What the evidence supports, where the patch lives, what could change the decision, and the next experiment it suggests.

At the end of each pass, summarize which changes held up under confirmation, which ideas were ruled out under the tested conditions, and which uncertainty is worth the next budget.

## E03 Serial baseline and profiles

Clean baseline at 21327ec, Mac14,13 (12 logical cores), optimized aarch64 Darwin build. No other RBel test or benchmark executable was running at launch. The 12-hour pass uses one elapsed clock and reserves two hours for confirmation. Run the benchmark-runner shell block under direnv, with its EXIT cleanup copying the two raw timing files before removal. The measured regions and correctness checks are unchanged. See the [toolchain](results/toolchain.txt) and [start time](results/baseline-start.txt). Collect standalone phase timings and warm closure counts after the baseline.

## E04 Private CLI router

Hypothesis: routing in a private bootstrap environment can remove one public initialization per CLI process. Primary workload: cold startup. Keep command selection in Bel and preserve isolation and relative loads. Compare the original command, then check CLI routing, stdout and status on file, stdin, read, eval, and usage paths.

## E05 Warm evaluator candidates

Profile repeated closure calls during an already-loaded traversal and concatenation. Screen the following Bel changes separately and retain only confirmed wins: single-pass dynamic binding lookup, direct scheduling for a single runnable thread, and reuse of the existing identity lookup loop. Dynamic shadowing (including nil), scheduler order and lock semantics, and identity versus structural equality are at risk. The 32-element traversal is the primary workload.

E03 baseline completed in about 13.5 minutes. All five correctness runs passed. The 32-element walk took 3.570 s, longer concatenation 9.050 s, cold startup 14.622 s, and checked REPL submission 8.811 s (medians). Use this baseline for final comparisons. [All medians and ranges](results/baseline-summary.txt), [55 workload measurements](results/baseline-examples.times), [suite samples](results/baseline-suite.times). For diagnostic reproduction apply [the temporary patch](results/diagnostic.patch) at 21327ec, build with rustc --edition=2021 -O, and run the [focused workload document](results/inputs/diag.rbel.md) with --benchmark. The counters include the untimed expectation check. Instrumented elapsed times are diagnostic only.
