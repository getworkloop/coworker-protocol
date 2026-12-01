# RBel performance experiment log

Record trials as they happen, including failed, inconclusive, and time-limited attempts. Keep raw results or durable links alongside the decision. Use the [experiment protocol](experiment-protocol.md) to decide when to keep a candidate and how to confirm it.

## November 30 unattended pass

**Confirmed on the native reference machine.** The retained changes run the 32-element list walk 4.20× faster and cold evaluation 8.13× faster. Five optimized correctness runs passed. The warm operations, cold launch, and full interactive submission still exceed their project checkpoints. The reader-only paste remains under its 1 ms median budget.

| Workload | Original median | Combined median |
| --- | ---: | ---: |
| cold-startup | 14.62 s | 1.798 s |
| bel-list-traversal-8 | 0.895 s | 0.213 s |
| bel-list-traversal-16 | 1.798 s | 0.428 s |
| bel-list-traversal-32 | 3.570 s | 0.849 s |
| bel-list-allocation | 0.110 s | 23.86 ms |
| bel-string-concatenation-5 | 2.016 s | 0.454 s |
| bel-string-concatenation-25 | 9.050 s | 2.038 s |
| repl-checked-submission | 8.811 s | 2.146 s |
| bel-reader-checked-example | 28.85 ms | 6.59 ms |
| repl-example-paste | 696.7 µs | 689.5 µs |
| bootstrap-closure-calls | 290 ns | 291 ns |
| bootstrap-nested-arguments | 296.1 µs | 299.6 µs |
| suite | 51.42 s | 14.17 s |

The new checked-reader case has three original samples and five confirmation samples. Other medians use five each. Compilation precedes timing. The cold measurement starts the built CLI. Absolute timings are for this machine. [Original ranges](results/baseline-summary.txt) · [Combined ranges](results/confirmation-summary.txt) · [Per-trial samples and diagnostic output](results/screening.log)

**Changes to review.** The private CLI router is commit `904b36e`, single-thread scheduling is `e8317f7`, the Bel template compiler is `5fa87de`, and REPL reader adoption and its benchmark are `cc63fe8`. Production Rust grew by two net lines across the pass. The evaluator, compiler, and reader optimizations are written in Bel.

**Next experiment.** Profile ordinary function application in the loaded evaluator, then try binding fixed symbol parameters directly in Bel for the single-runnable-thread case. Compare the same 32-element walk and longer concatenation against `cc63fe8`. The final checked walk still made 54,589 calls to validate bootstrap parameter lists and 28,060 to expand function syntax. Counts locate repeated work but do not establish its share of elapsed time. Preserve shadowing, mutation, capture, arity errors, scheduling, and the general handler for optional and destructured arguments. For startup, isolate the 1.06 s spent installing Bel definitions. For the REPL, validation still took about 1.51 s of a 2.12 s instrumented submission.

**Reproduce.** From the repository root run `direnv exec . ./coworkers/rbel-bootstrap/bench.sh`. For a focused comparison, build once with `direnv exec . rustc --edition=2021 -O coworkers/rbel-bootstrap/bootstrap.rs -o /tmp/rbel-perf-check`, then run `direnv exec . /tmp/rbel-perf-check --benchmark projects/rbel-performance/results/inputs/traverse.rbel.md`. Use the same checked input for both revisions. The original can consume a copy of the later fixture. [Toolchain](results/toolchain.txt) · [Baseline revision](results/baseline-revision.txt) · [Confirmed revision](results/confirmation-revision.txt)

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

## E03 Serial baseline and profiles

Clean baseline at 21327ec, Mac14,13 (12 logical cores), optimized aarch64 Darwin build. No other RBel test or benchmark executable was running at launch. The 12-hour pass uses one elapsed clock and reserves two hours for confirmation. Run the benchmark-runner shell block under direnv, with its EXIT cleanup copying the two raw timing files before removal. The measured regions and correctness checks are unchanged. See the [toolchain](results/toolchain.txt) and [start time](results/baseline-start.txt). Collect standalone phase timings and warm closure counts after the baseline.

E03 baseline completed in about 13.5 minutes. All five correctness runs passed. The 32-element walk took 3.570 s, longer concatenation 9.050 s, cold startup 14.622 s, and checked REPL submission 8.811 s (medians). Use this baseline for final comparisons. [All medians and ranges](results/baseline-summary.txt), [55 workload measurements](results/baseline-examples.times), [suite samples](results/baseline-suite.times). For diagnostic reproduction apply [the temporary patch](results/diagnostic.patch) at 21327ec, build with rustc --edition=2021 -O, and run the [focused workload document](results/inputs/diag.rbel.md) with --benchmark. The counters include the untimed expectation check. Instrumented elapsed times are diagnostic only.

E03 warm diagnostic: one checked 32-item traversal invoked bootstrap-expand-quasiquote 618,891 times. The 25-character concatenation invoked it 1,570,494 times. The standard REPL sample took 0.91 s to scan, 6.51 s more to finish validation, 0.73 s evaluating and checking examples, and about 0.54 s in remaining submission work. These counts and instrumented boundaries support investigating Bel code generation and the Bel reader separately.

## E04 Private CLI router

Hypothesis: routing in a private bootstrap environment can remove one public initialization per CLI process. Primary workload: cold startup. Keep command selection in Bel and preserve isolation and relative loads. Compare the original command, then check CLI routing, stdout and status on file, stdin, read, eval, and usage paths.

E04 advanced to confirmation. Alternating optimized binaries on the exact cold expression gave original 14.613, 14.380, 14.458 s and candidate 6.574, 6.407, 6.448 s. Median improvement 55.4%. One read-only CLI spot check fell from 8.050 s to 0.027 s. Both versions returned the same value for the trivial expression and the same unbound-name error for private router definitions in the public environment. The startup sample attributed 8.08 s to total command selection. Each of the two full initializations spent about 3.46 s loading Bel and 1.4 s installing document evaluation. The candidate shares the bootstrap construction already used by Rust and keeps command policy in Bel. The private router needs only the bootstrap, list library, and routing definitions. File and REPL paths keep their own document-aware evaluators. Added focused cases for terminal routing and command operands.

## E05 Warm evaluator candidates

Profile repeated closure calls during an already-loaded traversal and concatenation. Screen the following Bel changes separately and retain only confirmed wins: single-pass dynamic binding lookup, direct scheduling for a single runnable thread, and reuse of the existing identity lookup loop. Dynamic shadowing (including nil), scheduler order and lock semantics, and identity versus structural equality are at risk. The 32-element traversal is the primary workload.

E05 screened on E04, whose comparator median was 3.529 s for a 32-item walk. The single-pass binding walk took 3.187 s (9.7% improvement), below the preset 10% threshold. The identity comparison loop took 3.550 s (0.6% slower). Set both aside. With one runnable thread, resuming the evaluator directly and preserving a fresh machine record took 2.993 s (15.2% improvement). Keep that change for confirmation. All three candidates passed the same dynamic shadowing, identity, and scheduler-order checks. Added the single-thread, competing-thread, and lock-order cases to the language suite. The two set-aside patches are in results/trials. Serial timings and checks are in results/screening.log.

## E07 Compile fixed bootstrap syntax templates in Bel

The profile counted over 600,000 recursive transformer calls to process quasiquote templates during one traversal. Test compiling the fixed syntax builders for the bundled apply, or, and case implementations when the runtime loads. Generate fresh syntax each time and leave ordinary user macro expansion dynamic. Compare against E05's scheduler on the original 32-item traversal. Check lexical scope, fresh syntax, unquote effects, input mutation, and public macro redefinition.

E07 advanced. The compiler prototype took 0.863 s (0.842–0.871 s) versus 2.997 s (2.978–3.073 s) on the scheduler revision for the same walk, a 71.2% reduction. Both binaries passed the template probe. Retain its full [fixture](results/inputs/template-checks.rbel.md) and run targeted freshness and control-flow checks in the suite. The ordinary runtime and public quasiquote operators stay dynamic. The bundled apply, or, and case builders now explicitly compile their own fixed templates, so an extension intercepting their former internal calls to quasiquote would no longer see those calls. No additional Rust in this candidate.

## E06 Bel reader validation

The diagnostic located about three quarters of checked submission time in validation. The preexisting reader-only benchmark measures the Rust scanner. Added a separate Bel-reader workload for a checked example. It checks the source, form, expected value, and remaining input. Screen a Bel-only simplification in the reader on the full 256-example submission after the warm evaluator work. Compare the new case on both old and new binaries.

E06 advanced. With compiler templates already enabled, compiling the reader's fixed destructuring syntax improved full 256-example submission from 4.119 s to 2.114 s (48.7%). Reading a single checked example fell from 13.72 ms to 6.48 ms. The original revision took 28.85 ms on the new case. Fresh syntax, missing/extra fields, evaluation exactly once, and helper redefinition passed on both comparison binaries. The first test fixture intentionally replaced the reader helper in one top-level form and waited for a subsequent form to restore it. This interfered with the reader parsing that next form on the unchanged comparator. The corrected fixture replaces, exercises, and restores the helper within one parsed form. It retains all assertions and the original 256-example workload. [REPL checks](results/inputs/repl-template-checks.rbel.md)

## E08 Combined confirmation

Confirmed the stack at `cc63fe8` against `21327ec`. The runner retained raw samples and its binaries after timing. All five native suite runs passed, including the expanded Bel language tests. Seven native/Wasm entry-point comparisons agreed on stdout, stderr, and exit status, including the expected private-name error. Both engines also passed the new checked-reader benchmark. Native full-suite timing fell from 51.42 s to 14.17 s. The two bootstrap guardrail medians moved by +0.3% and +1.2%, with overlapping ranges. [Native and Wasm checks](results/native-wasm-checks.txt) · [60 confirmation workload samples](results/confirmation-examples.times) · [Suite samples](results/confirmation-suite.times)

Interactive verification submitted the same checked example and sent Ctrl+D. The first driver timed out waiting for the launcher after it stopped reading PTY output. With output drained through shutdown, the baseline and candidate both exited, including the candidate run through the repository launcher. [Baseline and candidate terminal sessions](results/terminal-check.txt) · [Launcher check](results/launcher-check.txt)

The final instrumentation was run separately from the five timed samples. On the trivial cold expression, routing took 24 ms, bootstrap core 9 ms, Bel definitions 1.06 s, reader installation 21 ms and document evaluator installation 321 ms. The complete instrumented command took 1.885 s. On the 32-item checked walk, invocations of quote fell from 1,918,003 to 267,284. Lowering fixed templates removed most of those repeated calls. REPL scanning took 0.27 s, validation 1.51 s, evaluation and checking 0.22 s, and the remaining submission work about 0.12 s. The phase data are single diagnostic samples.

## Bel launch example benchmarks

Recorded on December 1 on the Apple Silicon reference machine at `cbf7ab9` with the three new [launch workloads](../../areas/rbel/benchmark.rbel.md#bel-launch-examples). Built once under `direnv exec .` with rustc 1.100.0 and `--edition=2021 -O`, then ran the full benchmark document in five serial processes. Each sample checks the expected result before timing ten evaluations of the prepared expression in the loaded evaluator. The results are milliseconds per evaluation.

| Workload | Run 1 | Run 2 | Run 3 | Run 4 | Run 5 | Median | Range |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `launch-cons-list` | 187.524608 | 186.964246 | 185.650542 | 185.874962 | 185.931413 | 185.931413 | 185.650542–187.524608 |
| `launch-destructure` | 36.063550 | 36.046667 | 36.845458 | 35.747117 | 35.851804 | 36.046667 | 35.747117–36.845458 |
| `launch-apply-or` | 41.026917 | 40.993208 | 44.535496 | 41.897554 | 40.657246 | 41.026917 | 40.657246–44.535496 |

To reproduce, build with `direnv exec . rustc --edition=2021 -O coworkers/rbel-bootstrap/bootstrap.rs -o /tmp/rbel-launch-bench`. Run `direnv exec . /tmp/rbel-launch-bench --benchmark areas/rbel/benchmark.rbel.md` five times. The runner prints seconds per evaluation.

## E16 Restore a bundled Bel startup image

**Prototype, December 1.** Compare with `f780358`. The prebuilt REPL reached its first prompt in 4.854 s over three stock runs. Timers in a temporary build attributed 3.062 s to loading the bundled REPL definitions, 1.366 s to starting the evaluator and 0.356 s to running the scratch setup. About 3.033 s of the REPL load was spent in the Bel reader over 35 forms and 7.5 ms was spent evaluating them. A parser-only diagnostic cut startup to 1.791 s. The project target in this pass is under 10 ms per startup phase excluding I/O.

The prototype ran the existing Bel bootstrap to produce an image of its initialized graph. Each process rebuilt the graph, preserving shared pairs, closures, origins and current static macro expansions. A fresh document context was supplied at restore time. Separate images contain the private CLI router, the `--eval` scratch evaluator, and the REPL evaluator with its session state. The temporary program selected these images with environment variables for the experiment. It did not ship them.

| Seven fresh runs | Median |
| --- | ---: |
| REPL state restore | 0.635 ms |
| REPL command routing | 0.422 ms |
| REPL wall time to prompt, including process and terminal I/O | 10.832 ms |
| Eval command routing | 1.283 ms |
| Eval state restore | 0.491 ms |
| Eval work, including printing the result | 6.994 ms |
| Eval wall time through exit, including process and output I/O | 12.181 ms |

In the REPL-only comparison, stock and restored runs produced the same prompt, checked example and exit transcript after removing diagnostic messages. The optimized executable was compiled before timing. The prototype accepted arbitrary image paths and did not restore compiled closure programs. The integration candidate needs to embed images generated from the same build, preserve the evaluator's mutation behavior, and verify both actual startup paths, source resolution, errors, REPL submissions and Native/Wasm parity. [Prototype patch](results/startup-image/prototype.patch) · [Seven-run transcript](results/startup-image/confirmation.txt)

**Replay.** Apply the prototype patch on `f780358` in a disposable checkout. Put `replay.py` and `confirm.py` from this results directory at the disposable checkout root. Use `direnv exec . rustc --edition=2021 -O coworkers/rbel-bootstrap/bootstrap.rs -o rbel`. Run `direnv exec . python3 replay.py` to generate the REPL image and check its transcript. Run `RBEL_SAVE_ROUTE_IMAGE=router.rbs ./rbel` and `RBEL_SAVE_EVAL_IMAGE=eval.rbs ./rbel` to generate the other two images. Then run `direnv exec . python3 confirm.py` for fresh-process timing. The files and environment variables are diagnostics for this patch.

**Embedded-image probe.** Apply the [second patch](results/startup-image/embed-probe.patch) after generating the three images. Compile with the same command, setting `RBEL_IMAGE_ROUTER`, `RBEL_IMAGE_EVAL` and `RBEL_IMAGE_REPL` to the absolute paths of the generated images in the compiler environment. The executable restores the images from compiled-in bytes. Over seven runs, the median sum of `--eval` timers was 8.934 ms, including printing the result, and the median time to restore the REPL and compute and render its prompt to a sink, plus CLI routing, was 1.465 ms. End-to-end process medians including I/O were 12.177 and 11.023 ms, respectively. The first two eval measurements exceeded 10 ms. A Wasm build of the same probe returned `t` for the same checked eval under Wasmtime. The full runtime and startup-equivalence checks remain pending. [Embedded-image runs](results/startup-image/embedded-confirmation.txt)

**Launcher integration.** The launcher and optimized build now generate snapshots of the bundled initialization using the existing evaluator and embed the three results. Each process restores its own mutable graph and opens its own document context. The graph preserves current compiled-program and macro-expansion revisions. A native regression test mutates a restored closure's shared body and checks that the evaluator sees the edit. On the reference Mac, the launcher uses a resolved Nix store compiler path as its identity. For compilers outside the store it still checks `rustc -vV`.

| REPL startup work | Before | With embedded image |
| --- | ---: | ---: |
| Load bundled REPL definitions | 3,062 ms | Included in the 0.603 ms restore |
| Initialize Bel and the document runtime | 1,366 ms | Included in the 0.603 ms restore |
| Run the scratch setup | 356 ms | Included in the 0.603 ms restore |
| Compute and render the prompt, excluding terminal I/O | About 0.3 ms | 0.298 ms |

Fifteen process pairs gave medians of **1.198 ms** for REPL routing, restoration and prompt preparation and **9.820 ms** for routing, restoration and evaluation of `(id (quote ready) (quote ready))`. REPL samples ranged from 1.153 to 1.587 ms. Eval samples ranged from 9.565 to 13.612 ms, with three at or above 10 ms. In an independent repeat with another 15 pairs, every sample met the target. Eval had an 8.485 ms median (8.319–8.853 ms) and REPL preparation had a 1.180 ms median (1.135–1.298 ms). Timers exclude terminal configuration, working-directory resolution and output writes. The prompt is formatted into a sink and the eval timer includes formatting the result. [First run](results/startup-image/integrated-timings.txt) · [Independent repeat](results/startup-image/integrated-repeat.txt) · [Timing-only patch](results/startup-image/timers.patch)

The uninstrumented launcher produced these process wall-time medians over nine samples. These include process startup, terminal or output I/O and, for the repository launcher, the cache check. The first launcher miss took 10.92 s including compiling and generating the images. Cached launches reused the file in place. [Native transcript and timings](results/startup-image/native-integration.txt)

| Invocation | Optimized executable | Cached launcher |
| --- | ---: | ---: |
| Trivial eval through exit | 12.424 ms | 26.400 ms |
| Idle interactive REPL through the first prompt | 10.998 ms | 25.986 ms |

All five runs of the 27-test native suite and all five workload samples passed. The runner measured 13.164 ms for the checked cold-start invocation, including I/O. Ten native/Wasm process comparisons agreed on stdout, stderr and exit status, including mutation, relative loading and expected errors. The native terminal transcript matched the non-image build for prompt, checked bracketed paste and Ctrl+D. [Full benchmark](results/startup-image/full-benchmark.txt) · [Wasm parity](results/startup-image/wasm-integration.txt)

To repeat the in-process profile, apply the timing-only patch to this implementation in a disposable checkout. Run `direnv exec . coworkers/rbel-bootstrap/build.sh /tmp/rbel-startup-profile`, then run `direnv exec . python3 projects/rbel-performance/results/startup-image/measure-integrated.py /tmp/rbel-startup-profile`. For the standard five-sample suite and workloads, run `direnv exec . coworkers/rbel-bootstrap/bench.sh` on the uninstrumented source.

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
