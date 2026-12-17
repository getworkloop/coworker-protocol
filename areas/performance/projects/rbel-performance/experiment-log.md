# RBel performance experiment log

## Integer interchange hill climb

The current trials, baselines, measurements, and decisions are recorded in
[integer interchange experiments](results/integer-hill-climb/experiments.md).
The later [second](results/integer-hill-climb/experiments-2.md) and
[third](results/integer-hill-climb/experiments-3.md) batches continue the
measurements on the stacked changes.

Record trials as they happen, including failed, inconclusive, and time-limited attempts. Keep raw results or durable links alongside the decision. Use the [experiment protocol](experiment-protocol.md) to decide when to keep a candidate and how to confirm it.

## December 7 proposal text serialization coverage

**Status:** Diagnostic investigation and benchmark coverage. No runtime candidate or model call.

The supplied post-#104 Abracadabra trace attributes 20.191 s to second-batch history serialization and 2.576 s to its thread key, before a 4.289 s adapter/model interval. The small existing printing cases missed public `prs` on records containing strings. A provider-free graph capture with a fixed synthetic reply reproduces the shapes on main `ab90658`.

Seven new cases in [benchmark-text.rbel.md](../../../rbel/benchmark-text.rbel.md) join the `1ms` bucket. They check full literal outputs for a root string, nested-string growth, the thread key, and one/three-message histories, with a standalone formatter control. [Method, source mechanism, and reproduction](results/proposal-printing/README.md) · [Five-sample evidence](results/proposal-printing/stock/summary.json)

**Decision:** Keep these guardrails and investigate the public printer path before general VM changes for this workload. The fast tree helper declines nested strings; fallback character output repeatedly appends to a queue. CPU/allocation attribution and any candidate speedup remain unmeasured. Full-history retransmission is a separate application scaling concern.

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

**Decision:** Use the survey to prioritize work. Collect a clean baseline with the revision, compiler, and raw samples before estimating a patch's effect. [Benchmark definitions](../../../rbel/benchmark.rbel.md)

## E02 Startup sample and code inspection

**Status:** Diagnostic. No candidate patch.

- The cold command builds one evaluator for the Bel CLI router and a second for `--eval`. Both start Bel and install the reader. Time those phases separately, then test reusing initialization while preserving the document's bindings and source context. [CLI dispatch](../../../../coworkers/rbel-bootstrap/bootstrap.rs#L269) · [Bootstrap initialization](../../../../coworkers/rbel-bootstrap/base.rs#L208)
- A five-second macOS CPU sample of an optimized build with debug symbols during `--eval "(id (quote ready) (quote ready))"` showed evaluator dispatch, list-to-vector conversion, frame handling, and allocation. The command returned `t`. This sampled a cold CLI process. Collect a warm profile before ranking those costs for repeated evaluation.
- Warm traversal time roughly doubled as the list length doubled. Dynamic binding lookup currently maps and filters the expression stack before searching it. A single walk is a candidate if the warm profile supports it. Preserve binding order and shadowing. [Bel lookup](../../../rbel/bel.rbel.md#L3259)
- The reader-only paste and full checked submission use different paths. Split the full submission into scan and validation, evaluation and expectation checking, and transcript assembly before choosing a REPL optimization. [REPL submission](../../../rbel/repl.rbel.md#L289)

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

Recorded on December 1 on the Apple Silicon reference machine at `cbf7ab9` with the three new [launch workloads](../../../rbel/benchmark.rbel.md#bel-launch-examples). Built once under `direnv exec .` with rustc 1.100.0 and `--edition=2021 -O`, then ran the full benchmark document in five serial processes. Each sample checks the expected result before timing ten evaluations of the prepared expression in the loaded evaluator. The results are milliseconds per evaluation.

| Workload | Run 1 | Run 2 | Run 3 | Run 4 | Run 5 | Median | Range |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| `launch-cons-list` | 187.524608 | 186.964246 | 185.650542 | 185.874962 | 185.931413 | 185.931413 | 185.650542–187.524608 |
| `launch-destructure` | 36.063550 | 36.046667 | 36.845458 | 35.747117 | 35.851804 | 36.046667 | 35.747117–36.845458 |
| `launch-apply-or` | 41.026917 | 40.993208 | 44.535496 | 41.897554 | 40.657246 | 41.026917 | 40.657246–44.535496 |

To reproduce, build with `direnv exec . rustc --edition=2021 -O coworkers/rbel-bootstrap/bootstrap.rs -o /tmp/rbel-launch-bench`. Run `direnv exec . /tmp/rbel-launch-bench --benchmark areas/rbel/benchmark.rbel.md` five times. The runner prints seconds per evaluation.

## Follow-up after PR #2

Five experiments tested ordinary calls, equality, evaluator dispatch, list copying and the VM's argument representation against `02f94f0`. The 10% screening threshold and the correctness checks ruled out all five. The two fastest prototypes changed results for valid programs. The follow-up keeps the three new benchmark cases, regression tests and replayable evidence. The first pass's production changes merged in [PR #2](https://github.com/getworkloop/coworker-protocol/pull/2) at `2e25b18`.

| New workload on the PR code | Native time per operation | Measurement |
| --- | ---: | --- |
| Public call returning its second argument | 18.16 ms | One warmed sample of ten calls |
| Public append of eight items to a dotted tail | 1.925 s | One warmed call |
| Same append inside the bootstrap runtime | 155.5 µs | One warmed sample of 1,000 calls with prepared arguments |

These smoke samples use different entry points. They locate a large gap between public evaluation and runtime execution. A diagnostic of the two-parameter call counted 5,813 quote dispatches, 3,491 conditional dispatches and 618 function-syntax expansions during **one evaluation and its expectation check**. Quote dispatches include cache hits. The counters were disabled for the subsequent timed calls. [New append samples on all three builds](results/append/new-benchmark-samples.txt) · [Call profile and measurement window](results/argument-binding/public-call-profile.txt)

**Final verification.** At `8222318`, all 26 optimized native tests passed. Native and Wasm matched on stdout, stderr and exit status for all ten append and VM fixtures, including error cases. The [three new benchmarks](results/inputs/follow-up-benchmarks.rbel.md) returned their expected results on both engines. One smoke sample on native put the public call at 17.49 ms, public append at 1.943 s and runtime append at 155.3 µs. On Wasm these were 17.91 ms, 2.023 s, and 154.8 µs. No follow-up runtime candidate qualified for a five-sample confirmation. [Verification transcript and revision](results/follow-up-verification.txt)

**Next experiment.** Sample the warmed public two-parameter call in its timed region with the expectation check excluded. Separate time spent expanding fresh function syntax, looking up names and advancing the evaluator. Use that breakdown to choose the next change. The current counts show how often those paths run, and the unsuccessful binding trials show why elapsed time on the original workload should decide.

## E09 Single-threaded flat argument binding

**Rejected.** No production evaluator changes were retained. E09 ran on November 30 from approximately 21:56 to 22:08 Eastern. Each screen alternated optimized binaries on the same machine with three samples per revision and the same checked inputs. The comparator was `02f94f0`. The primary benchmark was the 32-element traversal. The 25-character concatenation was secondary. The advance threshold was a 10% improvement or crossing a project checkpoint, with correctness required.

| Trial | Traversal baseline → candidate | Concatenation baseline → candidate | Decision |
| --- | ---: | ---: | --- |
| Bind ordinary symbols in `applylit` | 838 → 640 ms (23.6%) | 2.001 → 1.469 s (26.6%) | Rejected. A list or suffix beginning with `lit` must signal `literal-parm`. |
| Add a guard for literal patterns | 831 → 642 ms (22.8%) | 1.998 → 1.478 s (26.0%) | Rejected. An installed `okparms` validator could be bypassed. |
| Start binding continuations directly with a single runnable thread | 830 → 767 ms (7.6%) | 1.994 → 1.829 s (8.3%) | Rejected. Below threshold and a custom `mev` observed the wrong initial result stack. |

The third trial preserved the `okparms`, `applyclo`, `pass`, and `destructure` entry points and yielded before binding with another runnable thread. The single-thread path still skipped an observable scheduling step. Future binding work should first measure the cost inside the installed handlers separately from the cost of dispatching to them. [First trial and samples](results/argument-binding/rejected-screening.txt) · [Literal guard samples](results/argument-binding/validator-bypass-screening.txt) · [Continuation samples](results/argument-binding/screening.txt) · [Literal failure](results/argument-binding/literal-repro.txt) · [Runtime overrides](results/argument-binding/hook-repros.txt)

Kept a public benchmark calling a named two-parameter Bel closure, language examples for capture, rest arguments and shadowing, two literal-pattern error checks, and runtime regression checks for validator replacement and queued-thread mutation. All 26 optimized native tests passed. The new benchmark returned its expected value at 18.16 ms on native and 18.00 ms on Wasm in a single smoke sample each. Both engines passed the four runtime checks. The first Wasm invocation used an inaccessible absolute guest path. Preopening the fixtures as the guest working directory and using relative paths succeeded. No candidate qualified for full five-sample confirmation. [Verification transcript](results/argument-binding/verification.txt)

To reproduce a trial, apply the [early binder](results/argument-binding/early-binder.patch), optionally followed by the [literal guard](results/argument-binding/literal-guard.patch), or apply the independent [continuation patch](results/argument-binding/continuation.patch) at `02f94f0`. Build with `direnv exec . rustc --edition=2021 -O coworkers/rbel-bootstrap/bootstrap.rs -o /tmp/rbel-e09` and run `direnv exec . /tmp/rbel-e09 --benchmark projects/rbel-performance/results/argument-binding/focused.rbel.md` with a copy of the [same focused workload](results/argument-binding/focused.rbel.md). The [scheduler fixture](results/argument-binding/custom-scheduler.rbel.md) reproduces the last rejection.

## E10 Binary equality in Bel

**Set aside, November 30.** The loaded evaluator called equality 11,253 times in the instrumented traversal. This trial tested whether handling exactly two values directly inside Bel's equality function could reduce the cost of the 32-item walk by 10%. Both bundled definitions used the same algorithm. Calls with three or more values retained the variadic implementation.

On the same reference Mac and optimized direnv toolchain as the PR, three paired runs against `02f94f0` reduced median traversal time from 834.0 to 799.9 ms (4.1%) and the longer string concatenation from 1.989 to 1.921 s (3.4%). Sample order was baseline/candidate, candidate/baseline, baseline/candidate. Both versions passed the public and bootstrap-runtime checks, including mixed types, three-way equality, dotted pairs, and a shared tail mutated between comparisons. Neither workload cleared the 10% threshold. The candidate did not advance to full confirmation.

To reproduce, apply the [trial patch](results/trials/e10-binary-equality.patch) to `02f94f0`, build both revisions with `direnv exec . rustc --edition=2021 -O coworkers/rbel-bootstrap/bootstrap.rs`, then run each binary with `--benchmark` and the [focused benchmark](results/argument-binding/focused.rbel.md). The [raw output](results/e10-screening.txt) includes each timing and the twelve public expressions passed to `--eval-with` alongside the [runtime fixture](results/inputs/equality-checks.rbel.md).

## E11 Evaluator marker dispatch

**Set aside, November 30.** The bootstrap case selector ran 2,240 times in the instrumented traversal. One caller, `evmark`, selects from a fixed set of four marker tags. This trial tested a direct comparison of those tags inside the registered handler. The outer expression dispatcher and registration table still selected the handler. The input tag was read once, and each comparison used the same identity predicate as the original case expression.

Three paired optimized runs against `02f94f0` reduced median traversal from 827.1 to 786.5 ms (4.9%) and string concatenation from 1.983 to 1.881 s (5.1%). Both binaries passed the continuation argument-identity check, the binding and protection cases, custom marker dispatch, unknown-marker and location errors, and scheduler checks. The change missed the 10% threshold on the traversal. For reproduction, apply the [patch](results/trials/e11-marker-dispatch.patch) at the PR revision and repeat the E10 build and focused benchmark. [Raw samples and commands](results/e11-screening.txt) · [Marker cases](results/inputs/marker-checks.rbel.md) · [Scheduler checks](results/inputs/semantic-checks.rbel.md)

## E12 Copying a list with two-argument append

**Set aside, November 30.** The instrumented 32-item walk called bootstrap `append` 16,757 times. The runtime uses it when constructing a fresh list of arguments. The first trial handled two arguments with a direct recursive call and a pair allocation in Bel. The public `append` in `base.bel` stayed unchanged. Both trials used the same focused walk and concatenation, optimized toolchain, comparator `02f94f0`, and three paired runs per revision.

| Trial | 32-item walk | Longer concatenation | Decision |
| --- | ---: | ---: | --- |
| Direct recursion and allocation | 824 → 683 ms (17.1%) | 1.986 → 1.603 s (19.3%) | Rejected. Two valid runtime overrides produced different return values. |
| Preserve the installed allocation and application functions | 832 → 827 ms (0.6%) | 1.992 → 1.955 s (1.9%) | Passed the override cases and missed the 10% threshold. |

Both trial revisions passed the standard list checks for a fresh prefix, shared final tail, nested pair identity, zero and variadic arguments, malformed prefixes, and public function redefinition. Replacing the private runtime's `cons` or `apply` exposed errors in the faster trial. The guarded trial called the installed `cons` and dispatched through a replacement `apply`, restoring the observed values. The public and runtime eight-item append cases now supplement the original workloads. The ordinary language suite also checks mutation and redefinition. Neither candidate advanced to full confirmation.

To reproduce, apply either patch at the PR revision and run the same commands used in E10 against the [focused workloads](results/argument-binding/focused.rbel.md). Run the [conformance document](results/append/checks.rbel.md) with each binary, plus the [improper-prefix document](results/append/improper-prefix.rbel.md), which must exit 1 with `expected a pair`. [Direct trial patch](results/append/two-argument.patch) · [Direct trial measurements](results/append/two-argument-screening.txt) · [Override failures](results/append/override-failures.txt) · [Guarded patch](results/append/guarded.patch) · [Guarded measurements](results/append/guarded-screening.txt)

## E13 Binding VM closures from the existing argument vector

**Set aside, November 30.** The VM builds an argument vector before calling a closure, converts it to a linked list, then walks that list to fill positional parameter bindings. The trial consumed the vector directly and allocated a fresh list only for a rest parameter. Construction of the temporary list happens inside the Rust VM before the Bel body can run. Changing that shared call path removed four net lines of Rust and introduced no operator-specific behavior.

Three serial paired runs of the optimized binaries against `02f94f0` reduced median 32-item traversal from 822.0 to 810.7 ms (1.4%) and longer concatenation from 1.974 to 1.948 s (1.3%). The change missed the 10% traversal threshold. Both binaries gave the same error in five malformed parameter or argument cases. Duplicate parameters, live parameter-list mutation, rest-spine freshness, and sharing of argument elements agreed between revisions.

An initial assertion assumed both evaluator layers copy the supplied argument list. It failed on the unchanged comparator. Public Bel `apply` shares that list with a rest parameter, while the bootstrap VM gives the callee a fresh list. The revised fixture independently checks both behaviors, including mutation. The benchmark inputs and comparison binaries stayed fixed. [Initial fixture](results/vm-arguments/first-vm-args.rbel.md) · [Baseline failure](results/vm-arguments/fixture-development.txt)

Apply the [VM patch](results/vm-arguments/e13.patch) at the PR revision and use the E10 build and focused benchmark. Run the [conformance document](results/vm-arguments/vm-args.rbel.md) and the five single-expression documents alongside it. All five must exit 1 with the errors in the [screening transcript](results/vm-arguments/screening.txt).

## E14 Time profile of the public two-parameter call

**Completed, November 30. Next trial selected: lower the fixed short-circuit expression in Bel’s private `proper` predicate.** The two-parameter call spent about half its time deciding whether expressions evaluate to themselves. The largest single source of repeated `or` expansion was the recursive proper-list check, used in both literal classification and evaluator dispatch.

**Measurement.** At [benchmark PR #3](https://github.com/getworkloop/coworker-protocol/pull/3), revision `3c70a96`, the program loaded `benchmark-second`, parsed `(benchmark-second 'left 'right)` and checked that it returned `right`. The sampler then observed 100 calls to the normal public `evaluate_bel` entry point on that prepared form. Five stock processes and five instrumented processes ran serially in alternating order using the optimized direnv build. The stock median was **17.642 ms** (17.498–17.800), and the instrumented median was **17.952 ms** (17.765–18.158), a 1.76% difference. None of the expectation check ran inside collection. [Measurement input](results/public-call-profile/public-call.rbel.md) · [Paired timings](results/public-call-profile/timings.tsv) · [Replay instructions](results/public-call-profile/REPLAY.md)

| Evaluator phase | Share of 8,422 wall-time samples | Approximate ms of a stock call |
| --- | ---: | ---: |
| Literal classification and its helpers | 49.4% | 8.71 |
| General evaluator dispatch | 16.4% | 2.90 |
| Handling internal stack markers | 12.2% | 2.15 |
| Closure binding and validation | 7.6% | 1.34 |
| Function application | 6.2% | 1.09 |
| Name lookup | 4.4% | 0.78 |
| Scheduling and variable classification | 3.8% | 0.68 |

Each sample belongs to its innermost labeled evaluator phase, including helpers and VM work executed there. The last column scales those fractions by the stock median. Literal classification accounted for 48.0–51.0% in every run. An independent five-second macOS stack sample observed 1,918 main-thread stacks inside the evaluation loop. Its commonest native leaves were the VM loop with inlined work (33.6%) and the system allocator (21.7%). Native frames offer a second view of the same work and do not identify the responsible Bel call site. [Per-run phase ranges](results/public-call-profile/phases.tsv) · [Sample counts](results/public-call-profile/sample-counts.tsv) · [Native stacks](results/public-call-profile/native/stacks.txt.gz)

**Source attribution.** A second probe tagged `or` expansion by the Bel source expression that requested it and stopped attributing time to the transformer before the resulting expression executed. On each public call, `proper` initiated 106 direct expansions and 80 expansions of the remaining operands. They accounted for 884 of 7,117 wall-time samples, **12.42%** of the whole call (10.68–13.65% per run). The four-clause `or` directly inside `literal` accounted for **7.92%**, and the one in `lookup` for **0.48%**. Every observed `or` site was identified. These shares overlap the evaluator phases above. Ordinary expression tests and executing the generated thunks have additional cost outside the expansion interval. [Call-site timings](results/public-call-profile/site-timings.tsv) · [Exact expansion counts](results/public-call-profile/site-events.tsv) · [Wall-time samples by source](results/public-call-profile/site-samples.tsv)

**Next experiment.** The private [`proper` definition](../../../rbel/bel.rbel.md#L2311) tests each list cell with `(or (no x) (and (pair x) (proper (cdr x))))`. Try expressing that fixed logic once in Bel using lazy branches. Evaluate `no` once, preserve its exact truthy return value, and call the installed pair predicate and recursive binding on the other path. Keep the dynamic expansion path for replaced control operators. This aims to avoid building fresh control syntax at every cell while preserving the evaluator’s extension behavior. The profile measures the opportunity. A speedup still needs a trial.

Screen the uninstrumented candidate against the same checked public call in three alternating pairs. A 10% improvement means a median at or below **15.88 ms** on this baseline. Check nil, proper and dotted lists, character lists, mutation of a previously tested tail, long lists, lazy evaluation and runtime replacements for `or`, `and`, `no`, `pair` and `proper`. Preserve returned values, errors and observable effects. A qualifier proceeds to the full five-sample benchmark, including the original 32-item walk and longer concatenation, and native/Wasm verification.

## E15 Short-circuit evaluation in Bel’s private proper-list check

**Rejected, December 1.** Three Bel implementations cleared the 10% speed threshold on the warmed public two-parameter call. Each changed behavior a Bel program could observe. The original evaluator stays in place.

| Change to `proper` | Stock median | Trial median | Saved per call | Paired samples |
| --- | ---: | ---: | ---: | ---: |
| Direct lazy branches | 17.586 ms | 12.888 ms | 4.697 ms (26.7%) | 3 |
| Guard the choice between lazy branches and ordinary expansion | 17.804 ms | 13.961 ms | 3.843 ms (21.6%) | 5 |
| Cache the stock expansion, sharing its original operands | 17.527 ms | 13.847 ms | 3.680 ms (21.0%) | 5 |

**Measurement.** E14 attributed 12.42% of samples to building `or` expansions for `proper`. The primary workload was the same public call at `22ae6dd`. Each fresh process loaded the evaluator, defined the function, parsed the call and checked the expected result, then timed ten evaluations. Stock and candidate processes ran serially, reversing order each pair. Each percentage uses that trial’s stock median. On the last trial, the stock range was 17.459–17.585 ms and the candidate range was 13.775–14.581 ms. Screens ran from 05:31 to 05:40 Eastern on the reference Apple Silicon Mac with optimized rustc 1.100.0. [Checked workload](results/proper/call.rbel.md) · [Direct samples](results/proper/direct-screen.txt) · [First guard samples](results/proper/guarded-screen.txt) · [Revised guard samples](results/proper/revised-screen.txt)

**Direct rewrite.** Evaluating `no` once and branching on its result preserved its exact truthy return value. Ordinary inputs, a mutated tail, proper and dotted lists of 384 elements, and the public call passed. A program that installed a replacement `or` got its custom value on stock. The direct branches bypassed that replacement. [Patch](results/proper/direct.patch) · [Ordinary and mutation checks](results/proper/checks/ordinary.rbel.md) · [Override reproducer](results/proper/replaced-or.rbel.md)

**First guard.** The cached decision checked the installed operators and primitive-table entries, and fell back to ordinary expansion if those changed. A replacement macro could then see the guard’s private lexical bindings. A separate macro mutated an operand, and a subsequent call used a different copy of that operand. Both programs passed on stock and failed on the first guard. [Patch](results/proper/guarded.patch) · [Lexical-scope reproducer](results/proper/checks/lexical-environment.rbel.md) · [Operand-sharing reproducer](results/proper/checks/original-source-sharing.rbel.md) · [Differential output](results/proper/guarded-review.txt)

**Revised guard.** The fallback and cached paths shared the same source operands and the generated closure bound only `x`. This fixed both earlier failures and matched stock on the error cases. The decisive test temporarily installed a helper that captured a piece of the original `or` transformer’s code. It restored the helper, then edited the captured code to count expansions. The installed transformer still had its original identity. After two calls to `proper nil`, stock recorded `(t t)` and the revised candidate recorded `(t)`. Reusing the first expansion skipped the second effect. Checking binding and pair identities therefore failed to establish that expanding `or` was safe to skip. [Revised patch](results/proper/revised.patch) · [Counter reproducer](results/proper/escaped-or-source.rbel.md) · [Observed counts](results/proper/counter-results.txt) · [Escaped conditional error case](results/proper/escaped-if-syntax.rbel.md) · [Differential output](results/proper/revised-review.txt)

**Decision.** The behavior gate stopped the full benchmark run. Two regression checks in the regular [language test suite](../../../rbel/tests.rbel.md#proper-list-checks) preserve truthy value identity and observe a control operator replaced during the same call. The counter reproducer runs separately because it edits the installed transformer’s source. Future work on this site can measure the cost of constructing a fresh expansion while preserving each invocation.

**Retained tests.** All 26 optimized native tests passed. The stock native and Wasm executables both passed the counter reproducer. On Wasm the language suite and 19 other tests passed with the original harness. The first loader fixture stopped in Rust’s unsupported WASI `std::env::temp_dir`. A disposable test build created its scratch directories under the preopened working directory and passed all 26 tests with the original assertions. [Verification commands and output](results/proper/verification.txt)

**Replay.** In separate copies of `22ae6dd`, keep one stock and apply one linked patch per candidate. From the project’s enabled direnv checkout, build each with `direnv exec . rustc --edition=2021 -O /path/to/copy/coworkers/rbel-bootstrap/bootstrap.rs -o /tmp/rbel-variant`. Run `direnv exec . /tmp/rbel-variant --benchmark projects/rbel-performance/results/proper/call.rbel.md` in the recorded order. Omit `--benchmark` and pass a reproducer path to check behavior. Each correctness fixture runs in its own fresh process.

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

## Profile the variadic cons launch example

**Measured December 1.** The launch expression at `32d2623` returns the same checked five-element list as the 185.93 ms benchmark. The stock and diagnostic binaries were built under `direnv exec .` using optimized rustc 1.100.0. It increased the batch from ten to 55 calls so the sampler could collect enough observations. Each process parsed and checked the expression before timing. Three alternating pairs gave 191.02 ms median on stock (187.12–196.10) and 194.90 ms with phase sampling (193.28–196.95), about 2.0% overhead. [Summary and run timings](results/variadic-cons/summary.txt) · [Raw samples](results/variadic-cons/samples.txt.gz)

| Innermost evaluator phase | Share of 30,294 samples | Approximate share of the 185.93 ms baseline |
| --- | ---: | ---: |
| Literal classification and helpers | 42.54% | 79.1 ms |
| General evaluator dispatch | 13.80% | 25.7 ms |
| Name lookup | 13.30% | 24.7 ms |
| Stack markers and continuations | 11.39% | 21.2 ms |
| Application | 10.45% | 19.4 ms |
| Binding, scheduling, primitive dispatch and variable checks | 8.52% | 15.8 ms |

The sampler records the current phase and transformer together. These are overlapping views. About 64% of observations occurred while expanding macros, led by the bootstrap transformers for `or` (18.52% of all samples), `fn` (14.93%) and `apply` (14.72%). Literal classification accounted for 42.30–42.79% in every run. An independent macOS stack capture observed 2,079 main-thread stacks in the timed loop. VM execution, native `proper_list`, continuation handling and allocator calls were frequent leaves. [Native stack trace](results/variadic-cons/native-stacks.txt.gz) · [Capture boundaries](results/variadic-cons/native.json)

**Source attribution.** Each call invoked public `cons` once, public `reduce` three times and public `join` twice. In a separate source-site profile, the `or` inside private `proper` and its generated tails expanded 1,802 times per call and accounted for 10.95% of all observations. The `or` in `literal` expanded 851 times and accounted for 6.32%. These two sites together explain about 32 ms of the original baseline. [Profiled workload](results/variadic-cons/cons.rbel.md) · [Site counts and timings](results/variadic-cons/summary.txt)

**Cross-check.** Three smoke samples on the same stock executable timed `(reduce join '(red green (blue gold silver)))` at 182.12 ms and `(join 'red (join 'green '(blue gold silver)))` at 12.73 ms. Both returned the same checked result. These forms have different dispatch and argument construction paths. Their timings point to the work incurred by recursive Bel evaluation in `reduce`, and the phase samples locate much of that work in repeatedly classifying expressions and expanding control forms. [Comparison inputs](results/variadic-cons/joins.rbel.md)

**Replay.** Copy the profile files to a scratch directory separate from the repository. Extract `32d2623` with `git archive` into subdirectories named `stock`, `owner`, `site` and `native`. Apply each corresponding patch in its subdirectory with `git apply`. Run `direnv exec . python3 /path/to/scratch/run.py` to build the paired binaries and collect comparison timings, followed by `run-site.py` and `sample.py` for the other captures. Run `summarize.py` to pool counts. On macOS, the native stack tool needs permission to sample its child process. [Profile files](results/variadic-cons/)

## Profile the RBel or expansion builder

**Retained result.** Compiled templates, cheaper scope and argument handling, cached global lookup, and direct native dispatch brought the public variadic `cons` benchmark from **185.93 ms to 47.40 ms**. Within that call, all 1,750 `bootstrap-or-form` invocations took **0.848 ms** total. The builder meets the 1 ms target, and the full call still exceeds it. [Full benchmark and builder measurements](results/or-builder/fused-argument-full.txt)

**First screen, December 1.** This experiment changes RBel's bootstrap VM and keeps Graham's Bel definitions and the macro invocations intact. The comparator is `5eca9f2`. The checked `launch-cons-list` expression and expected result match the benchmark. Each screening sample parses and checks the form before timing 20 warmed evaluations.

Three alternating stock and profiler runs measured medians of 186.38 ms and 193.43 ms. The innermost named context was `bootstrap-or-form` for 1,691 of 10,887 wall-time samples. Within those observations, 49.1% were in the callable-pair dispatch and registry-lookup step, 25.0% in continuation returns, 15.1% in pair-form evaluation, and 4.2% in actual `join` allocations. Each evaluation made 1,750 builder calls, 54,250 callable-pair dispatches and 28,000 `join` allocations in that context.

**Primitive resolution cache.** Use the evaluator's existing expansion revision to retain resolved primitive targets until a binding or pair mutation changes that revision. Resolve at the normal call step, after argument evaluation, and call the resulting value every time. The build measured 157.23 ms (156.24–158.21 ms) against 186.38 ms (185.91–189.35 ms) on stock, a 15.6% reduction. The instrumented cache rerun retained the exact builder, callable-pair and allocation counts. Its 371 builder observations put 17.0% of samples in callable dispatch and lookup, down from 49.1% on stock. Treat the shares and the overall screen as separate measurements.

A follow-up tried reading small callable records without allocating a temporary vector. It measured 158.81 ms against 172.33 ms in its three-pair screen. The third pair differed by only 0.15 ms, and the overall reduction missed 10%. That prototype stays in the experiment record while the first cache advances.

The stock and both candidates passed checks for registry mutation during argument evaluation, shadowed and spliced registry entries, preserved quasiquote effects, fresh expansions and repeated effects of a mutated `or` transformer. The retained cache has a new regression example in the regular suite. The cache advanced to five-sample confirmation. [Raw samples](results/or-builder/samples.txt.gz) · [Registry mutation](results/or-builder/registry-mutation.rbel.md) · [Escaped transformer](results/or-builder/escaped-or-source.rbel.md) · [Sampler patch](results/or-builder/builder-sampler.patch) · [Follow-up patch](results/or-builder/three-callable-fields.patch)

**Replay.** Copy the case, patches and drivers to scratch storage. Extract `5eca9f2` into `stock` and `profile`, then apply the builder sampler patch in `profile`. Copy the retained revision into `cache`. From the enabled direnv checkout, run `direnv exec . python3 /path/to/scratch/run.py`. For the follow-up, apply the three-field patch on `cache` in `combined` and apply the sampler and retained cache changes in `cache-profile`. Run `more.py` under the same environment. A second follow-up prepares a patch that dispatches literal operators without an intermediate return frame. It retains the original depth check and current operator fields. Its paired results are below. [Literal-operator patch](results/or-builder/literal-operator.patch)

**Full confirmation.** All five native suites passed. On the full workload, `launch-cons-list` reached 162.39 ms (161.47–169.17), down 12.7% from the previous 185.93 ms baseline. Destructuring reached 31.23 ms (30.71–33.63), and `apply or` reached 35.24 ms (35.17–37.64). No workload median regressed by 10% against the earlier full-document samples. The bootstrap closure and nested-argument guardrails were 5.3% and 6.6% slower, respectively. Native and Wasm agreed on registry mutation, control-template conformance and the escaped `or` reproducer. [Five-sample output](results/or-builder/full.txt) · [Parity and builder timings](results/or-builder/continuation.txt)

**Direct builder measurement.** Three alternating samples of 10,000 calls to `bootstrap-or-form` with prepared holes gave 16.81 µs per call on stock and 10.26 µs with the cache. At the observed 1,750 invocations per `cons`, those per-call times correspond to about 29.4 ms and 17.9 ms of builder work. Those products estimate the contribution and come from a separate measurement. The same public `cons` workload remains above 1 ms. [Builder-only fixture](results/or-builder/builder-only.rbel.md)

**Dispatch trials.** Directly dispatching explicit literal operators measured 168.29 ms against 164.02 ms with the retained cache in five paired runs. Calling a resolved primitive directly measured 168.48 ms against 165.56 ms in a separate three-pair screen. Both patches stay out of the runtime. Evaluating plain symbols and literal arguments inside the existing argument loop measured 154.33 ms (148.67–156.58) against 165.56 ms (161.62–167.05). This is a 6.8% incremental gain. The argument-loop prototype preserves the depth check, evaluates operands in order and sends compound forms through the normal evaluator. A second paired run and full confirmation are recorded below. [Screen output](results/or-builder/followups.txt) · [Argument-loop patch](results/or-builder/immediate-arguments.patch)

**Argument-loop repeat.** Another alternating screen measured 147.90 ms (147.82–150.40) against 171.42 ms (161.05–172.31) with the cache alone, a 13.7% reduction. Inline storage for small operand lists increased the median to 166.90 ms, so that trial advances no further. The argument-loop variant matched the cache-only build on four targeted native checks, including a live binding change during argument evaluation and repeated macro effects. The argument-order fixture now runs in the regular suite. The variant advanced to full confirmation. [Paired timings](results/or-builder/inline.txt) · [Inline list patch](results/or-builder/inline-operands.patch)

The next diagnostic moves the existing static expansion cache-hit check ahead of operand decoding after it has seen a miss with an unchanged revision. It still resolves the live operator in the same scope. Regular macros still take the dynamic path. The patch includes a regression for a transformer that changes its own operand list to an improper list, which must still be rejected on the second evaluation. [Cache-hit patch](results/or-builder/static-hit.patch)

**Argument-loop confirmation.** Five native suite and workload runs passed. The full-document median for `cons` was 150.38 ms (149.23–151.85). The four targeted mutation and macro-effect fixtures matched on native and Wasm. A later matched guardrail run put the bootstrap closure at 302 ns on this build versus 308 ns on stock, clearing the apparent regression from separate runs. [Full run](results/or-builder/immediate-full.txt) · [Matched guardrails](results/or-builder/confirm-next.txt)

**Guarded static expansion hits.** Decode an already-cached expansion without reevaluating its operands after a previous cache miss completed on the same mutation revision. The live binding and cache's callable must still match. The self-mutation test confirms that an operand list made improper during the transformer call still produces the original error. Five paired `cons` samples went from 157.16 ms to 144.54 ms. Exact counts per public call matched at 1,750 builder invocations, 10,057 ordinary macro dispatches, and 9,411 static transformer misses. A flat lexical scope and binding fixed parameters directly from a vector missed the incremental speed gate in separate trials. [Timing and counts](results/or-builder/confirm-next.txt) · [Binding screens](results/or-builder/round-three.txt)

**Execute compiled builder calls.** Prepare an explicit unary primitive call from an already-cached expansion when the operand is self-evaluating. Resolve the live primitive after evaluating operands. Separately, prepare the shape of explicit binary applications inside a closure. Mark syntax dependencies so the VM checks the live syntax after a mutation, including when the first operand edits the callable. These two changes together measured 117.03 ms on `cons` and 2.91 µs per direct builder call. A fast evaluator for effect-free primitive targets preserves existing cached expansions and sends unsupported operands through the regular VM. Retaining the resolved native target through one mutation revision measured 1.40 µs per builder call in the first paired screen. The fallback test confirms that a live macro in an operand still runs exactly once per evaluation. All four targeted behavior documents matched on native and Wasm. The counted run retained all three invocation counts. [Combined trials](results/or-builder/combined-plan.txt) · [Primitive fast path](results/or-builder/pure.txt) · [Mutation and invocation checks](results/or-builder/target-verification.txt)

**Fresh allocation cost.** Reusing the last checked operator during a single effect-free execution and moving owned operands into the regular pair constructor brought the builder to 0.877 µs (0.872–0.916). The paired cache-target build took 1.449 µs. The whole `cons` call measured 116.69 ms against 119.66 ms on that comparator. At the measured 1,750 invocations, the faster builder represents about 1.53 ms of work. A standalone measurement that directly constructs and releases the same fresh 16-pair tree took 0.4035 µs per invocation, about 0.71 ms at that count. That is an allocation-only comparison with the current representation. The full call remains above 1 ms. Five native suites and five full benchmark samples passed. The confirmed `cons` median was 110.77 ms (110.36–110.85), down 40.4% from 185.93 ms. Native and Wasm agreed on all four effect and mutation fixtures. Exact counts remained 1,750 builder calls, 10,057 ordinary macro dispatches, and 9,411 static transformer invocations per `cons`. [Full confirmation](results/or-builder/owned-full.txt) [Owned-operand timings](results/or-builder/owned.txt) · [Allocation comparison](results/or-builder/targets.txt)

**Next diagnostic.** A separate patch boxes the cache record only for pairs that acquire a static expansion. Most newly constructed template pairs never need one. This will measure the benefit of a smaller pair alongside the allocation cost of storing a record on each cache miss. The template builder and the original `cons` case are both kept in the comparison. [Pair-metadata patch](results/or-builder/boxed-pair-metadata.patch)

**Post-change profile.** Three paired instrumented runs sampled the same warm `cons` call after the expectation check. The nearest named context was `bootstrap-parameter-list-p` in 17.9% of 9,317 samples. The `fn` transformer and its callees accounted for 23.9%, including the parameter-list checks. Pair literal classification remained the largest VM phase at 43.5%.

**Follow-up screens.** Moving the expansion record to a separate allocation measured 110.83 ms against 111.71 ms on the public call and slowed the direct builder from 0.835 to 0.869 µs. Reusing the evaluated argument buffer measured 102.59 ms against 110.20 ms, a 6.9% gain, with essentially unchanged builder time. Neither trial cleared the 10% screen and neither is in the runtime. [Profile and paired timings](results/or-builder/reprofile-and-screens.txt)

**Validator and VM screens.** Starting from `081863c`, check pairs before symbols in the RBel parameter validator, avoid allocating a temporary vector when reading three-field callable descriptors, and reuse the VM's immutable result symbols. Each trial ran five paired native `cons` samples and three paired builder samples under `direnv exec .` using optimized rustc. The pair-first test passed all eight empty, proper, dotted, and invalid parameter fixtures on both builds. Its `cons` median went from 118.08 ms to 111.99 ms and the builder medians were 0.904 and 0.899 µs. The callable descriptor test measured 111.19 ms against 117.52 ms, and immutable symbols measured 116.57 ms against 111.76 ms. None of these trials cleared 10%. PG's source is identical across all variants.

**Inline lexical bindings.** Keep the first two bindings in each VM lexical scope and store any others in its existing map. This avoids the first map allocation and hashing for small scopes while preserving shadowing and scope copies. Bel source cannot change the VM's scope representation. The focused `cons` median fell from 117.69 ms to 101.97 ms, a 13.4% reduction, with nonoverlapping ranges. The direct builder measured 0.834 µs against 0.873 µs with overlapping ranges. Five full workload samples confirmed 99.36 ms (98.78–99.75) on `cons`, 10.3% below the previous full run. All 15 workload medians improved and all five optimized suites passed. The native and Wasm checks matched on all four effect and mutation fixtures. Exact counts stayed at 1,750 builder calls, 10,057 ordinary macro dispatches, and 9,411 static transformer invocations. A focused scope test covers cloning and shadowing in both inline slots and the overflow map. [Full confirmation](results/or-builder/inline-scope-full.txt) To replay these screens, extract `081863c` into each named candidate directory before applying the patch from its parent. Build each executable with `direnv exec . rustc --edition=2021 -O` and alternate candidate and baseline using the recorded `cons` and builder fixtures. [Timings and validator checks](results/or-builder/validator-and-scope-screens.txt) · [Trial patches](results/or-builder/validator-and-scope-screens.patch)

**Builder follow-ups.** Screen parameter binding directly from the existing argument buffer, which can avoid temporary argument pairs for fixed arity. Separately, predecode symbol operators at the leaves of the existing template plan while retaining live cache and registry checks and invalidating the plan on syntax edits. Each starts from the inline-scope version and uses the same public `cons` and direct builder fixtures. The internal allocation and syntax decoding changes require VM code and apply to arbitrary closures or compiled templates. Direct binding measured 95.26 ms against 98.63 ms. Predecoding leaf operators measured 98.86 ms against 98.89 ms. Running a compiled template against the borrowed lexical scope before allocating a shared scope measured 98.02 ms against 98.46 ms. Their direct builder changes were smaller than 5% and had overlapping ranges.

**Reuse the argument buffer.** Combine direct binding with in-place evaluation of the argument vector. The same buffer is used to consume fixed arguments and construct a list only for rest parameters. The five paired `cons` samples moved from 98.26 ms (97.49–99.15) to 86.45 ms (85.93–91.46), a 12.0% improvement. The builder moved from 0.842 µs to 0.746 µs in three pairs, equivalent to about 1.31 ms at 1,750 invocations. Five full samples confirmed 88.71 ms (88.21–90.98), a 10.7% incremental reduction and 52.3% below the original 185.93 ms baseline. All five optimized suites passed, including the added rest-list and arity-error checks. Native and Wasm matched on all four effect and mutation fixtures and the three invocation counts remained unchanged. Fourteen benchmark medians improved. Reader-only REPL paste took 0.717 ms versus 0.671 ms and stayed below its 1 ms target. [Full confirmation](results/or-builder/argument-buffer-full.txt) [Paired samples](results/or-builder/builder-followups.txt) · [Patches on f388d55](results/or-builder/builder-followups.patch)

**Builder timed inside `cons`.** After the expectation check, time from entry into the live builder closure with prepared arguments through completion of its compiled template. All 8,750 builder calls in every five-evaluation batch took the measured path. Five batches gave a median of 1.071 ms per `cons` (1.057–1.160), about 0.612 µs per invocation. This figure includes timer and counter overhead inside the bracket and excludes the caller's argument preparation and later use of the returned syntax. Exact invocation counts are unchanged. Replay by extracting `012ebcc` as `argument-buffer-timed`, applying the patch there with `patch -p1`, and running the driver next to that directory and the existing count-case fixture. [Raw timings](results/or-builder/actual-builder.txt) · [Instrumentation](results/or-builder/actual-builder.patch) · [Driver](results/or-builder/time-actual-builder.py)

**Builder inlining screens.** Native symbol inspection showed that the compiled template still calls the operand helper and pair constructor. Applying `#[inline(always)]` to `try_template_operand` in five alternating instrumented pairs reduced measured builder time from 1.142 ms to 1.056 ms per `cons`. Two candidate samples were under 1 ms. A second screen with `#[inline(always)]` on the general pair constructor moved 1.049 ms to 1.062 ms, with no further gain. All builder calls ran, and all three invocation counts matched in every sample. Neither variant reached the median target or the incremental gain threshold. The retained runtime measures 88.71 ms end to end, and its measured builder accounts for about 1.2% of that call. [Paired timings](results/or-builder/actual-builder-inline-screens.txt)

**Template depth budget.** The compiled template contains at most 64 calls and may take one extra step for a prepared expansion. Check the available depth once at entry and use the normal VM near the depth limit. Run the effect-free path with the borrowed scope so it can complete before allocating a shared scope. This removes per-operand depth checks while preserving evaluation order and live dispatch. Five paired samples put the builder at 0.956 ms (0.935–1.038) against 1.065 ms (1.028–1.074). Three of five candidate samples were below 1 ms. The full public `cons` benchmark took 86.28 ms (85.99–86.87), down from 88.71 ms. All five correctness runs passed and all 15 workload medians improved. The new depth-limit test verifies the transition from compiled to VM execution, the exact depth error, and error precedence. Native and Wasm agreed on the four mutation and macro-effect checks. Each public call still invoked the builder 1,750 times, ordinary macros 10,057 times, and static transformers 9,411 times. [Full results](results/or-builder/template-depth-full.txt)

**Other VM screens.** Sharing the pair-field accessor between prepared expansions and ordinary primitive dispatch moved the timed builder from 1.062 ms to 1.053 ms. Reading fixed operands of RBel's special forms without a vector moved full `cons` from 86.36 ms to 85.89 ms and slowed the builder fixture from 0.720 µs to 0.755 µs. Both candidates stay out of the runtime. The paired depth screen can be replayed with the previous `argument-buffer-timed` variant alongside the patched `template-depth-timed` variant and the unchanged count-case fixture. [Paired screens](results/or-builder/template-depth-screens.txt) · [Depth instrumentation](results/or-builder/template-depth-instrumentation.patch) · [Driver](results/or-builder/template-depth.py)

**Profile after the builder change.** Three alternating samples of the unchanged warm `cons` expression gave 89.39 ms median on stock and 89.76 ms with profiling. Of 7,521 samples, 43.9% were attributed to the evaluator's literal context, 18.6% to the parameter validator as the closest named closure, and 24.0% to the `fn` transformer and its callees. These categories overlap. Sharing overflow scope maps through copy-on-write measured 90.85 ms against 89.80 ms, with overlapping ranges and no material builder change. [Raw profile and scope screen](results/or-builder/post-depth-followups.txt)

**Evaluate a symbol operator in place.** Resolve a symbol directly after validating the operand list, then call the same operator dispatch used after a return frame. Keep the depth check and use the existing path for compound operator forms. This concerns bootstrap VM frames rather than Bel syntax. The five paired `cons` samples measured 76.93 ms (75.67–79.98) versus 88.19 ms (85.10–89.76), a 12.8% reduction. Five full samples confirmed 79.13 ms (77.21–83.02), down 8.3% from the previous full run and 57.4% from the original. All five suites and the focused lexical lookup and error-precedence tests passed. Native and Wasm matched on all four effect and mutation fixtures. Each end-to-end call preserved 1,750 builder invocations, 10,057 ordinary macro dispatches, and 9,411 static transformer invocations. The repeat put the builder at 0.974 ms (0.925–0.995) per public call, with all five samples under 1 ms and including timer and counter overhead. The previous variant measured 1.023 ms on the paired repeat. Reader-only paste was 0.717 ms against 0.664 ms, still below its 1 ms budget. [Full confirmation and paired builder repeats](results/or-builder/symbol-call-full.txt) [Paired timing](results/or-builder/symbol-call-screen.txt)

**Finish native primitive calls without a VM round trip.** After the usual argument evaluation and live callable selection, call an already resolved native primitive without first constructing another scheduler step. Apply the same change to native targets reached through a literal primitive descriptor. The candidate uses the library's ordinary native handlers and leaves calls to Bel procedures and transformers on their existing path. The paired screen gave 75.73 ms versus 79.30 ms on `cons`, a 4.5% reduction. The direct builder was 0.749 µs versus 0.740 µs. The trial stays out of the runtime. [Paired timing](results/or-builder/finish-native-call.txt) · [Trial patch on ce8a7ec](results/or-builder/finish-native-call.patch)

**Evaluate simple branch tests in the VM.** The refreshed profile put 18.6% of `cons` samples in RBel's parameter validator. Use its existing `rbel-branch` just as written. Evaluate a bounded, proper tree of effect-free native calls against the live lexical scope before scheduling a test frame. All names must resolve to existing native primitives. The usual VM handles unsupported or effectful forms and preserves macro dispatch, argument order, and depth checks. Bel source cannot remove these VM frames while preserving the exact live operator and macro behavior. The five paired `cons` samples measured 70.84 ms (67.68–72.67) versus 81.06 ms (77.38–82.18), a 12.6% reduction. Direct builder times had overlapping ranges. Five full runs confirmed 67.83 ms (67.39–68.19), down 14.3% from the previous full run and 63.5% from the original baseline. All five optimized correctness runs passed. The native and Wasm builds passed four existing fixtures plus a focused test that observes the live macro twice and verifies that the unselected branch never runs. Counts per `cons` remained 1,750 builder calls, 10,057 ordinary macro dispatches, and 9,411 static transformer invocations. The builder measured 0.913 ms (0.911–0.934) within the public call, against 0.909 ms (0.900–0.923) on the matched baseline. The timer covered all invocations. Bootstrap closure calls measured 241 ns against 236 ns with overlapping ranges. [Full confirmation](results/or-builder/pure-branch-full.txt) · [Builder repeat](results/or-builder/pure-branch-builder.txt) · [Effect fixture](results/or-builder/branch-test-effects.rbel.md) [Paired samples](results/or-builder/pure-branch-screen.txt)

**Reuse the decoded ordinary macro descriptor.** The existing operand dispatcher can start the macro's transformer using the descriptor it already reads. This avoids repeating the proper-list check while preserving the existing call and error paths. The screen moved from 76.15 ms to 75.86 ms with overlapping ranges, so this candidate stays out of the runtime. [Screen appended to full output](results/or-builder/pure-branch-full.txt)

**Profile after branch tests.** In three instrumented samples, 11.1% of observations had the parameter validator as the closest named closure, down from 18.6%. The `fn` transformer and callees fell from 24.0% to 17.3%. The evaluator's literal context still accounted for 43.1% of 5,546 observations. These categories overlap. The public workload invoked `cons` once, `reduce` three times, and `join` twice per timed evaluation.

**Extend the native path or cache symbol results.** Reusing the same scratch evaluator for nested operands of effect-free native calls measured 65.60 ms against 66.82 ms. Keeping primitive result symbols on the evaluator measured 66.09 ms against 67.78 ms. These screens missed the 10% gain threshold. Both patches stay out of the runtime. Replay these two screens by extracting `7da6e74` in the named candidate directories and applying the patch from their parent. Use the same public and builder fixtures under `direnv exec .`. [Profile and screens](results/or-builder/branch-followups.txt) · [Trial patches](results/or-builder/branch-followups.patch)

**Count VM work in the remaining literal context.** Three runs of the same checked expression, with instrumentation enabled after the expectation, each counted 1,126,053 VM transitions per public call. The largest individual counts were 480,326 pair evaluations, 209,228 native primitive calls, 178,320 argument resumptions, and 125,145 closure calls. Inside the literal context there were 205,560 pair evaluations, 86,295 native primitive calls and 75,372 argument resumptions. Each call made 51,363 early static cache hits and 9,411 static transformer calls. The diagnostic counters agree across runs. Instrumented elapsed time is excluded from runtime comparisons. Extract `382342f` into `literal-vm-events` and apply the patch with `patch -p1`. Run the driver alongside that directory and the unchanged count-case fixture. [Counts](results/or-builder/literal-vm-events.txt) · [Instrumentation](results/or-builder/literal-vm-events.patch) · [Driver](results/or-builder/literal-vm-events.py)

**Follow-up screens.** Consecutive-branch execution measured 67.87 ms against 67.47 ms. Caching the native target of a prepared static expansion measured 69.44 ms against 70.17 ms. Sharing a closure's immutable captured scope measured 64.75 ms against 67.98 ms. Reading live syntax fields before cloning measured 68.35 ms against 72.81 ms. Recycling argument vectors measured 66.24 ms against 72.35 ms, with a slower direct builder at 0.771 µs versus 0.699 µs. The individual trials missed the 10% cutoff. Sharing scopes and borrowing syntax together measured 64.63 ms versus 67.26 ms. Passing immediate native operands on the stack measured 69.11 ms versus 71.77 ms. Neither cleared the cutoff. To replay, extract `382342f` into each named candidate directory and apply the patch from its parent. [Trial patches](results/or-builder/vm-traffic-screens.patch) [Paired samples](results/or-builder/vm-traffic-screens.txt)

**Combine scope sharing, syntax borrowing, and argument storage reuse.** The live VM holds captured scopes by reference, clones on calls that bind parameters, reads the syntax pair before cloning, and reuses up to 16 short argument vectors in an evaluator run. Effect-free compiled templates can return before recycling a vector, which avoids setting up a buffer pool for an isolated builder invocation. These storage and ownership changes require VM code and apply to all closures and ordinary evaluator calls. The five paired `cons` samples measured 62.96 ms (60.52–65.42) versus 71.12 ms (67.50–72.28), an 11.5% reduction. The direct builder screen was 0.729 µs versus 0.769 µs. The five full runs measured 63.63 ms and preserved all three invocation counts, with all tests passing and native/Wasm agreement. The builder still took 0.905 ms (0.886–0.964) across the public call. The bootstrap closure guardrail regressed from 241 ns to 279 ns, so this variant stays out of the runtime. A direct closure invocation was allocating a buffer pool before it had decoded an operand list. The next variant enables recycling only after the first list decode and checks the original guardrail unchanged. [Full run and builder measurements](results/or-builder/vm-buffer-full.txt)

**Allocate operand buffers only when needed.** Keep the pool disabled until the VM decodes an operand list. In six rotating comparisons, the unchanged small closure benchmark took 250 ns on stock, 288 ns with eager recycling, and 252 ns with lazy recycling. Nested calls improved from 158.8 µs to 139.7 µs. Five paired `cons` samples measured 61.43 ms (60.85–66.17) versus 68.34 ms (68.08–68.66). The original guardrail and workload are unchanged. Five full runs confirmed 61.43 ms (61.19–62.06), a 9.4% incremental gain and 67.0% below the original baseline. All five suites passed, including a new closure capture and ordered rest-arguments test. Native and Wasm matched the four effect fixtures, and invocation counts stayed at 1,750 builder calls, 10,057 ordinary macro dispatches, and 9,411 static transformer invocations. The small closure median was 245 ns versus 241 ns, with overlapping ranges. The other 14 benchmark medians improved. All five paired builder samples were below 1 ms. The builder median was 0.902 ms (0.891–0.917) versus 0.921 ms on its matched comparator, including timing overhead. [Full confirmation](results/or-builder/lazy-buffer-full.txt) [Paired samples](results/or-builder/lazy-vm-buffers-screen.txt) · [Patch on 382342f](results/or-builder/lazy-vm-buffers.patch)

**Measure repeated operand decoding.** After the expectation check, count decoded syntax pairs with weak handles so allocator address reuse cannot turn a fresh pair into a repeat. All three one-evaluation runs counted 426,930 operand decodes, of which 394,561 (92.4%) revisited a site in that same public call. Arity one through three made up 99.4% of decodes. A bounded per-run cache for those operand lists took 67.73 ms against 59.62 ms. Predecoding symbol-headed closure bodies took 60.82 ms against 60.11 ms. Returning pure branch results and atomic closure bodies in place took 61.94 ms against 60.11 ms. The three candidates stayed out of the runtime.

**Sample native dispatch.** Captured 1,906 main-thread stacks inside a checked 125-call warm batch on `3f693c7`. The largest leaf counts included the VM loop (401), list decoding (157), string hashing (124 in the SipHash writer), symbol lookup (121), and argument handling (117). The timed loop took 63.01 ms per call under the sampler. A bounded cache of live global bindings, consulted after lexical lookup, measured 53.93 ms against 59.79 ms in a separate paired screen. The cache uses shared symbol identity for hits and the existing name map on misses, and invalidates entries on every global assignment. The 9.8% reduction was close to the retain threshold. Pointer identity for lexical names and equal symbols was slower alone and delivered no additional improvement alongside the cache. A rotating six-sample screen measured 59.65 ms on stock, 53.77 ms with 128 cache entries, and 51.66 ms with 512 entries. The wider variant improved the small closure guardrail from 237 ns to 221 ns and the nested-arguments guardrail from 132.59 µs to 117.00 µs. Five full samples confirmed 52.95 ms (52.33–53.34), down 13.8% from the preceding full run and 71.5% from the original 185.93 ms baseline. All 15 workload medians improved. Five optimized suites passed, including a new test that keeps the same parsed symbol across a live rebind and a lexical shadow. Native and Wasm agreed on four mutation and macro fixtures. The benchmark retained exactly 1,750 builder invocations, 10,057 ordinary macro dispatches, and 9,411 static transformer invocations per call. The timed builder was 0.912 ms (0.846–0.934), up from 0.878 ms in the matched run. All five samples remain under 1 ms. [Full confirmation](results/or-builder/global-cache-full.txt) For replay, extract `3f693c7` into the directories named by the patch and apply the patch from their parent. Use the same fixtures and `direnv exec .` for all builds and runs. To reproduce the native stacks, use the existing capture driver and marker patch with 125 timed calls. [Cache-size comparison](results/or-builder/compare-global-caches.txt) · [Identity screen](results/or-builder/symbol-identity.txt) · [Native capture metadata](results/or-builder/native-after-buffer.json) [Exact counts and paired screens](results/or-builder/decode-and-dispatch.txt) · [Experiment patches](results/or-builder/decode-and-dispatch.patch) · [Native stacks](results/or-builder/native-after-buffer.txt.gz)

**Count closure reuse and test deferred decoding.** All three counted evaluations observed 125,145 closure calls. There were 92,242 calls to 9,067 uncompiled closures with symbol-headed bodies. Of those calls, 81,313 were to a closure on or after its eighth activation. Used weak handles to prevent address reuse and kept the measurement after the workload check. A variant that predecoded a symbol-headed body on its eighth call measured 51.43 ms against 51.61 ms and had overlapping ranges. The workload already pays relatively little for decoding individual short bodies compared with executing them. The screen leaves the VM revision at `9e9bdc4`. Replay from that revision in the directories named by the patch with the same checked expression and one timed call for the count. [Closure counts and screen](results/or-builder/closure-reuse.txt) · [Trial patches](results/or-builder/closure-reuse.patch)

**Measure and fuse argument evaluation.** The checked `cons` call had 158,527 compound arguments in the trial evaluator. The existing effect-free expression evaluator could finish 100,858 of them directly, avoiding argument frames. There were also 102,101 symbol and 37,053 other immediate arguments. Three counted runs agreed exactly. Five paired samples of evaluating these compound arguments without frames measured 46.60 ms versus 51.25 ms, a 9.1% reduction. The direct builder median moved from 0.637 µs to 0.639 µs. A follow-up combines this with directly completing calls to resolved native primitives.

**Other call screens.** Starting a host call directly for immediate inputs measured 51.69 ms versus 51.15 ms. Caching primitive names by identity measured 53.25 ms versus 51.49 ms. Decoding three-field callable descriptors without allocating a vector measured 50.70 ms versus 51.39 ms. These fall below the retention threshold. To replay, extract `99bc138` into the named candidate directories and apply the patch from their parent. The counted variant uses the same checked expression with one timed call. [Raw counts and screens](results/or-builder/native-call-screens.txt) · [Trial patches](results/or-builder/native-call-screens.patch)

**Complete arguments and native calls in place.** The combined screen measured 46.06 ms (45.74–46.47) against 51.57 ms (51.43–52.12). Shared VM code evaluates bounded effect-free compound arguments and directly completes resolved native calls. Effectful arguments fall back to the normal evaluator in source order. A separate closure-body-only screen measured 49.78 ms against 51.32 ms and stays out of the runtime. Five full runs confirmed 47.40 ms (47.13–47.91), down 10.5% from the preceding full run and 74.5% from the original. The builder took 0.848 ms (0.843–0.860) against 0.917 ms in the matched run. All five suites passed, including a new argument test checking macro effects and error order. Native and Wasm agreed on four fixtures. Each run retained exactly 1,750 builder calls, 10,057 ordinary macro dispatches, and 9,411 static transformer invocations. Reader-only paste measured 0.676 ms versus 0.642 ms, below the 1 ms guardrail. The other 14 workload medians improved. [Paired screens](results/or-builder/fused-argument-followups.txt) · [Full confirmation](results/or-builder/fused-argument-full.txt)

**Count the fused scheduler work.** Across three runs per build, the unchanged public call went from 1,126,053 to 675,536 scheduler transitions, a 40.0% reduction. Pair evaluation transitions fell from 480,326 to 359,675 and argument resumption transitions from 178,320 to 57,669. Scheduled native-call transitions fell from 209,228 to 13. A direct call still runs the same native handler, so this last number counts dispatch through the main loop only. Timing with the counters enabled is diagnostic. Use the driver with the preceding runtime in `wider-global-cache` and the fused runtime in `fused-argument-native` beside the same checked single-call fixture. [Transition counts](results/or-builder/fused-transitions.txt) · [Driver](results/or-builder/compare-fused-transitions.py)

**Reprofile after fusing arguments.** The unchanged warm `cons` call gave 46.87 ms on stock and 48.69 ms under the phase sampler across three alternating pairs. The literal context accounted for 43.4% of 4,778 samples. Lookup accounted for 15.0% and general dispatch 14.5%. The closest named closure was the RBel parameter validator in 10.2% of samples. The `fn` transformer and callees accounted for 14.6%, and the `if` transformer for 8.4%. Phase, closure, and transformer attribution overlaps. The sampler again observed one public `cons`, three public `reduce`, and two public `join` calls per evaluation.

**Extend in-place evaluation and reduce closure storage.** Allowing nested effect-free branches measured 47.40 ms versus 47.36 ms. Executing fixed-arity closure calls inside effect-free expressions measured 46.83 ms versus 47.52 ms. Handling literal primitive descriptors measured 47.48 ms versus 47.85 ms. Reusing uniquely owned scope allocations took 47.66 ms versus 47.13 ms, and four inline scope bindings took 47.21 ms versus 47.18 ms. Recycling syntax vectors for special forms took 45.52 ms versus 47.07 ms. Predecoding one or two closure parameters took 46.80 ms versus 47.65 ms. These scoped screens all fell below 10%. Delaying scope snapshots until the active scope changes took 46.57 ms versus 47.19 ms. Deriving depth from the frame stack instead of storing it per frame took 47.08 ms versus 47.80 ms. Combining those with special-form buffer reuse took 45.03 ms (45.00–45.65) versus 47.59 ms (46.95–47.81), a 5.4% reduction. The direct builder was 0.648 µs versus 0.641 µs. The combination missed the retention threshold. The retained runtime is still `a97efb1`, with a 47.40 ms full median and 0.848 ms across the builder invocations. At 675,536 observed scheduler transitions, a 1 ms full-call budget corresponds to 1.5 ns per current transition before accounting for the work done within them. The next high-leverage experiments need to reduce the number of transitions or the interpreter work they represent. [Profile and paired screens](results/or-builder/after-fuse-screens.txt) · [Trial patches on a97efb1](results/or-builder/after-fuse-screens.patch)

## Checked REPL latency

**Baseline.** December 1, 2026. Gate each phase against 1 ms on the existing 256-example checked submission. The input is one fence containing 256 copies of `'ready => ready`. On main at `3e44197`, a matched optimized arm64 build measured 514.185 ms (513.998–517.798) over five runs. The coarse phase medians were 66.218 ms scanning, 360.292 ms validation, 59.461 ms evaluation and expectation comparison, and 32.356 ms transcript and remaining work. Coarse instrumentation added 1.2%. All measurements use `direnv exec .` and the checked-in startup image builder. The phase profile enables probes after the untimed check of all 256 display lines.

**Recognize an expectation at a word boundary.** The reader already skips trivia before looking for a marker. Match the existing two tokens at that cursor and leave the expected expression to the full reader. Five alternating native samples gave 511.90 ms (509.86–554.23) on main and 439.40 ms (438.49–446.76) after the change. The native correctness suite passed all 42 checks, including native-reader parity for longer symbols, adjacent delimiter characters, comments, and the incomplete-marker diagnostic.

**Classify delimiters directly.** The word reader previously walked a separate delimiter list after checking whitespace for each symbol character. Compare the same fixed characters in Bel, preserving the host Unicode whitespace predicate. Five alternating native samples gave 438.33 ms (432.42–440.30) with marker recognition alone and 376.28 ms (373.96–387.29) with both changes.

**Capture lines with one recursive call per character.** Pass the current character and unread tail to the line loop and reuse a single captured fragment when assembling a section. The shared fence classifier and multi-fragment merge keep their behavior. Five paired coarse profiles put scanning at 12.788 ms (12.469–13.071), against 66.059 ms (65.617–68.337) on main. The same instrumented full submission moved from 520.811 ms (511.967–523.154) to 469.925 ms (463.651–473.780). This screen used just the scanner change. A separate native regression submits indented fences, near-fence text, and a final line without a newline, then verifies the saved transcript byte for byte.

**Deliver words directly and simplify the reader loop.** The reader previously put each completed word back into the reader state for a second dispatch. Deliver the word to the existing frame handler once its end cursor is known. Carry the step result directly around the shared loop. Five native comparisons gave 268.31 ms (265.83–295.70) against 321.64 ms (320.45–327.38) with the preceding changes. The full suite gave 261.762 ms (258.646–263.257) and the native reader, REPL, and Wasm checks passed. A diagnostic that instead caches expansions of the internal destructuring macro gave 334.75 ms (330.01–338.85) against 376.28 ms (375.69–380.13) on the marker and delimiter changes alone. The direct loop rewrite remains the production choice. [Full results](results/repl-latency/bel-first-pass-full.txt) · [Reader screens](results/repl-latency/bel-reader-screens.txt) · [Phase samples](results/repl-latency/bel-first-pass-phase.txt)

**Push saved fragments straight onto the transcript.** Assemble reversed transcript fragments in the example result handler, preserving the saved source, generated results, omitted failed forms, and display order. This removes the intermediate append and fold for each example. The profiled transcript and remaining work fell from 32.520 ms (32.268–32.990) to 23.700 ms (23.269–24.346) in five paired samples. These times are obtained by subtracting scan, validation, and evaluation/check time from total submission time. The companion phase medians were 12.878 ms scanning, 166.756 ms validation, and 60.851 ms evaluation and checking. [Paired phase samples](results/repl-latency/bel-transcript-phase.txt)

**Confirmation.** The stock full-suite checked submission measured 509.379 ms (505.477–512.738). The latest Bel changes measured 254.898 ms (252.506–257.849), a 50.0% reduction. The separate one-example Bel reader benchmark reached 0.775 ms (0.760–0.832) against 1.549 ms (1.514–1.558) on main. The Rust reader-only paste median was 0.650 ms and the largest increase in any other benchmark median was 2.1%. The optimized suite median moved from 6.50 s to 5.81 s. All 44 native checks passed, including the mixed-result transcript test. The checked Wasm benchmark and native 256-example bracketed paste passed. The four phase targets remain unmet. [Full main results](results/repl-latency/main-full.txt) · [Full candidate results](results/repl-latency/bel-transcript-full.txt) · [Native tests](results/repl-latency/bel-transcript-tests.txt) · [Wasm](results/repl-latency/bel-transcript-wasm.txt) · [Terminal paste](results/repl-latency/bel-transcript-pty.txt)

Run the full suite with `direnv exec . ./coworkers/rbel-bootstrap/bench.sh`. To reproduce the phase timings, decompress and apply the [coarse phase patch](results/repl-latency/coarse-phase.patch.gz) to a scratch extraction of main or the first Bel pass, or the [adapted patch](results/repl-latency/coarse-transcript.patch.gz) to the transcript version. Build each optimized native binary with `-C force-frame-pointers=yes -C debuginfo=1` and alternate stock and instrumented invocations of `--benchmark` with the [256-example fixture](results/repl-latency/checked.rbel.md). The [terminal check](results/repl-latency/pty-check.py) accepts the absolute path to a native build as its first argument and writes the captured output alongside its own file.

**Compile runs of character comparisons.** A scratch VM plan recognizes three or more consecutive comparisons of one binding against constant characters in a cached bootstrap branch. The plan checks that the live operator still resolves to native identity and otherwise uses the original conditional. Five submissions gave 253.584 ms (252.784–256.747) on the Bel candidate, 255.510 ms (252.966–257.167) after moving the character comparisons into a separate Bel function, and 256.588 ms (253.716–256.815) with the VM plan enabled. This trial stays out of the branch. [Paired screen](results/repl-latency/character-dispatch-samples.txt)

**Count VM dispatches by phase.** On `dcda5fe`, three runs of the unchanged fixture produced the same counts. Scanning took 167,300 VM loop iterations, validation 2,320,686, evaluation and checking 812,800, and transcript and remaining work 304,324. These counts include transitions to return values and resume continuations. Primitives executed directly inside a VM step are not counted separately. At the current validation count, 1 ms would allow less than half a nanosecond per iteration. Prioritize removing whole runs of VM dispatch through shared compilation of ordinary Bel control flow and list operations. Time samples taken with the counters enabled are diagnostic. Reproduce by applying the [coarse transcript patch](results/repl-latency/coarse-transcript.patch.gz), then the [counter patch](results/repl-latency/vm-counts.patch.gz), to a scratch checkout of `dcda5fe`. [Raw counts](results/repl-latency/vm-counts.txt)

### Generate native code from the Bel source

All trials use the same 256-example fixture and the same scan, validation, evaluation, and transcript boundaries. The initial runner compiles a small subset of existing Bel closures to native Rust during a scratch build. It attaches generated code after restoring or loading the bundled runtime. The AOT switch permits an interpreted run of the same source. Paul Graham's Bel source is identical to the base revision. The branch's default runtime stays at 254.898 ms. [Replay, compiler, guard limitations, and raw samples](results/repl-latency/aot/README.md)

**Compile the scanner loops.** Hoist plain-line scanning into one tail-recursive Bel loop and carry the current line start for shared fence classification. The interpreted version of the new loop took 27.477 ms in the scanner phase. The generated version took 1.330 ms, against 12.878 ms in the committed runtime. Borrowing loop operands and compiling the word split used by fence lines lowered the median to 0.902 ms. The shared fence classifier still runs through the VM. [Plain-line pairs](results/repl-latency/aot/plain-run-pairs.txt) · [Lexical helper pairs](results/repl-latency/aot/lexical-pairs.txt)

**Compile the reader and copy source spans once.** Lower the parser's ordinary conditions, explicit stack, status values, and tail loops. Continue to use the existing reader host operations and VM fallbacks. The validation median fell from 136.927 ms to 1.460 ms. Building temporary prefixes into an array before constructing the result list, sharing immutable symbol constants, and simplifying two reader transitions reduced it to 1.240 ms in the following trial. Using a short inline buffer and a one-pass text converter separately took it from 1.213 to 1.158 ms. [Reader pairs](results/repl-latency/aot/validation-pairs.txt) · [Source copy pairs](results/repl-latency/aot/source-copy-pairs.txt) · [Inline buffer pairs](results/repl-latency/aot/inline-capture-pairs.txt)

**Compile transcript assembly.** Generate code for destructuring and building the example result. Evaluate the submitted form through a live call and resolve the output helper after it returns. The median residual for transcript and other work fell from 22.492 ms to 0.879 ms in five pairs. The timed evaluation, including expectation checks, still uses the reference evaluator through the existing entry point. The prototype passed all 44 native tests with compilation enabled and disabled, the checked Wasm submission, and the native terminal paste. [Phase pairs](results/repl-latency/aot/transcript-pairs.txt) · [Compiled tests](results/repl-latency/aot/tests-compiled.txt) · [VM tests](results/repl-latency/aot/tests-vm.txt)

**Profile and compile evaluator leaves.** The VM saw 29,440 calls to `no`, 13,312 parameter-list checks, 7,680 `if` expansions, and 6,656 `fn` expansions inside evaluation of the 256 forms. Compiling `no`, `atom`, `cadr`, `bootstrap-parameter-list-p`, and `bootstrap-expand-fn` reduced the evaluation and check median from 56.218 to 44.182 ms. The prototype's full benchmark median was 47.443 ms (46.620–48.844), and full-suite time was 5.67 s (5.60–6.01). Cold startup had the largest increase, 4.6% against the committed Bel candidate. All 44 native tests passed. The Wasm submission and native terminal paste passed. The call counts point to larger control-flow compilation as the next experiment for evaluation. [Call counts](results/repl-latency/aot/eval-counts.txt) · [Paired samples](results/repl-latency/aot/evaluator-leaves-pairs.txt) · [Full suite](results/repl-latency/aot/evaluator-leaves-full.txt)

**Fuse word capture with symbol construction.** When a scanned word is consumed only to construct a symbol, the emitter can fill a character buffer and keep the same unread source cursor. The usual list result still exists for other uses and is also the fallback for other prefix representations. The median moved from 1.187 ms to 1.016 ms. [Paired samples](results/repl-latency/aot/symbol-span-pairs.txt)

**Compile the validation section loop.** The inline buffer and one-pass host text conversion added little after fusion. Compile the existing section checks and iterate over them in Bel without an interpreted call through the higher-order fold. The validation median moved from 1.038 ms to 0.845 ms. The scanner median was 0.819 ms (0.753–0.939), the transcript residual 0.773 ms (0.706–0.817), and evaluation with checking 43.839 ms (43.498–44.346). The overall median was 46.181 ms (45.881–46.778). Each of the five diagnostic samples stayed under 1 ms for those three phases. These are prototype results. The original default runtime and the 1 ms goal remain active while evaluation and compiler correctness are addressed. [Section pairs](results/repl-latency/aot/validation-sections-pairs.txt) · [Inline combination](results/repl-latency/aot/combined-inline-capture-pairs.txt)

**Confirm the section prototype.** The five-run full benchmark gave 47.390 ms (47.184–48.364) overall and the largest other benchmark change was a 6.5% increase in reader-only paste, which remained below 1 ms. The full suite median was 5.79 s (5.46–5.88). All 44 native tests passed in both modes. The checked Wasm submission and native terminal paste passed. Replay of the ordered patches produced byte-identical copies of the source and generated Rust used for this trial. [Full suite](results/repl-latency/aot/validation-sections-full.txt) · [Suite phase traces](results/repl-latency/aot/validation-sections-full-phases.txt) · [Compiled tests](results/repl-latency/aot/validation-sections-tests-compiled.txt) · [VM tests](results/repl-latency/aot/validation-sections-tests-vm.txt) · [Wasm](results/repl-latency/aot/validation-sections-wasm.txt) · [Terminal](results/repl-latency/aot/validation-sections-pty.txt)

Next, test lowering pure evaluation regions while keeping the live form registry and ordinary reference evaluator as the fallback. Test literal and quotation identity, malformed forms and error order, and a submission in which one form changes bindings used by later forms. Confirm generated code resumes the reference evaluator after effects without rerunning a submitted form. Compiler tests should cover capture and rebinding before the prototype can become a runtime path.

### Use guarded compilation in the runtime

**Compile constant forms and atomic checks.** Compile a Bel region for a well-formed quotation and the atomic case of the existing expectation check. The code generator checks the reference quotation, equality, and macro dependencies against the audited source. The runtime checks exact closure syntax, keeps the actual literal pairs, and tests live dependency revisions before entering compiled code. Returning nil from the guarded region resumes the ordinary evaluator before the form has run. Tests cover replacing the live quote handler, rebinding equality, preserving pair identity, malformed and unsupported forms, and running a submitted effect exactly once. Ordinary user data changes keep compilation active when the dependencies remain valid.

**Verify the default build.** On runtime commit `6aeadd6`, the full benchmark measured 2.276 ms (2.184–2.325) for the same 256-example checked submission, against 509.379 ms on main and 254.898 ms at the previous default-runtime checkpoint. Across five instrumented native runs the phase medians were 0.703 ms scanning, 0.836 ms validation, 0.081 ms evaluation and checking, and 0.649 ms transcript and remaining work. Every phase stayed below 1 ms in all five runs. The native suite passed all 51 tests with compilation enabled and disabled. The launcher passed a real terminal paste and the Wasm build passed the checked submission. The largest increase elsewhere in the benchmark suite was 4.8% on cold startup against the previous checkpoint. The benchmark definition and Paul Graham's source match the original baseline. [Runtime replay and samples](results/repl-latency/runtime/README.md) The previous 44 tests passed in all three matched pairs. Their median was 6.06 s on the current runtime and 5.95 s at the previous checkpoint. A build with the compiler command unavailable also accepted the checked submission using the VM.

## Four warm benchmark gates

**Started December 1, 2026 at 21:41 Eastern.** The comparison revision is `d107420`, which refreshes the compiler hash after exposing `get` and `find`. Stop by December 2 at 09:41 Eastern and finish earlier if the work is complete. The ordered gates are `bel-list-allocation` (5.973 ms), `bel-string-concatenation-25` (506.219 ms, a 25-character prefix), `bel-append-eight` (496.392 ms, one eight-element list and a dotted tail), and `launch-apply-or` (10.222 ms). Each gate requires a confirmed median below 1 ms and passing behavior checks. Remeasure all eleven warm workloads after passing each gate and track any siblings above 1 ms for the final sweep.

**First diagnostic.** Compare list allocation, two-parameter application, the 32-element traversal, and public append in separate warm captures after the expected result check. Hypothesis: the public evaluator spends substantially more time on syntax and application dispatch than the actual operations spend allocating or walking pairs. Confirm the current bottleneck before selecting a change. The captures use additional repeats to give the sampler a steady window. Use the original iteration counts for screening and acceptance.

**Warm profile.** The native leaf profiles of all four cases point to the same VM loop, list decoding, lookup, argument dispatch, and allocation work. Attributed Bel samples put literal classification at 38.1% of allocation, 50.8% of two-parameter application, 42.9% of traversal, and 39.0% of append. The bootstrap function transformer held 14.5–16.6% across all four, including its argument-list validation. The allocation workload's actual four source `join` calls sit above this repeated evaluator work. [Profile summary](results/warm-gates/profile-summary.txt)

**First screen, in progress.** Test using the compiler's existing bootstrap leaf plans in ordinary document evaluation. Today they are attached as part of a dependency group requiring the REPL definitions. Attach the small preexisting bootstrap group at trusted evaluator initialization, with the same live guards. No new emitted operations in this trial. A 10% win means allocation at or below 5.376 ms given the previous baseline. The profile predicts a reduction in repeated function syntax validation and possibly a small cascade to the application, walk and append. Compare original iteration counts in alternating fresh processes. Any change that advances must preserve ordinary runtime overrides and syntax mutation and leave the full REPL group working.

**First screen result.** Three alternating matched screens gave stock → candidate medians of 5.954 → 4.643 ms on allocation (22.0%), 4.354 → 3.428 ms on two-parameter application (21.3%), 209.837 → 163.491 ms on traversal (22.1%), and 510.710 → 386.287 ms on append (24.4%). Every expected result passed. Promote the attachment to the ordinary document and scratch-image evaluation entry points for full validation, including live overrides, native and Wasm mode parity, and the checked REPL and cold startup guardrails. Allocation still exceeds the first gate. [Three paired samples](results/warm-gates/core-plans-screen.txt)

**Full benchmark confirmation.** Across five alternating runs, the bootstrap attachment lowered all eleven warm benchmarks by 21.1–22.4%. Allocation moved 5.928 → 4.676 ms, the 25-character concatenation 502.305 → 395.322 ms, the eight-element append 493.837 → 387.795 ms, and apply-or 10.113 → 7.978 ms. Cold startup was 5.956 → 6.005 ms and checked submission stayed at 2.24 ms. The largest increase was 2.4% on the reader-only paste. Five optimized native runs passed all 52 tests, and the compiler-disabled suite also passed all 52. Wasm produced identical language-document output in both modes and checked all 17 warm and REPL benchmark fences in both modes. WASI cannot spawn a fresh process for the cold-startup fence, so the Wasm run excludes that fence. [Medians and ranges](results/warm-gates/core-plans-medians.txt) · [Raw native samples](results/warm-gates/core-plans-confirmation.txt) · [Native tests](results/warm-gates/native.txt) · [Interpreter-only native tests](results/warm-gates/native-interpreted.txt) · [Wasm samples](results/warm-gates/wasm.txt) · [Interpreter-only Wasm samples](results/warm-gates/wasm-interpreted.txt)

**Profile replay.** Extract `d107420` into separate scratch trees. Apply the [native marker patch](results/warm-gates/native-profile.patch) and place the [native capture script](results/warm-gates/capture.py) beside the `areas` directory. Run `direnv exec .` with the repository shell, then build that tree's CLI using `build.sh .../rbel-profile -C force-frame-pointers=yes -C debuginfo=1`. Run `python3 capture.py` with permission for the macOS sampler to inspect its child. Decompress and apply the [owner sampler patch](results/warm-gates/owner-profile.patch.gz) to the other checkout, build normally, and run each generated fixture with `RBEL_SAMPLE_SEED=734` and `--benchmark`. [Raw native and Bel captures](results/warm-gates/profile-captures.tar.gz)

**Second screen.** Add reusable guarded lowering for short rest-argument bootstrap closures, starting with the bundled `if` transformer. Compile its existing Bel body, including its recursive application to the remaining arguments, along with the fixed-arity `let` transformer. Keep part of the existing VM depth margin reserved for the bounded rest-argument recursion and let calls outside the bound use the existing VM. Hypothesis: avoiding native interpreter dispatch inside these common expansions will save at least another 10% on allocation. Preserve live closure and primitive replacements, fresh constructed syntax, and original operand identity. Compare against the confirmed bootstrap attachment candidate, using the same four cases.

**Second screen result.** Three alternating samples gave 4.614 → 4.105 ms on allocation (11.0%), 3.424 → 2.909 ms on two-parameter application (15.0%), 164.598 → 143.169 ms on traversal (13.0%), and 386.356 → 340.000 ms on append (12.0%). The allocation ranges were 4.602–4.657 and 4.072–4.437 ms. Full verification is running, including an operand-identity check and a call beyond the generated plan's argument bound. [Three paired samples](results/warm-gates/short-rest-screen.txt)

**Second change confirmed.** Five paired full benchmark passes showed a further 12.0–14.1% improvement on all eleven warm cases. The gate medians are now 4.058 ms for list allocation, 344.652 ms for the longer concatenation, 338.890 ms for append, and 6.895 ms for apply-or. Cold startup and checked submission improved in the matched set, and the largest median increase elsewhere was 0.3%. The focused operand-identity and long-input fallback checks passed. All 53 tests passed in five optimized native runs and with compilation disabled. The Wasm language document and all 17 supported benchmark fences passed in both modes. New Rust is limited to carrying and testing the supported argument-count range, since the VM chooses the plan at closure entry. The plan body is emitted from Bel. [Medians and ranges](results/warm-gates/short-rest-medians.txt) · [Full verification](results/warm-gates/short-rest-confirmation.txt)

**Third screen.** Compile the existing bundled `proper`, `pair`, and `char` functions from their guarded Bel source. The proposed compiler rule for value-position `or` and `and` retains the actual value returned by the selected operand and can emit a tail loop. A second rule handles two-argument equality when the operands are statically known to be atoms. Neither rule changes the reference definitions. Revisit the earlier escaped-transformer, live override, and proper-list result identity cases. The allocation screen target is a further 10% below the second candidate, with the same warm timing boundaries.

**Third screen result.** The matched median on allocation moved 4.072 → 3.140 ms (22.9%), with the two-parameter call, traversal and append improving by 21.8–25.4%. All ten earlier differential fixtures matched on output, errors and exit status, including mutation of an escaped transformer body. The matching nonzero status is the expected malformed-conditional fixture. Advance to full verification and check that rebinding the live pair predicate still changes proper-list behavior. [Three paired samples](results/warm-gates/short-circuit-screen.txt) · [Guard fixtures](results/warm-gates/short-circuit-guards.txt)

**Third change confirmed.** In five paired full runs, the guarded source compilation improved all eleven warm workloads by another 21.4–27.9%. Allocation is at 3.096 ms (3.082–3.170), longer concatenation at 267.222 ms, append at 267.346 ms, and apply-or at 4.990 ms. The maximum median increase elsewhere was 1.5% on reader-only paste. Five optimized native runs and one compiler-disabled run passed all 54 tests. Wasm passed the language document, all 17 supported benchmarks, and four differential proper-list fixtures in both modes. The live predicate test and all ten differential native fixtures also passed. New production logic is in the Bel emitter. No reference or benchmark source changed. [Full samples](results/warm-gates/short-circuit-confirmation.txt) · [Medians and ranges](results/warm-gates/short-circuit-medians.txt) · [Wasm differential checks](results/warm-gates/short-circuit-wasm-guards.txt)

**Fourth screen.** The refreshed phase profile attributes 30.7% of allocation to literal classification, with lookup at 19.9% and application at 19.2%. Literal classification still consumes 33.0% of append, 36.6% of traversal, and 43.5% of two-parameter application. Compare guarded lowering of existing literal classification with the current build. Specialize equality where an operand is known atomic, membership with known atomic candidates, singleton-prefix matching, and a statically bound predicate in a list walk. Keep actual freshly constructed membership results, live guards for every lowered helper, and the original error behavior. Screen against the unchanged allocation fence with a 10% threshold. [Raw phase samples](results/warm-gates/post-short-circuit-profile.txt)

**Fourth screen result.** Three paired samples gave 3.121 → 2.137 ms on allocation (31.5%), 2.186 → 1.212 ms on the two-parameter call (44.6%), 109.183 → 69.206 ms on traversal (36.6%), and 265.744 → 177.547 ms on append (33.2%). The test build adds exact closure guards for the inlined references and checks that membership returns the original suffix value shape, creates a fresh result, classifies raw strings, and observes live replacement of the membership helper. Only small Rust changes are needed to recognize guard-only rows and carry the checks into the existing VM attachment mechanism. [Three paired samples](results/warm-gates/literal-screen.txt)

**Fourth change confirmed.** Five paired full runs improved all eleven warm cases by 30.9–43.1%. Allocation is now 2.141 ms (2.097–2.179), the two-parameter call 1.234 ms, longer concatenation 170.489 ms, append 177.962 ms, and apply-or 3.089 ms. The checked submission median moved 2.112 → 2.186 ms (+3.5%, with a 3.040 ms outlier) and remained below its 4 ms total budget. Cold startup improved 5.6%. All 55 native tests passed in five optimized runs and in the compiler-disabled run. Wasm produced the same language-document output and passed all 17 supported benchmark fences in both modes. [Medians and ranges](results/warm-gates/literal-medians.txt) · [Full verification](results/warm-gates/literal-confirmation.txt)

**Fifth screen.** Test whether ordinary association lookups can reuse the existing bootstrap Bel identity-search loop. The prior allocation profile spent 19.9% of time in name lookup and the confirmed literal change targets a different phase. Generate a guarded plan for the audited `get` closure that uses the existing Bel loop for the installed identity comparator, or the default comparison when the key is an atom. Other comparators and tree keys run the existing evaluator. Use the general compiled-plan return type to allow a plan to decline before effects and distinguish a real `nil` result from fallback. Check early and late hits, misses, exact entry identity, tree equality, malformed lists, and user comparators. Screen both the four original public workloads and a separate fixed-input public lookup probe.

**Fifth screen result.** Three paired samples gave 2.150 → 1.889 ms on allocation (12.2%), 1.233 → 1.116 ms on the two-parameter call (9.5%), 70.009 → 62.608 ms on traversal (10.6%), and 184.136 → 164.931 ms on append (10.4%). The new through-evaluator lookup probe found a repeatable gap between first and last matches. With identity the first match took 13.081 ms and the last took 114.723 ms on the comparator. Default equality took 113.732 ms for the last match. Add the three cases to the benchmark document using identical input with no extra setup forms, and measure both revisions at the original timing boundary. Test original entry identity and custom comparator and malformed input behavior before retaining the change. [Three paired samples](results/warm-gates/lookup-screen.txt)

**Fifth change confirmed.** Five paired full runs moved allocation 2.155 → 1.842 ms (14.5%), append 179.459 → 165.046 ms, long concatenation 171.331 → 155.376 ms, and apply-or 3.090 → 2.840 ms. The three new public lookup medians were 12.076 ms first-hit identity, 104.991 ms last-hit identity, and 103.910 ms last-hit default equality, down 5.9–8.0%. These probes remain above 1 ms and are tracked separately from the original eleven. The compiler reuses the existing bootstrap Bel identity search and the VM plan result distinguishes a hit or miss from declining to run. Five optimized native suites and the compiler-disabled suite passed all 56 tests. The Wasm language output matched and all 20 supported warm and REPL cases checked in both modes. [Medians and ranges](results/warm-gates/lookup-medians.txt) · [Full verification](results/warm-gates/lookup-confirmation.txt)

**Sixth screen.** Test whether compiled Bel regions can resume the existing VM with a tail call so evaluation and scheduling skip interpreter steps without growing the native stack. Start with the audited single-thread scheduling path and expression dispatch. Lower immediately invoked flat functions to lexical slots and retain the original evaluator for unsupported branches. Carry the actual callable and argument values into the live VM at a tail exit. Keep scheduler state, error order, mutable handler lookup, source location, and continuation identity. Screen the allocation case for another 10% and measure the two-parameter call, traversal, and append alongside it.

**Sixth screen result.** The three paired medians moved 1.853 → 1.599 ms on allocation (13.7%), 1.110 → 0.938 ms on the two-parameter call (15.5%), 62.120 → 53.691 ms on traversal (13.6%), and 163.916 → 144.436 ms on append (11.9%). Confirm the two-parameter result as the first original warm workload to cross 1 ms. Full verification also covers live dispatch replacement, unusual marker forms, scheduling, and continuation behavior before this trial is retained. [Three paired samples](results/warm-gates/tail-regions-screen.txt)

**Sixth change confirmed.** The two-parameter call is the first original warm case below 1 ms. Its five-sample median was 0.949 ms (0.922–0.980). Allocation moved 1.873 → 1.601 ms (14.5%) and remains the first gate. The other three gate medians are 135.004 ms for long concatenation, 145.421 ms for append, and 2.381 ms for apply-or. The largest median increase elsewhere was 2.1% on the checked reader. The existing VM now accepts a compiled region's ordinary tail step, preserving the interpreter's continuation stack. All 57 native tests passed in each of five optimized runs and in the compiler-disabled run. The Wasm language and all 20 supported benchmarks passed in both modes. The native and Wasm scheduler and marker fixtures matched output, diagnostics, and statuses between compiled and interpreted modes. [Medians and ranges](results/warm-gates/tail-regions-medians.txt) · [Full verification](results/warm-gates/tail-regions-confirmation.txt) · [Scheduler and marker checks](results/warm-gates/tail-regions-differential.txt)

**Seventh screen.** Test a bounded Bel scan for absence of dynamic binding markers. The audited reference builds intermediate results through map and keep before looking up a binding. If the bounded scan verifies that every frame lacks the exact binding marker, no key can match. If it sees a binding marker, an unusual frame, or a stack beyond the bound, resume the original binding function. This revisits E05 with guarded compilation and a narrower proof. Keep marker identity, shadowing of nil, live helper replacements, malformed frame errors, and scheduler behavior. Compare the same four focused workloads against the compiled tail-region candidate.

**Seventh screen result.** The three paired medians moved allocation 1.602 → 1.415 ms (11.7%), traversal 53.456 → 47.763 ms (10.6%), and append 145.332 → 106.065 ms (27.0%). The two-parameter call remained below 1 ms. Verify actual and decoy marker identity, unchanged dynamic shadowing, and fallback for a stack outside the scan's proof bound. The scan itself is implemented in a plain bootstrap Bel source file and compiled by the existing backend. [Three paired samples](results/warm-gates/binding-scan-screen.txt)

**Seventh change confirmed.** The full matched allocation median moved 1.560 → 1.414 ms (9.4%), with nonoverlapping ranges. This repeats the screened gain at a smaller size. Append improved 26.4% to 105.994 ms and longer concatenation improved 17.1% to 111.335 ms. The two-parameter median remains under 1 ms at 0.932 ms, with one 1.027 ms sample in this run. Apply-or reached 2.292 ms. The largest other median increase was 4.5% on reader-only paste. Five optimized and one compiler-disabled native run passed all 58 tests. Wasm passed the language document, all 20 supported benchmarks, and the dynamic binding and scheduler differential fixture in both modes. Keep the change for the repeatable allocation gain and the larger cascading improvements. [Medians and ranges](results/warm-gates/binding-scan-medians.txt) · [Full verification](results/warm-gates/binding-scan-confirmation.txt)

**Eighth screens.** Compare two independent extensions of compiled evaluator regions against the binding-scan candidate. First, compile the ordinary lookup flow with the existing guarded binding scan and identity search. Fall back for dynamic binding paths and keep the scope and globe cases. Second, lower two-operand apply inside the existing primitive bridge only when the live callable is an effect-free VM primitive. Let the VM handle replaced or effectful callables. Keep the same argument-list validation and error order. Each variant must independently clear the allocation screen before testing a combination.

**Eighth screen results.** Set both variants aside. The three rotated samples put allocation at 1.463 ms on the comparator, 1.385 ms with compiled lookup (5.3%), and 1.531 ms with compiled primitive application (+4.7%). Neither crossed the advance threshold. The source patches remain available for replay. Refresh the phase attribution before selecting the next candidate. [Three rotated samples](results/warm-gates/eighth-screen.txt) · [Lookup patch](results/warm-gates/lookup-region.patch.gz) · [Primitive application patch](results/warm-gates/primitive-region.patch.gz)

**Ninth screen.** The refreshed allocation profile puts 39.2% in application, 33.8% in markers, and 22.4% in lookup. The most frequent named routines include append (20.7%), reduce (8.1%), and the two largest apply transformer helpers (17.4% combined). Apply transformer samples account for 22.1%, overlapping with the named routines and phases. Test a bounded copy of the non-final list spines, implemented in the plain bootstrap Bel optimizer source and compiled against the audited append closure. Return the same last argument unchanged, including a dotted tail, and return to the existing evaluator for larger or malformed inputs. Compare allocation, the four shared profiles, and the runtime append guardrail without changing timed regions. [Raw phase samples](results/warm-gates/post-binding-profile.txt)

**Ninth screen result.** Three paired medians put allocation at 0.724 ms (0.721–0.764) from 1.430 ms, crossing the first gate in the focused screen. Two-parameter application moved 0.926 → 0.417 ms, traversal 48.656 → 26.045 ms, and public append 106.363 → 56.992 ms. The prepared runtime append fell from 29.601 to 0.793 µs. Full verification now checks gate one on all eleven original workloads, plus the newer lookup and existing guardrail cases. Tests cover fresh prefix spines, sharing of the original tail and elements, zero and one arguments, long-list fallback, malformed input, and a live replacement of cons. [Three paired samples](results/warm-gates/append-spines-screen.txt)

### Gate one passed

Across five paired full runs, allocation reached **0.760 ms** (0.718–0.787), down from the original 5.973 ms. All eleven original workloads were rerun. Two-parameter application (0.426 ms) and destructuring (0.959 ms) also landed below 1 ms across all five samples. The remaining gates measure 58.526 ms for long concatenation, 56.414 ms for append, and 1.096 ms for apply-or. The direct runtime copy is 0.796 µs. The full test suite passed all 59 tests in five optimized native runs and in the compiler-disabled run. Wasm passed the language document and all 20 supported benchmarks in both modes. The largest median increase on any benchmark was 0.6% on the bootstrap nested-argument guardrail. [Original baseline](results/warm-gates/original-baseline.txt) · [Gate one medians and ranges](results/warm-gates/append-spines-medians.txt) · [Full verification](results/warm-gates/append-spines-confirmation.txt)

### Gate two, repeated traversal

The fixed gate is the existing 25-character-prefix concatenation. Its Bel helper walks the prefix twice and invokes ordinary strict functions repeatedly. Compare a guarded translation of supported pure public expressions and fixed-arity closures into the existing bootstrap VM's control forms. Start with normal lexical and self-recursive calls, registered quotation and conditional forms, and existing effect-free primitive calls. Read live bindings and preserve input identity. A plan must decline before running user effects, and guard against changes to code, forms, or public global bindings. Keep the existing reference evaluator as the fallback for unsupported forms and errors. Compilation and warm reuse must happen at the normal public entry point. Measure the existing concatenation and all three list-walk sizes without changing the benchmark boundaries.

**Public lowering screen.** The prototype translated closed, fixed-arity public closures to the bootstrap VM. A second version bounded total lowering work, declined non-tail and mutual recursion, and checked the actual primitive registry. Three paired full screens of that version moved long concatenation 58.753 → 0.0496 ms and the 32-element walk 25.872 → 0.0162 ms. The other traversal sizes and short concatenation were also below 1 ms in every guarded sample. The new compiler is written in plain Bel. Rust uses the existing bootstrap evaluator and keeps only the most recent plan, keyed by the original expression identity and live expansion revision. Full verification checks fresh output allocations, original quoted payload identity, cache invalidation on rebinding and mutation, and effects through the ordinary evaluator. [Prototype samples](results/warm-gates/public-lowering-screen.txt) · [Guarded samples](results/warm-gates/public-guarded-screen.txt)

**Gate two passed.** In five paired full runs the 25-character concatenation reached **0.0495 ms** (0.0488–0.0499), short concatenation reached 0.0132 ms, and the 8-, 16-, and 32-element walks all stayed below 0.017 ms. The allocation gate now measures 0.00157 ms. These are warm measurements of executing the compiled plans. All eleven original workloads were rerun. Public append remains at 56.072 ms, variadic cons at 5.611 ms, and apply-or at 1.089 ms. All 62 native tests passed in five optimized runs and in the compiler-disabled run. All 20 supported Wasm benchmark cases and the language document passed in both modes. The existing live-quote-handler test also checks a warmed public plan. A scratch build with a rejected compiler hash still evaluated through the interpreter. [Medians and ranges](results/warm-gates/public-guarded-medians.txt) · [Full verification](results/warm-gates/public-guarded-confirmation.txt) · [Warmed quote guard](results/warm-gates/public-quote-guard.txt)

### Gate three, public list construction

The fixed gate is the existing public append of eight entries onto a dotted tail. The shared private Bel append plan already copies those spines in about 0.8 µs. Test whether a compiled public call can reuse a verified bootstrap closure when its actual public definition and transitive call dependencies have the same meaning. Check the live public globals at preparation, retain the original input identities, and invalidate on rebinding. Begin with the standard pure list-building definitions in plain Bel and keep arbitrary callbacks and overrides on the ordinary public evaluator. Compare public append and the variadic cons sibling before re-running all eleven.

**Public library screen.** Three alternating paired samples moved public append 55.649 → 0.00129 ms and variadic cons 5.523 → 0.00185 ms. The rules and dependency checks are written in Bel. The bootstrap passes the audited closure syntax and callable values to the compiler. The compiler checks the current public function, primitive, and transitive definitions before reusing a closure. An alias can reuse the same verified target. A replaced public cons or join must disable the shortcut and remain visible to append or cons. Full verification uses the original public workloads and explicitly checks identity and the two override cases. [Three paired samples](results/warm-gates/library-bridge-screen.txt)

**Gate three passed.** Public append reached **0.00121 ms** (0.00121–0.00129) and variadic cons **0.00183 ms**. All eleven original cases and the three new lookup probes were rerun. Apply-or remains at 1.088 ms. The prior gates stayed below target, including destructuring at a 0.983 ms median. All 64 native tests passed in five optimized runs and with compilation disabled. Wasm passed the language document and all 20 supported cases in both modes. The library tests checked original element and tail identity from an alias and observed public replacements of cons and join. [Medians and ranges](results/warm-gates/library-bridge-medians.txt) · [Full verification](results/warm-gates/library-bridge-confirmation.txt)

### Gate four, complex calls and binding

The only original case still above 1 ms is apply-or. Profile the exact timed path after the untimed expectation check. Then test guarded lowering of the built-in marker dispatcher using existing VM tail steps. Start with its small identity-based case selection and keep the interpreter branch for protection markers. The check compares continuation argument identity, scheduling, locations, unknown tags, and live handler replacement. If the marker trial misses the screen, use the new profile to select the next shared control-flow improvement.

**Apply-or profile and marker screen.** The 3,473 warm samples put 32.9% in marker dispatch, 27.5% in application, and 22.8% in lookup. The case transformer accounted for 20.3%, overlapping the phases. Compiling the existing Bel marker case moved the three-sample median 1.097 → 0.795 ms on apply-or and 0.974 → 0.718 ms on destructuring. The compiler tests the original identity-based tags and hands the real callable and arguments to the VM. The reference branch still handles protection. Verify all original benchmarks and the previous guardrails before concluding the fourth gate. [Profile](results/warm-gates/apply-or-owner.txt) · [Three paired samples](results/warm-gates/marker-region-screen.txt)

**Correctness repair before final confirmation.** Review found that the optimizer could look past a valid binding while probing a library name that was absent from a cyclic public global list. That speculative lookup could fail to return even when the reference evaluator could run the valid call. Bound each speculative association scan and decline on exhaustion. The regression builds a cyclic global spine with an early valid function and verifies both that lowering declines and that ordinary evaluation still returns the expected value. The benchmark inputs and timing boundaries are identical. Re-run the last gate and all prior workloads on the repaired build. [Pre-repair marker confirmation](results/warm-gates/marker-region-confirmation.txt)

**Gate four passed and final sweep completed.** The repository benchmark runner executed five optimized test suites and five samples of every benchmark via `direnv exec . ./coworkers/rbel-bootstrap/bench.sh`. Every sample of all eleven original warm workloads stayed below 1 ms. Apply-or reached 0.818 ms in the repository runner and 0.792 ms in the separately paired run. The native suite contains 66 passing tests and also passed with compilation disabled. The Wasm language results and all 20 supported benchmark cases passed in both modes. Scheduler and marker fixtures matched on both platforms, including expected error statuses. A real terminal accepted the 256-example checked paste. A separate compiler-hash rejection build returned the expected append result through the interpreter. [Repository runner](results/warm-gates/final-official-bench.txt) · [Paired run and correctness](results/warm-gates/final-paired.txt) · [Paired ranges](results/warm-gates/final-paired-medians.txt) · [Interpreter-only native tests](results/warm-gates/final-native-interpreted.txt) · [Wasm samples](results/warm-gates/final-wasm.txt) · [Interpreter-only Wasm samples](results/warm-gates/final-wasm-interpreted.txt) · [Terminal check](results/warm-gates/final-pty.txt) · [Native and Wasm differential checks](results/warm-gates/final-differential.txt) · [Build fallback](results/warm-gates/final-fallback.txt)

The baseline is the full suite at `d107420`. Final values preserve the original inputs, iteration counts, and timing boundaries. The compiled plans are reusable prepared syntax and retain the live reference evaluator for unsupported forms.

| Workload | Original median, ms | Final median, ms | Five-run range, ms |
| --- | ---: | ---: | ---: |
| List allocation | 5.973 | 0.001575 | 0.001558–0.001608 |
| Two-parameter call | 4.372 | 0.000783 | 0.000767–0.000996 |
| String concatenation, 25-character prefix | 506.219 | 0.049750 | 0.048750–0.050000 |
| String concatenation, 5-character prefix | 112.945 | 0.013584 | 0.013125–0.014625 |
| List traversal, 8 elements | 53.200 | 0.004695 | 0.004681–0.004722 |
| List traversal, 16 elements | 105.959 | 0.008445 | 0.008320–0.008500 |
| List traversal, 32 elements | 211.996 | 0.016236 | 0.016139–0.016319 |
| Append, eight-item list | 496.392 | 0.001291 | 0.001208–0.001750 |
| Variadic cons | 47.900 | 0.001829 | 0.001821–0.001867 |
| Apply with or | 10.222 | 0.818321 | 0.808062–0.830738 |
| Destructuring | 9.174 | 0.707579 | 0.688796–0.738137 |

Cold startup moved from 6.102 to 4.582 ms and the checked REPL submission from 2.221 to 1.960 ms. The five-run correctness suite median rose from 7.57 to 8.14 s as the suite added regression tests. The new public get probes measure 3.553 ms for a first hit with identity, 31.367 ms for a last hit with identity, and 31.191 ms for a last hit with default equality. Those are recorded separately from the original eleven. Both protected reference files are byte-for-byte equal to the baseline. [Existing baseline](results/warm-gates/original-baseline.txt) · [Final output](results/warm-gates/final-official-bench.txt)

## Public association lookup follow-up

The first compiler attempt fell back because public `=` is a registered primitive descriptor, while the private compiler validates its underlying closure. The retained rule verifies the live public lookup dependencies and translates a proved identity comparator to the VM primitive. With default equality it verifies the public descriptor, its registered implementation, and a statically known atomic key. The lowered call uses the existing guarded Bel lookup. Structural equality on tree keys and custom comparators use the reference route.

Five samples with the repository benchmark runner gave 3.510 ms → 0.792 µs for the first identity hit, 30.815 ms → 1.000 µs for the last identity hit, and 30.606 ms → 0.875 µs for the last default-equality hit. The slowest of the 15 samples was 1.125 µs. All eleven previous warm cases remained below 1 ms in every sample. All 70 native tests passed with compilation enabled and disabled. Wasm produced equal language output in both modes and checked the three original public lookup cases with the same expected results. The regressions verify aliasing, original entry identity, custom comparator effects and short-circuiting, tree equality, and changes to live dependencies after warming a plan. [Baseline and verification](results/warm-gates/public-get-follow-up.txt)


### Port to current main

Main at `556833f` already sped up public `get` through the shared guarded library dispatcher. The first cherry-pick showed no clear gain in five paired runs. A path-selection regression showed that the lowerer still expected the bootstrap `let` descriptor after main switched to the reference Bel macro. The port reuses the existing transitive library guard for the live macro and its dependencies. A public-plan cache hit now reuses its checked `forms` binding at the same mutation revision. Changes to public bindings or compiled dependencies force a fresh check.

Five paired runs of the full benchmark document measured 360.708 → 0.833 µs for a first identity hit, 352.916 → 1.042 µs for a last identity hit, and 259.625 → 0.875 µs for a last hit with default equality. Other public calls that reuse a compiled plan also gained, including two-parameter calls at 29.725 → 0.779 µs and variadic cons at 30.837 → 1.862 µs. The warm lookup fixtures with 1,000 evaluations per sample measured 0.521–0.803 µs per call across their three medians. [Paired measurements and ranges](results/warm-gates/public-get-follow-up.txt)

## Public benchmark gates below 1 ms

Started December 2, 2026 at 03:04 Eastern. The collective ceiling is
December 2 at 15:04 Eastern. Finish earlier if the remaining gates pass.

Start with the slowest timed operation and rerank the remaining categories
after a gate and its behavior checks pass. The collective budget is a
12-hour ceiling. Use `direnv exec .`, retain the existing inputs, and check
the fast cases from PR #26 for regressions. Keep the reference Bel and RBel
documents as correctness fixtures.

### Random sampling

PR #26 was still open when profiling began. Use its head, `60e31c1`, as
the provisional runtime baseline. The earlier run on main measured
201.594 s for ten draws. The experiment branch carries the new benchmark
documents separately from the PR.

Initial diagnosis on the provisional baseline used independent scratch
processes under the development shell. They ran concurrently, so use
these samples for triage. Time one public evaluation after the benchmark
expectation check. The draw took 14.184 s, `nof` with a constant body took
7.669 s, `clog2` at ten took 3.896 s, `randlen` at four took 10.841 s,
four random bit characters took 3.785 s, and reading binary `1010` took
1.381 s. The parts use separate fixtures. Random rejection, repetition
and reader costs can overlap in the actual draw.

**First screen.** The host copy of the guarded arithmetic
group currently accepts only whole-number operands for ordered
comparison. Try recognizing nonnegative rational values in its existing
Bel implementation and use the same signed-rational comparator as the
public definition. Keep the whole-number case and use the public table
for other values. Measure the standalone rational comparison and the
`clog2` probe to see whether the change helps the random sampling gate.
The full ten-draw workload stays the gate.

The comparison trial moved the standalone ratio case from 3.355520 s
in one baseline sample to 1.546 ms median over five trial samples
(1.494–1.730 ms). The fixed-input `clog2` case moved from 3.740 s to
154.091 ms, and one random draw took 11.592 s versus the initial 14.184 s.
The draw timings are single stochastic samples. Strict and inclusive
comparison checks passed, including negative numbers and strings on the
fallback path. A focused native regression warmed a comparison and then
verified that rebinding the public comparison table still changed the
result.

**Second screen.** Try accepting short binary integer words
in the existing guarded library dispatch. The digit loop and numeric
construction run in Bel. Review decimal or invalid-word fallback and
then measure public `read`, `randlen`, and one draw. A five-second native
sample of the constant-body repetition process also showed substantial
time in evaluator steps, list reads, symbol lookups, and allocation.
The sample can include setup and expectation work. The timed repetition
case was 7.997 s in that run.

The first complete ten-draw run on the provisional baseline measured
319.215 s. It is a single stochastic sample and ran alongside the
decomposition probes. The short binary parser reduced direct decoding
of `1010` from 3.007 s to 0.404 ms in single samples. Full public
`read` on that input was about 1.36 s in both builds. The first two
alternating `randlen` pairs moved from 11.150 and 11.158 s to 8.085 and
7.938 s. Single full-draw results varied with rejection. The targeted
native test confirmed the exact value of `0010` and fallback after
rebinding the public number constructor. Zero, invalid binary input,
and decimal input also passed focused checks. A full regular benchmark
pass kept the compiled call, list-allocation, append, and get guardrails
in their previous microsecond range.

**Third screen.** The timed owner sampler attributes 1,478
of 7,311 constant-repetition samples to `host-pattern-contains`, along
with 3,364 of 16,077 in one random draw and 257 of 1,298 during direct
public binary reading. Try the equivalent short-circuit branch in
`bootstrap-patterns.bel`, then compare a bounded compiled form of the
same Bel tree walk in scratch storage. The bounds preserve interpreter
handling for deep or otherwise unsupported trees.

Five alternating `randlen` measurements gave medians of 11.150 s
(10.460–11.216 s) and 7.922 s (7.690–8.085 s) before and after the short
binary parser. Three pairs of constant-body `nof` runs gave 7.817 s
(7.645–7.831 s) versus 5.199 s (5.133–5.295 s) for the plain Bel pattern
rewrite. Three separate diagnostic pairs for the bounded compiled walk
gave 6.783 s versus 4.796 s medians, with more variation while other
experiments ran. The compiler variant remains in scratch storage.

Single full ten-draw samples were 319.215 s on PR #26's head, 168.261 s
with rational comparison, 160.355 s after also adding the binary parser,
and 73.745 s after the plain pattern rewrite. These stochastic samples
do not establish an isolated speedup for each stage. All 86 native
tests passed for the combined workspace candidate. The Wasm comparison
and direct binary decoding examples passed, at 2.308 ms and 0.607 ms in
one measurement each.

**Fourth screen.** A scratch Bel sampler folds the same
coin bits directly into the unary numeric representation and applies
the source rejection rule. It made one public draw take 8.450 ms and
all ten draws take 5.325 s in single runs. A separate public check
confirmed exactly ten whole numbers in range, and a bound of one gave
zero. Calling the private sampler through a prepared closure averaged
0.646 ms over 100 draws. A further scratch build compiles the Bel bit
fold and rejection loop and uses a checked numeric constructor. It
averaged 0.571 ms per private draw and also passed the full range check.
A guarded repetition lowering is in progress. The workspace does not
yet include these sampler or repetition prototypes.

**Random sampling gate passed.** The integrated candidate lowers trusted
`nof` forms with checked whole-number bounds, and only lowers random
draws where the top-level continuation cannot fail after a draw. The
public guard still sees changes to the repeat, random and coin bindings.
Five native samples of the full ten-draw operation were 100.333,
103.250, 104.625, 107.375, and 100.708 µs. It also took 112.166 µs in the
full slow document and 153.333 µs on Wasm. Native tests checked ten
in-range whole numbers, invalidation after changing `coin`, and the
identity of a repeated value. A scratch fallback check also verified that
a replacement `coin` was called once for a bound-one draw. The Wasm
property check passed.

Five paired regular runs kept the previously fast public paths under
1 ms. The two-argument call stayed near 0.875 µs, and median variadic
cons was 2.096 µs. The pattern work also moved `apply or` from 71.012 to
46.098 ms, nested destructuring from 10.538 to 7.234 ms, and `catch` /
`throw` from 276.179 to 185.160 ms. Checked REPL submission measured
85.479 ms versus 86.051 ms.

### Text and sequence processing

After sampling passed, the slow document measured 3.518 s for
`tokens`, 0.989 s for sorting by length, 0.826 s for `dedup`, and
1.817 ms for the original ratio comparison. A separate public reader
run measured 0.936 s. Start with `tokens`. Test a single guarded Bel
traversal that emits fresh word and result lists for the default
whitespace set, with the existing evaluator for explicit predicates
and unsupported input. Keep the existing five-word timing case.

**Tokenization gate passed.** The integrated scanner uses the same
canonical four whitespace characters and reuses the Bel reverse helper.
It returns fresh word lists and falls through for non-character input
or explicit predicates. Five native samples were 264.666, 264.875,
255.500, 251.584, and 239.709 µs. Wasm measured 359.125 µs; the
ten-draw guardrail measured 130.750 µs in the same build. Native tests
passed for explicit delimiters, non-ASCII non-break characters, and
a replaced public whitespace predicate. Character deduplication
still takes about 0.8 s and remains in the queue.

PR #26 merged as `79df8d2`. Its tree matched the provisional head
`60e31c1`. The next main commit, `632efca`, changed only demo source
documents. The sampling checkpoint passed all 88 native tests.

### Sorting

Five reranking samples put sort by length at 0.927 s median on the
sampling baseline. A matched integer sort measured 0.308 s. For
validated whole numbers and lists with the standard length key, the
Bel compiler now prepares a stable insertion sort. The timed operation
still computes each key and sorts the elements. The new code allocates
fresh result cells and preserves element identity and input order for
ties. Unrecognized comparisons use the reference implementation.

Five integrated benchmark samples gave 2.417 µs median (2.209–3.208 µs)
for sort by length and 2.875 µs (2.833–14.250 µs) for integer sort.
Wasm passed the sort-by-length expectation at 3.959 µs. Native checks
passed for result length, stable ties, element identity, rebinding
`len`, and observing a custom comparator's effect exactly once.
The tokenizer and random sampling checks also passed in this build.

### Public Bel reader

The previous reader benchmark consumed a quoted input queue during its
untimed expectation check; the timed call then saw EOF. The benchmark
now constructs a fresh queue for each invocation. Initial sampling of
the unchanged public operation with fresh input returned the expected
bracket shorthand form and took 18.776 s. The old EOF timings are not
comparable. Profile the correct case and test whether the installed
Bel reader can reuse its compiled cursor scanner for syntax that the
public reader is known to share. Keep live syntax bindings and the
untouched queue on decline.

**Public reader gate passed.** The corrected baseline median was
17.814 s over five fresh queue runs. Reusing the existing Bel cursor
reader on the shared alphabetic syntax took 1.145 ms median through the
public queue dispatch. A compiler plan for a canonical freshly
allocated queue then brought the median to 340.333 µs (310.500–356.583).
Parsing stays inside the timed operation. The plan removes the
unobservable temporary queue and the normal sequential queue dispatch
still preserves the exact unread tail. The original reader handles
unsupported input, streams, and overridden syntax. The full slow
document measured 396.791 µs, and Wasm measured 413.625 µs. Native
tests passed both the unread-tail identity and live bracket syntax
checks. The numeric fallback also passed a separate value check.

### Character deduplication follow-up

After the reader gate, default character deduplication still measured
about 0.79 s. A scratch Bel scan reused the reader's membership helper
and the reverse helper. Five samples gave a 252.125 µs median; Unicode
characters, explicit comparators, and mixed lists passed their
respective checks. The optimization remains limited to character input
and the default comparison.

The deduplication code is integrated, and the focused native test
passed for Unicode, first-occurrence order, empty input, a custom
comparator, and a mixed list. The existing tokenization case remained
sub-millisecond in the same trial.

### Nonlocal control flow

After clearing the public reader and both text cases, five small paired
samples put `catch` / `throw` at 188.270 ms median and the fractional
arithmetic expression at 185.178 ms median, with overlap between their
ranges. Start with control flow. The timed owner sampler for ten
otherwise identical catch calls recorded 1,449 samples. Pattern-tree
lookup alone accounted for 185 samples, followed by list, equality,
and pattern-expansion helpers. Test compiler elimination of a statically
known, unconditional continuation transfer whose value can be lowered
without accessing its temporary continuation binding. For other control
flow, keep the original continuation and unwinding behavior.

**Control-flow gate passed.** Guarded lowering elides the continuation
only for an immediate, statically known transfer with a literal value
and no intervening control effects. A first trial did not find the
builtin `ccc` handler because the public form registry only tracks
overrides. The retained rule checks both the private registry and
live public overrides. Five samples gave 0.291 µs for `catch` /
`throw` and 0.292 µs for the direct `ccc` dynamic abort. Native
checks passed for literal identity, unreachable code, `after`
cleanup, live catch macro replacement, and the compiled dynamic
transfer. An escaping or otherwise unsupported continuation uses the
reference implementation.

**Numeric identity follow-up.** A baseline probe confirmed that
different parsed numbers have fresh imaginary-component records, even
when both are zero. The first binary parser and sampler prototypes
shared that record. Pass the imaginary part explicitly through the
reference constructor in the parser and allocate the same fresh
record in the sampler. A native regression checked both operations,
and the full random timing remained below the gate at 125.541 µs.

### Exact arithmetic

Fractional arithmetic is now the largest remaining case at 185.178 ms
median. Of 1,418 timed samples, the closest named functions included
`append` in 434, `reduce` in 199, and unary drop in 139. Nested public
addition and division repeatedly enter unary arithmetic and fraction
normalization. Trial a bounded compilation of the same nonnegative
real arithmetic using native lowering of Bel unary-list operations,
Euclidean normalization, and the original result representation.
Preserve public error handling and fallback for unsupported numbers,
divisors, and intermediate products.

**Exact arithmetic gate passed.** Five native focused samples
measured 63.750 µs median (63.166–75.000 µs) for the nested fractional
expression and 2.375 µs (2.292–2.625 µs) for rational comparison.
The full slow suite measured 72.584 µs for fractional arithmetic,
4.709 µs for integer addition, 2.375 µs for rational comparison, and
1.750 µs for integer comparison. The native tests passed for exact
normalization, fresh numeric records, signed fallback, division
errors and live addition and comparison operators. The compiled
loop stops before a unary product exceeds its budget and the public
interpreter handles the rest.

### Checked REPL submission

After the arithmetic gate, the 256-example checked submission is
the largest remaining fixture at about 87 ms. Replay the profile on
the current source, with the expectation check and the confirmed
256 display lines outside the timer. Separate line capture, section
scanning, validation, evaluation/checks, and transcript assembly. Run
the same phase instrumentation on one checked example to distinguish
per-submission setup from per-example work.

Three current phase runs measured 83.798–85.682 ms for the checked
batch. Validation alone took 82.400–84.216 ms, while scanning was
0.608–0.670 ms and checking 256 already parsed examples took
0.087–0.092 ms. The evaluator host fallback was called zero times.
Five uninstrumented single checks had a 0.851 ms median. They now
have a separate fixture in the regular benchmark document.

**First REPL screen.** Attach the compiled reader's
ordinary acceptance branch and specialize its existing word decoder
for plain ASCII symbols, with the same source metadata and cursor.
Unusual syntax, virtual extensions, and numerical words keep the
general decoder. Measure the same complete batch, including scanning
and transcript assembly.

The first screen measured 79.696 ms median (78.131–80.359 ms)
versus 84.716 ms. It missed the 10% cutoff. Deeper instrumentation
then attributed 82.958 ms of 83.439 ms in validation to 513 reader
calls. Copying 256 saved spans took 0.157 ms. The new candidate
tries the existing reader's ordinary top-level symbol and quoted
symbol path directly, preserving the source site and unread cursor.
The general parser still handles the other cases.

**Second REPL screen kept.** The first ordinary-atom build kept
declining because its alphabet literal had no attachment slot.
Register the closure whose code owns that literal, and reject
unregistered helper literals at compilation. The generator also
evaluates host-call arguments before borrowing the evaluator. The
successful reader trial preserves the caller's quote site and exact
unread cursor and leaves numeric and extended syntax to the
general parser. Five uninstrumented batch samples gave 2.338 ms
median (2.238–2.588 ms) with all 256 expectations checked. The
native cursor/site and interactive-reader parity tests passed.
This is a partial improvement. The batch gate remains 1 ms.

**Scanner and transcript screen.** In an instrumented build, a cursor
scan cut plain-text capture work by finding the next fence before copying
the completed span. Its three end-to-end samples varied from 3.381 to
4.010 ms, so the standalone change did not establish a gain. Compiling
the existing example fold together with that scanner gave 1.919–1.985 ms
(median 1.981 ms). Reader validation still took 1.063–1.116 ms. The
committed reader checkpoint passed all 100 native tests. The two new
scanner and transcript changes remain in scratch pending uninstrumented
samples and checks of fences, diagnostics and transcript order.

**Next validation screen.** Lower the fixed character membership test
as a predicate and use the existing compiler's forward capture for
alphabetic words. Return EOF directly when the root parser reaches the
end after skipping trivia with a valid budget. Keep the general parser
for other syntax and errors, and retain the original unread cursor and
source metadata. Time the same complete 256-example submission.

The five paired instrumented follow-ups measured 2.429 ms median on
the committed build and 1.840 ms on cursor scanning with the compiled
fold. After the membership and EOF changes, five instrumented samples
measured 1.490–1.586 ms (median 1.563 ms), and validation fell to
0.720–0.777 ms. Prepare an uninstrumented build for correctness and
paired confirmation. A separate scratch trial passes fixed reader
results directly into destructuring callers to remove temporary lists.

**Rejected allocation screens.** Passing two fixed reader results
directly into destructuring callers measured 1.529 ms (1.449–1.782)
on the instrumented workload, versus 1.563 ms without that change.
Moving host expansion metadata out of the VM's pair allocation gave
2.518 ms versus 2.533 ms in five alternating samples against the
committed build. Neither change cleared 10%, and the latter would add
allocation on expansion misses.

**Next submission screen.** Use the original Bel fold body to compile
loops for statically known submission callbacks. Compile the surrounding
submission and scanner orchestration without changing their order. The
benchmark still validates every section before evaluating a form, and
still constructs the complete checked transcript. Also compare
short-circuit predicates compiled as booleans so repeated scans can
avoid constructing a Bel truth value used only for branching.

**Publication checkpoint.** Five uninstrumented samples on the retained
cursor, alphabetic scan, EOF, and example fold changes measured
1.550 ms median (1.465–1.680), versus 2.448 ms (2.383–2.464) before
those changes. All 10 focused native REPL tests passed, including
mixed outcomes, fence handling, and validation before evaluation.
The full batch still checks all 256 examples. Further compiler trials
are kept local for review. The fastest trial measured 1.163 ms median
(1.041–1.168) and still exceeds the 1 ms gate.

**Compiler attachment repair.** The specialized closure table treated
the REPL-only scanner as a bootstrap dependency. An ordinary document
loads without that closure, so its native closure group declined to
attach. Use the same bootstrap-membership rule as the ordinary
compiler entries. A regression test that checks the reader closure
before loading the REPL fails with the PR's previous table and passes
with the corrected table. The public two-parameter benchmark remains
under 1 µs in both builds.

**PR #31 behavior repairs.** Public bracket reads must reuse the
parameter pair owned by the installed bracket transformer. The
private cursor reader owns a different pair. Both public optimization
entries now decline bracket syntax, and the original bracket benchmark
still runs. The regression compares the parameter pair from plain and
numeric bracket syntax and checks that a supported parenthesized read
still compiles. The example fold again resolves its runtime callback
normally, and each example resolves the finisher after evaluation. A
relative runtime load now changes both display lines in a two-example
submission. The new regressions failed on the previous revision and
passed on the fresh fixed build. Five uninstrumented runs put the
256-example checked submission at 1.748 ms (1.640–1.853). Both native
benchmark documents passed their expectations in the fixed build.
The original bracket workload took 18.842 s and is back above target.
Ten draws took 0.109 ms, tokenization 0.271 ms, sort by length
0.0023 ms, exact arithmetic 0.072 ms, and catch/throw 0.00021 ms
in those full-document samples. All 103 tests passed in the full
native suite on fresh startup images.

## Five reader and REPL latency targets

Use five serial native samples with the development shell. The three pipe
cases start a fresh CLI, receive the same two bytes (a followed by LF),
and must each finish within a 20 ms median. The bracket shorthand read on
a fresh queue and the complete 256-example REPL submission each have a
1 ms median target. Verify the expected results, including lookahead,
consumption, public bracket parameter identity, and runtime rebinding
between examples. Run the native tests and both benchmark documents.

**First experiment.** Compare main at `354bee4` with the repairs at
`e1cfdb8` using a trivial invocation and then each stream probe in its
own process. Separate byte acquisition from the public character table
lookup by timing the existing primitive and the lookup independently.
The preceding concurrent screen measured 14.2 versus 47.5 seconds for
`rdc`, 79.4 versus 111.3 seconds for `peek`, and a 120-second timeout
on both builds for `read`. Those are diagnostic samples.

**Serial regression screen.** Fresh native invocations under `direnv exec .`
on the same machine, with stdout checked after process exit, measured
13.478 s on main and 44.740 s on the repaired PR for `rdc`. For `peek`
the times were 75.763 and 107.612 s. Both `read` processes exceeded
180 s. A quoted symbol took 12.5 and 14.4 ms. Each entry is one sample.
Removing the public `read` specialization alone still gave 47.033 s for
`rdc`. An instrumented repaired build recorded 34,853 declined library
calls after the live `bbuf` binding changed. Evaluating the character
table lookup for the complete byte took 301 ms before formatting.

**Character formatting.** On the repaired build, returning a literal
character took 572 ms including startup, nearly the same as reading and
printing one primitive bit (564 ms). The reference printer sends a
backslash and the character to its output queue. Construct those two
characters in the existing Bel formatter when the printer snapshot is
valid. Five fresh CLI invocations on the trial build printed the exact
expected bytes in 13.625, 13.329, 12.453, 11.996 and 12.694 ms
(median 12.694 ms). Workloads that update the input buffers still
require an end-to-end fix.

**Stream guard experiments.** A guarded Bel reverse lookup for finite text
cut a complete `gets` probe returning a boolean to 14.5 ms, but `rdc`
still took 38.16 s. Isolating the list library's transitive guard alone
gave 11.71 s for `rdc`. Together with the lookup and character formatter,
the screen gave 4.75 s for `rdc`, 67.89 s for `peek`, and a 90 s timeout
for `read`. In a phase-timed repeat of `peek`, evaluation took 4.60 s
and printing took 64.67 s. The write to the live lookahead cell had
invalidated the compiler for the rest of the process. Tracing the
guard's roots showed that only the captured public `cbuf` binding held
this cell. Public queue reads and the printer's queue round-trip never
consult either stream buffer. Keeping both buffers live while preserving
syntax guards on other bindings gave 4.90 s for `rdc` and 4.62 s for
`peek` with the trial lookup. All figures here are individual diagnostic
runs. A 3,707-sample evaluator profile of the remaining `rdc` time
attributed 38.5% to lookup, 27.4% to primitive application, and 22.8%
to general application.

**Buffer correction isolated.** With only the live-buffer guard correction
and the Bel character formatter in the working tree, fresh end-to-end
screens produced the expected output for all three commands: `rdc`
10.917 s, `peek` 11.269 s, and `read` 24.827 s. Adding the experimental
text lookup brought `read` to 11.709 s. The focused lookahead test
checks two peeks, including the explicit stdin alias, then consumes the
character and verifies the public buffer is empty. It passed on fresh
startup images. The two existing printer tests passed. The scoped
lookup is still a scratch experiment. Suppressing ordinary-pair cache
invalidation in a diagnostic build had little effect on the remaining
`rdc` and `peek` times (4.67 and 4.64 s). Keep the existing invalidation
behavior.

**Public brackets.** The public bracket handler wraps a body in a
function with its own quoted parameter list. At reference installation,
invoke that handler with an empty body supplied by a local binding of
`rdlist`. Save its actual parameter pair in the startup image. Give the
public cursor reader that pair in its root frame, including for nested
brackets. The private source reader keeps its original quoted pair.
Update the audited `reader-close` hash for this change. An initial scratch
build without this hash update selected the interpreter fallback.

Five serial executions of the unmodified bracket benchmark fence under
`direnv exec .` measured **0.366 ms median (0.365–0.373 ms)**, down from
18.842 s in the earlier repaired-PR screen. Raw samples in milliseconds:
0.364583, 0.368000, 0.373000, 0.364916, 0.365792. Three focused native
tests passed on fresh startup images. They check live `syn` replacement,
the original queue tail, compiled and interpreted parameter-pair identity,
and the same identity at both levels of a nested bracket form.

**Reverse character lookup.** Compile the finite-spine check and the Bel
loop that implements default `gets` on a string needle. Use the existing
public library guard. For a match the loop returns the original entry.
Explicit comparators, unsupported entries and non-text needles use the
public implementation. Six CLI checks covered those paths, duplicate
matches, live cdr mutation, empty text, and a miss. On fresh processes,
five serial `a` plus LF probes under `direnv exec .` gave the following
milliseconds from spawn through exit. Each output was checked after timing.

| Workload | Five samples (ms) | Median (ms) |
| --- | --- | ---: |
| rdc | 4611.124, 4546.759, 4562.620, 4656.230, 4559.034 | 4562.620 |
| peek | 4664.741, 4717.955, 4789.555, 4678.127, 4671.092 | 4678.127 |
| read | 11871.215, 11863.025, 11947.841, 11747.668, 11877.963 | 11871.215 |

On the preceding buffer-only correction, all 104 native tests passed. Both
full benchmark documents passed with that correction and the bracket fix.
The complete slow document measured bracket read at 0.362 ms and piped
`rdc`, `peek`, and `read` at 11.606, 11.377 and 24.725 s. With an
already-populated character buffer on that build, warm evaluation took
119 ms for `peek` and 143 ms for `rdc`. The following unbuffered `rdc`
took 11.27 s in the same process. Both the public call machinery and the
decoder need further work to reach a 20 ms fresh-process budget.

**Checked REPL screens.** Lowering pure parser predicates and passing
fixed parse results directly to their callers measured 1.411 ms median
(1.349–1.427) in the full checked batch. Adding compiled fence and
scanner helpers measured 1.309 ms (1.139–1.488). Both trials kept the
ordinary fold and live example finisher. They are scratch candidates.

**Shared VM experiments.** The `inwhere` check runs on ordinary variable
references and application. Its canonical `begins` predicate compares
the location marker structurally. Compile a bounded check for the
ordinary one-cell marker, returning the original frame tail. Keep the
reference path for other marker shapes. On the reverse-lookup candidate,
one piped screen improved to 3.289 s for `rdc`, 3.264 s for `peek`, and
8.302 s for `read`. This scratch change still requires confirmation.
Separately, four inline lexical slots on the REPL scanner candidate
measured 1.132 ms median (1.121–1.317) across five full checked
submissions. The trial used private startup images. The repository
still uses the original scope representation and image format.

On the retained reverse-lookup build, five further serial bracket
samples measured 0.377, 0.369, 0.372, 0.402 and 0.367 ms (median
0.372 ms). The full checked submission measured 1.826, 1.763, 1.777,
1.832 and 1.786 ms (median 1.786 ms). The lookup regression passed on
fresh startup images. The scratch location-marker test also passed for
an independently allocated equal marker, a mismatched marker, a binding
frame, an empty stack, and identity of the returned live tail.

**Location-frame check retained.** Five serial CLI samples per operation
with the compiled marker check produced the following medians and ranges.
All 15 outputs matched after the measured interval.

| Operation | Median (s) | Range (s) |
| --- | ---: | ---: |
| rdc | 3.198 | 3.192–3.241 |
| peek | 3.269 | 3.239–3.364 |
| read | 8.364 | 8.282–8.461 |

The previous reverse-lookup build completed all 105 native tests.
The additional native marker test and ordinary-document attachment test
passed on the marker build. A follow-up that compiled variable lookup
and reused the public cell index measured 3.063, 3.027, and 7.737 s
for `rdc`, `peek`, and `read` in single runs. Those incremental
improvements fall below the 10% screening threshold.

## Five-workload recovery — stream dispatch and checked examples

The compiled Bel reader still spent seconds per public stream call after the
location-marker fix. An ordinary Bel stream loop now uses the same nonblocking
bit primitive, character table, and public bit and character buffers. The word
reader retains the delimiter as lookahead and hands unusual spellings to the
public parser. Rust supplies the existing dispatch context and a guard against
writing interpreter syntax through an aliased buffer cell.

Five serial native CLI processes, each receiving `a\n`, produced the following
wall times in milliseconds. Output was compared after process exit.

| Operation | Previous median | Guarded trial median | Trial min–max |
| --- | ---: | ---: | ---: |
| rdc | 3198 | 14.303 | 13.764–183.354 |
| peek | 3269 | 14.396 | 13.751–14.660 |
| read | 8364 | 15.177 | 14.781–15.582 |

The cold first process accounts for the upper rdc sample. Initial experiments
found two issues. Wrong-direction streams lost the public error quoting, and
changing the public word parser also disabled the character reader. Returning
primitive errors to the live Bel handler restored byte-identical stderr.
Giving character operations their own dependency set restored the original
parser-rebinding probe on the same input. The latter build passed focused native
tests and CLI probes for delimiter preservation, EOF, alternate character
tables, public parser and syntax replacement, partial bytes, delayed input,
and nonblocking bit reads. Final suite results and timings are still pending.

The complete checked 256-example submission measured 1.786 ms before reader
and compiler trials. Compiling parser predicates and destructuring lowered it
to 1.411 ms, and compiling the fence scanner lowered it to 1.309 ms. Guarded
calls to the live example finisher plus four inline lexical slots reached
1.072 ms (0.996–1.163). The original 256 examples and expectation stayed in
place. The result is still above the 1 ms median target.

## Checked fold and final verification

The VM now handles the tail-recursive shape of the installed Bel fold using
a continuation. It obtains the callback and the recursive callee in Bel's
evaluation order. After each callback it checks whether the syntax or global
bindings changed. On a change it evaluates the remaining tail operand in the
original lexical environment and applies the already captured callee. A
differential native test changes `cdr` or `repl-fold` inside the callback
and compares the result with the same closure running in the interpreter.
The separate relative-load regression exercises the live example finisher.

The first fold candidate measured 0.974 ms (0.911–1.141) with four inline
lexical slots. That trial moved the third captured binding out of overflow
storage, failing the existing startup-image layout test. Keeping the original
two slots and lowering literal type comparisons with the VM's existing type
classification reached 0.967 ms (0.924–0.971). This version keeps the original
startup images' scope representation. A smaller heap pair was inconclusive
(1.053 ms against 1.061 ms on the comparator without the fold), and skipping
straight to the end of a non-fence line yielded 0.984 ms against 0.974 ms.
Neither experiment was retained.

A separate empty-word test checks the source's evaluation order when reader
fuel is exhausted before looking at a non-pair cursor. Both native benchmark
documents completed on the corrected version. The Wasm build returned identical
bytes for the three pipe probes and repeated lookahead followed by consumption.
It also passed the original bracket and checked-submission benchmark fixtures.

### Five serial samples on the retained native build

Both benchmark documents and all 111 native tests passed. The table reports
milliseconds. Each pipe sample starts its own optimized CLI under the same
`direnv exec .` shell. The timer starts before spawning the child and stops
after collecting its output. Comparing the raw bytes happens afterward.
The bracket and REPL samples run the unchanged document fences and use their
reported operation time. The REPL times include parsing, evaluating, checking
and producing the transcript for all 256 examples. The benchmark's verification
of the returned transcript is outside the timer.

| Workload | Five samples (ms) | Median (ms) | Range (ms) |
| --- | --- | ---: | ---: |
| Piped `rdc` | 14.949, 14.836, 14.901, 14.594, 14.646 | 14.836 | 14.594–14.949 |
| Piped `peek` | 14.663, 14.353, 14.304, 14.589, 14.778 | 14.589 | 14.304–14.778 |
| Piped `read` | 15.443, 15.182, 15.767, 15.564, 15.527 | 15.527 | 15.182–15.767 |
| Fresh-queue bracket read | 0.367, 0.361, 0.368, 0.366, 0.369 | 0.367 | 0.361–0.369 |
| Checked REPL, 256 examples | 1.015, 0.995, 0.948, 0.973, 0.995 | 0.995 | 0.948–1.015 |

The median meets the specified ceiling in each case. One checked REPL sample exceeded 1 ms.

## Warm evaluator hotspots on main

The five existing warm fixtures have a 1 ms median target. Start with the
slowest fixture, then rerun all five and rank the remaining work. Keep the
original benchmark inputs and timing boundaries. Use the previous budget
protocol as a ceiling and finish when the targets and regression checks pass.

Five serial runs of both benchmark documents at `5079a23` under
`direnv exec .` measured the following. A diagnostic build showed the
library guard passing for all five fixtures, followed by a declined plan.

| Warm fixture | Baseline median (ms) | Baseline range (ms) |
| --- | ---: | ---: |
| Apply with or | 30.025 | 29.915–30.396 |
| Generalized assignment | 16.527 | 16.343–16.682 |
| Find with a closure | 8.066 | 8.056–8.216 |
| Nested destructuring | 4.716 | 4.675–5.049 |
| Multi-list map | 3.956 | 3.845–4.043 |

The same build put the checked REPL batch at 0.930 ms, fresh-queue brackets
at 0.338 ms, and the three fresh piped CLI cases at 13.413–14.177 ms median.
A warm 1 KiB buffered echo took 9.245 ms. These serve as regression checks.

**Apply with or.** Three-second native profiles of apply and generalized
assignment put the bulk of both workloads under the same
`evaluate_bel` fallback, with VM dispatch, argument list handling,
symbol lookup and allocation visible in both. Rebuilding historical
snapshots and running the original apply fixture once reproduced 0.827 ms
at `9485fe0`, 59.320 ms at `5f15128`, 60.225 ms at `d334bbe`, and
62.072 ms at `79df8d2`. These single samples locate the historical
regression range. Current-main measurements come from the five-run table.

A second historical screen reproduced 0.908 ms at `03f6a29` and
64.830 ms at `f02178b`. The first attempt to measure the intervening
`38997e7` exceeded two minutes and was stopped. This happened after
the source-completion integration and before the current benchmark
baseline. It does not isolate the cost to a particular commit.

**Bel apply plan.** The installed public `or` macro returns the first
true value when `apply` passes it already-evaluated arguments. The plan
uses the same result for a bounded proper literal argument list and
keeps the original value identity. It verifies the live macro and form
registry through the public compiler guards. Runtime mutations to the
macro or reduction dependencies invalidate the plan. A dynamic argument
expression, a changed macro, an improper list, or a budget miss leaves
the call to the interpreter.

A scratch trial reached 0.133 µs. An attempt to strengthen the macro
guard with a quoted descriptor first exposed an unsupported lowering
that disabled the generated compiler. After expressing the descriptor
as a list, the test still declined because the public evaluator had
installed the reference macro closure instead of the bootstrap
descriptor. The retained guard compares with the installed snapshot
and protects the macro and reduction dependencies. The focused native
test passed for empty and false-only lists, first true value, pair
identity, mutation of a previously evaluated argument list, an
effectful argument expression, and a replaced public macro. The exact
targeted sample measured 0.138 µs. The test also passed with the compiler
disabled.

Five serial runs of both benchmark documents measured **0.121 µs median**
(0.113–0.121 µs) for the original apply workload. All 40 fixtures passed.
Generalized assignment is now the slowest warm case at 17.358 ms, followed
by find at 8.628 ms, destructuring at 4.949 ms, and multi-list map at
4.017 ms. The checked REPL stayed below target at 0.946 ms. The first
sweep showed single-call shifts of 0.333 µs for integer sort and 0.167 µs
for integer comparison. In five alternating samples with 10,000 calls per
sample, integer sort was 1.877 → 1.900 µs (+1.2%) and comparison was
1.344 → 1.330 µs (−1.0%). Both ranges overlapped. The original single-call
shifts did not reproduce at the regression threshold.

**Generalized assignment breakdown.** With the same fresh local list,
binding and returning it took 4.709 ms, reading its second element took
4.825 ms, and resolving the same place with `where` took 12.280 ms.
Writing through the place took 12.982 ms when the assignment result was
returned. Returning the complete list after writing took 17.404 ms, and
assigning the local variable itself took 9.540 ms. These one-sample runs
identify location resolution and evaluation of the surrounding binding as
the next costs to investigate.

**Pair-location screen.** In a scratch build, the existing library
guard allowed the Bel evaluator to construct the canonical location
for a one-argument car, cdr, or cadr call. The candidate still passed
the phase fixtures and left an unsupported target to the ordinary
location predicates. It lowered the nested location probe from 12.280
to 5.140 ms, and the complete assignment from 17.404 to 10.143 ms.
Constructing and returning the local list took 4.925 ms on the same
build, which leaves significant unrelated evaluator cost. The location
candidate is still experimental. Verify custom location predicates,
argument and value evaluation order, dynamic bindings, and errors
before retaining it.

**Ordinary macro assembly screen.** The pair-location trial still spent
roughly five milliseconds on the surrounding local binding. In a second
scratch build, the Bel evaluator assembled the original let and do expansions
directly after checking the ordinary library context. On the same phase
fixtures, local binding took 0.938 ms, nested location resolution 1.075 ms,
the assignment expression 1.543 ms, and assignment returning the complete
list 2.277 ms. These are single samples. The remaining cost includes closure
construction for the generated fn forms. The next trial checks whether the
existing library guard can avoid repeated comparisons of the canonical fn
helpers. Retain the original dynamic and user-defined fallback paths.

Reusing the guarded ordinary context for canonical fn helper
validation lowered the complete assignment phase to 1.906 ms in a
scratch sample. Also assembling set's existing expansion directly
measured 2.002 ms with the remaining phase times moving in the same
direction. That incremental change is inconclusive.

**Lexical planning screen.** A separate Bel plan lowers an ordinary
one-body let into an immediate VM closure and a canonical list call
into a fresh spine. The binding-only and nested read probes measured
1.433 and 2.217 µs in this trial. The assignment fixture still entered
the reference evaluator. The next candidate plans writes only to the
spine this same scope just allocated. The initializer, right-hand
side, and final expression still run in the original order. A scratch build ran the full assignment fixture
at 0.292 ms. The optimization is now on the working branch for
confirmation. Five serial runs of both benchmark documents put the
same assignment at **0.286 ms median** (0.274–0.295 ms). The native
test passed with compilation enabled and disabled, including writes
to car and cdr locations, preservation of shared elements, fresh
result identity, and a locally shadowed location function. A
separate direct CLI probe installed a custom cadr location and
returned (z b c) on both the baseline and candidate. One of the
full-suite batches ran during other build and test work and several
unrelated timings moved by more than 10%. The five-pair recheck
alternated the two binaries on thirteen identical fences and
did not reproduce those changes. The largest increase was 2.8%
for brackets. The assignment was 18.569 → 0.271 ms median on
that comparison. The checked REPL median was 0.9997 ms, near
its ceiling, and cold startup was 13.965 → 13.150 ms.

The remaining warm cases rank as find (8.974 ms), nested destructuring
(5.220 ms), and multi-list map (4.296 ms). A find trial builds an ordinary
effect-free VM closure, uses the reference equality rule for comparisons
with a known atom, and searches left to right with a Bel loop. It returned
the original element in the unchanged fixture in 6.608 µs in one native
sample. Test captured variables, callback effects and short-circuiting
before retaining it.

**Find confirmation.** Five full-suite runs confirmed that compiling
the checked callback keeps the original find case at **7.167 µs median** (6.833–7.750 µs). The
native test passed with compilation enabled and disabled. It covered
the original element's identity, short-circuiting before an invalid
later element, a captured lexical variable, an effectful predicate,
and a rebound equality function. Nested destructuring (5.262 ms)
and multi-list map (4.328 ms) are the remaining warm targets. Run the
final comparison alternating the same binaries and fixtures, because
the nonalternating runs also captured machine-load variation.

**Nested destructuring.** The planner now uses the bootstrap pattern
binder for bounded ordinary pair patterns with distinct names. It
extends the lexical scope before planning the body and uses the same
reference fallback for optional bindings, typed patterns, or a failing
shape check. The unchanged fixture took 3.558 µs in the scratch build and
**3.562 µs median** (3.517–3.663 µs) across five full-suite runs.
The native regression passed for dotted-tail identity, optional
default evaluation, a shadowed helper, and the reference underargs
error. In a bounded probe with all AOT disabled, these cases
each exceeded 45 seconds on both main and the candidate. The
combined native regression also invokes the reference evaluator
directly to compare the dotted tail and the exact error while keeping
the existing interpreter helpers compiled.

**Multi-list map.** Reuse checked callback planning for an ordinary
closure or a known pure fixed-arity function. The Bel loop stops when
any input runs out and preserves callback order and result identity.
It returns to the interpreter for callbacks with visible effects.
The unchanged two-list fixture took 26.392 µs in the scratch build.
The focused test passed with compilation enabled and disabled, including
a three-list closure, the shortest-list boundary, an empty input, and
an effectful callback left to the reference evaluator.

### Combined confirmation

Compare main at `5079a23` with the combined implementation at `5370578`.
Build the native executables under `direnv exec .` and run both benchmark
documents five times per binary with the order alternating in each pair.
The original 40 fences and their expectation checks remain intact.
The [paired results](results/warm-hotspot-paired.tsv) include all samples,
medians, ranges, and percent changes in milliseconds.

| Warm fixture | Main median (ms) | Combined median (ms) | Combined range (ms) |
| --- | ---: | ---: | ---: |
| Apply with or | 31.702575 | 0.000125 | 0.000113–0.000133 |
| Generalized assignment | 17.547750 | 0.265375 | 0.259292–0.298083 |
| Find with a closure | 8.782542 | 0.007000 | 0.006834–0.007666 |
| Nested destructuring | 5.045225 | 0.003275 | 0.003146–0.003354 |
| Multi-list map | 4.165500 | 0.029875 | 0.029292–0.032458 |

All five targets passed in every candidate sample. No median increased by
10% in the full comparison. The largest increases were 25-character
concatenation (8.8%), the reader-only paste (5.5%), and the 16-item traversal
(5.4%). Each pair of ranges overlapped. Five alternating batched
rechecks with the same inputs and expectations used 5,000 calls each for
concatenation and traversal and 250 calls for the reader. The paired medians
were 51.525 → 51.349 µs for concatenation, 8.933 → 8.878 µs for traversal,
and 0.710 → 0.691 ms for the reader. The increases did not reproduce.
The checked REPL moved from 0.965
to 0.883 ms median, bracket reads from 0.370 to 0.354 ms, and the three
piped CLI medians held at 13.987–15.110 ms. The warm 1 KiB buffered echo
measured 9.408 ms median (9.393–9.594) across three samples.

All 116 native tests passed. The same five warm fixtures and the checked
REPL passed under Wasmtime. Generalized assignment, the slowest of the
five in that Wasm sample, took 0.355 ms. Native and Wasm stream checks
passed, including buffered UTF-8 frames and the existing bit-reader cases.

## Numeric printing and input

The starting revision is `83cc1ea`. A warm batch of the actual numeric
operands for `(+ 1 1)` measured 1.949 µs median. The CLI reading, adding,
and printing the same source took 702.094 ms median. A bare integer took
703.4 ms in a separate probe, while returning the type of the addition
took 14.5 ms. Printing directly into a Bel queue also incurred the delay.

The printer's four-predicate `pcase` took 500.35 ms in a fresh CLI probe,
compared with 24.32 ms for an equivalent flat predicate sequence. These
probes include process startup. Entering `prnum` directly and collecting
the output in a queue took 72.49 ms for an integer. Generic `print` into
a queue took 653.66 ms. A fresh CLI `1.5` took 4.265 s, and returning its
type took 1.095 s, which gives decimal input its own acceptance case.

Add seven fixtures to the existing slow suite and preserve all original
cases. Loaded `pcase` has a 0.1 ms median ceiling. Loaded integer and
fraction formatting and decimal parsing have a 1 ms ceiling. Fresh CLI
`1`, `(+ 1 1)`, and `1.5` have a 20 ms ceiling. Compare exact rendered
text and CLI stdout. Parse one decimal in the loaded reader and check the
resulting number structurally. Run five samples serially under
`direnv exec .` and report the median and range.

Start with integer printing, then rerank the verified paths. Keep numeric
spelling and the generic reader and printer behavior for custom bindings.
The baseline build adds benchmark instrumentation only.

Five serial samples of all 20 slow-suite fixtures passed, and one regular
suite run passed all 27 examples. The exact stdout check rejects alternate
spelling, even for a spelling of the same number.

| Numeric I/O fixture | Baseline median (ms) | Five-sample range (ms) |
| --- | ---: | ---: |
| `bel-pcase-number` | 481.934 | 481.256–485.873 |
| `bel-format-integer` | 688.818 | 685.749–708.809 |
| `bel-format-fraction` | 3130.328 | 3120.221–3153.162 |
| `bel-read-decimal` | 1074.912 | 1068.845–1088.907 |
| `cold-print-integer` | 708.198 | 700.729–710.955 |
| `cold-add-and-print` | 704.371 | 702.726–711.029 |
| `cold-read-and-print-decimal` | 4243.256 | 4221.142–4268.903 |

### Numeric I/O trials

**Formatting.** The loaded formatter's first trial moved integer and
fraction formatting to 41.5 and 39.5 µs. The same build took 13.30 ms
for a fresh `1`, and 13.01 ms for `(+ 1 1)` including startup and
printing. The parser still took 1.08 s for `1.5`. The Bel formatter
checks the real and imaginary parts, bounds the unary counts, and builds
the reference decimal digits and optional fraction suffix. It uses the
existing printer snapshot guard and falls back on unsupported values or
changed snapshot dependencies. An initial refactor exposed the AOT
emitter's unsupported `caddr` expression and disabled emission. Using
`car` and `cddr` restored the generated entries.

**Predicate dispatch.** The next trial took 4.5 µs for the original
loaded `pcase` fence. The public planner binds the subject once and
lowers the canonical predicates into ordered branches. It checks the live
transformer, predicates, and library dependencies before planning. A
noncanonical or effectful predicate leaves the form to the evaluator.
The single-sample rerank put loaded decimal input and the fresh decimal
command ahead of all other remaining work.

**Decimal input.** The combined smoke run took 97.3 µs for loaded
`1.5` and 14.48 ms for fresh CLI `1.5`. The ordinary Bel word reader
asks the existing guarded library dispatcher for the canonical
`parseword` specialization. The Bel code recognizes bounded base-ten
decimals and reduces them using the existing unary arithmetic. It
declines fractions, complex numbers, and nondecimal or oversized words.
The first emitter trial rejected a quoted list in a compiled let and a
generic equality expression. Using supported list construction and the
existing identity-by-element comparison restored all generated entries.
These are smoke measurements. The paired suite below is the acceptance
check.

### Paired confirmation

Build the baseline at `80a4051` and the combined candidate with
`direnv exec . ./coworkers/rbel-bootstrap/build.sh /path/to/rbel`.
On the same arm64 Darwin host, run both benchmark documents five times
per binary with `direnv exec . /path/to/rbel --benchmark DOCUMENT`.
Alternate baseline-first and candidate-first pairs, one process at a
time. Each build checked all 27 regular and 20 slow fixtures on every
pass. Warm calls reuse the loaded evaluator. Fresh CLI measurements
include process launch and stdout collection. The fixtures check warm
expectations before timing and cold stdout after timing.

| Numeric I/O fixture | Target (ms) | Baseline median (ms) | Combined median (ms) | Combined range (ms) |
| --- | ---: | ---: | ---: | ---: |
| `bel-pcase-number` | 0.1 | 484.374 | 0.003750 | 0.003681–0.004333 |
| `bel-format-integer` | 1 | 692.723 | 0.042125 | 0.038541–0.043333 |
| `bel-format-fraction` | 1 | 3153.108 | 0.038541 | 0.037625–0.042250 |
| `bel-read-decimal` | 1 | 1085.828 | 0.093042 | 0.091166–0.107791 |
| `cold-print-integer` | 20 | 707.951 | 13.066 | 12.476–13.146 |
| `cold-add-and-print` | 20 | 712.421 | 13.645 | 13.292–14.568 |
| `cold-read-and-print-decimal` | 20 | 4276.468 | 12.824 | 12.576–13.944 |

All seven gates passed in every candidate sample. No benchmark median
increased by 10%. The largest increase was piped `read` at 6.1% (14.532
to 15.423 ms, with overlapping ranges). Piped `rdc` and `peek` both
stayed below 15 ms median. The 256-example checked submission measured
0.938 ms and the bracket reader measured 0.353 ms. The reader-only paste
measured 0.669 ms. [All samples and ranges](results/numeric-io-paired.tsv)

Native focused checks cover predicate order, short-circuiting, live
predicate and numeric parser overrides, exact numeric output, and
replacement of the private printer binding. Baseline and candidate also
matched `id` checks on shared unary tails for `1.5`, `-.5`, `2.`, and
`-0.0`. The complex case still uses the reference printer. Production
Rust changes are limited to declarations in the existing guarded
library registry.

All 119 native tests passed. Wasmtime passed the four loaded numeric
fixtures, the bracket reader, and the checked REPL submission. The
loaded decimal reader took 0.167 ms in the Wasm sample. The native and
Wasm stream integration checks passed, including buffered UTF-8 lines,
EOF, and mixing safeguards. The native check also exercised `rdc`,
`peek`, and `read` with the producer pipe left open.

## Dungeon Crawler printer benchmarks

The local Dungeon Crawler REPL profile at `b580632` found two long
printing paths. The exact multiline door narration took 26.812 s in
an isolated REPL and 27.626 s through CLI formatting. The same narration
on one line took 4 ms in the REPL. During the prepared turn, the Roller
request spent 28.135 s in `(prs (list parent target sides seed))` to
make its request ID. The dice handler took 1.114 s. [Dungeon reproducer](../../../../projects/cwp-launch/repro-dungeon-repl.py)

The slow benchmark document now has one fixture for each printer path.
The first checks the exact narration spelling, including the quotes and
both newline characters. The second checks the Roller request ID using
the prepared door response at checkpoint 6, twenty sides, and seed 7.
The evaluator is already loaded, and the runner checks each expected
result before timing.

The first Roller fixture failed its expectation with escaped symbols
`¦6¦`, `¦20¦`, and `¦7¦`. Moving input construction into an ordinary
code block made the document reader prepare Bel numbers before the
timed call.

Use the optimized native binary from `b580632` on arm64 macOS with
Rust 1.100.0. Run five samples serially under `direnv exec .`. The first
sample comes from the full slow suite. For the other four, extract the
`Dungeon Crawler printing` section with its setup and pass it to
`--benchmark`. The regular suite also ran once with the same binary.

| Fixture | Median (s) | Range (s) | Samples (s) |
| --- | ---: | ---: | --- |
| `dungeon-format-multiline-narration` | 26.736 | 26.565–26.783 | 26.736155, 26.564870, 26.740899, 26.782993, 26.697096 |
| `dungeon-prs-roller-request-id` | 26.458 | 26.365–26.550 | 26.457923, 26.429254, 26.550457, 26.365041, 26.544794 |

All 27 regular and 22 slow fixtures passed. Both new fixtures passed
their exact-output checks in all five samples.

## Shared execution and printer experiment

The independent workload reads the GM inbox at checkpoint zero through
public `cwr/read-resource` in a prepared Dungeon Crawler graph. The
expected record has checkpoint and version zero and data `((items nil))`.
Five serial native samples under `direnv exec .` on the benchmark baseline
measured 81.755, 82.911, 85.137, 86.288 and 87.627 ms. Graph construction
and checking the entire record were outside timing.

Phase probes on flat strings ending in LF gave the following individual
call timings in seconds. Each probe evaluates its expression and returns
`t`. The escape probe maps the quote/backslash test across the input.
The queue probe maps `enq` into a fresh queue. The direct `prstring` probe
includes escaping and queue writes. These phases overlap.

| Characters | `namedups` | Escape tests | Queue append | Direct `prstring` |
| ---: | ---: | ---: | ---: | ---: |
| 8 | 1.100 | 0.024 | 0.138 | 0.255 |
| 32 | 4.327 | 0.082 | 0.534 | 0.882 |
| 128 | 16.739 | 0.329 | 2.195 | 3.734 |

In a separate diagnostic build, an eight-character `namedups` call
reached guarded dispatch for `cons` 1,147 times, all routed to the
existing host closure. It reached `cells` and `simple` 17 times each.
Neither has a registered target. This count includes the CLI evaluation
and result formatting. The public `prnice` path for nonstrings explicitly
passes nil for the duplicate table, so the multiline discovery result
alone cannot account for the Roller timing.

The stock public printer took 10.105 s to print the symbol
`dungeon-crawler` into a fresh queue. Its `prsymbol` calls `saferead`
to decide whether to escape the name. The Roller input contains three
symbols. The phase timing includes queue writes.

The following native trials used scratch builds from `5f2d66e`.
Each row is a screening sample. Only the selected implementation went
through the five-sample confirmation. All three outputs were checked.

| Trial | Prepared graph read, ms | Narration, s | Roller, s |
| --- | ---: | ---: | ---: |
| Stock medians | 85.137 | 26.736 | 26.458 |
| Guarded compiled `simple` and numeric shape predicates | 83.077 | 5.672 | 25.680 |
| Dispatch matching host closures for `spa`, `spd`, `symbol`, and `function` | 76.000 | 26.052 | 24.890 |
| Index both printer and public global binding cells and invalidate on writes to indexed pairs | 82.280 | 24.535 | 28.983 |
| Lower closed fixed-arity calls at the interpreter boundary with the existing Bel planner | 86.639 | 29.073 | 28.246 |

Rejected all four. The predicate trial sped up the discovery walk but
missed the graph threshold. The matching-closure trial missed both
printer thresholds. The scoped binding index and the general call trial
each made at least one printer slower. The latter tried a bounded
32-step plan, declined free variable reads, cached successful plans
at the current mutation revision and remembered unsupported closures.
These results apply to those implementations and workloads.

The shared printer trial uses a fresh reversed character list. Flat
strings check the spine for cycles, then escape their characters in
one pass. For a tree of ordinary symbols and real numbers, the list
traversal tracks pair identity and a finite work budget. Unsupported
or repeated pairs defer to Bel's printer before any output becomes
visible. Public `prs` checks its original transitive dependencies,
including the original public `prsymbol`, before using this renderer.
The code lives in the bootstrap and the existing compiler registry.
[Phase probe inputs](results/dungeon-printers/phases.rbel.md)

An eager version built the public printer guard during startup and tried
the new tree path before checking the existing real-number formatter.
Integer formatting regressed from 0.0427 to 0.0489 ms and fraction
formatting from 0.0415 to 0.0515 ms across five pairs. Both regressed by
more than 10% in every pair. The revised implementation tries the
existing numeric path first and builds the public dependency map at
the first public `prs` call through guarded dispatch. In a focused five-pair retest, the
integer and fraction medians were 0.0322 and 0.0315 ms.

### Final confirmation

Retained the shared printer. Every native sample for each printer was
under 1 ms. The general closure trial missed its independent graph
read threshold. The renderer had little effect on that workload.

| Native workload | Baseline median | Candidate median | Candidate range |
| --- | ---: | ---: | ---: |
| Format multiline narration | 26,736.155 ms | 0.078 ms | 0.076–0.091 ms |
| Public `prs` on the Roller ID | 26,457.923 ms | 0.474 ms | 0.468–0.484 ms |
| Prepared `cwr/read-resource` | 83.493 ms | 82.686 ms | 81.167–83.216 ms |

On arm64 macOS 27.3 with rustc 1.100.0, build the native CLI with
`direnv exec . ./coworkers/rbel-bootstrap/build.sh /tmp/rbel`.
Run `direnv exec . /tmp/rbel --benchmark DOCUMENT` with
`areas/rbel/benchmark.rbel.md`, `areas/rbel/benchmark-slow.rbel.md` and
`projects/rbel-performance/dungeon-graph-read.rbel.md`. The five pairs
alternated build order. The two original printer baselines come from
the five samples above. For the other slow baseline cases, the runner
kept every setup block and omitted just those two measured fences.
The paired graph baseline is a fresh measurement of the same fixture.
[All 50 workloads, individual native samples in milliseconds](results/dungeon-printers/paired.tsv)

No suite median regressed by more than 10%. The largest increase was
sort by length, from 2.125 to 2.292 microseconds (+7.9%). Piped
`read` moved from 14.90 to 15.60 ms and cold startup from 13.50 to
13.99 ms. The checked REPL submission stayed under 1 ms in all five
candidate samples.

The optimized native test build passed all 126 tests. A focused rerun
also checked that mutating the snapshot's printer affects both multiline
and tree output. The new tests cover shared and cyclic pairs, a dotted
character pair, dynamic `outs`, rebinding `prsymbol`, and an effectful
argument evaluated exactly once. The same candidate built with
`--target wasm32-wasip1` passed the two exact printer expectations
under Wasmtime in 0.087 and 0.640 ms and the prepared graph expectation
in 186 ms (one sample each).

The unmodified PTY reproducer used its normal Nix launcher and a warm
binary cache. Startup took 0.870 s (previous warm check 0.877 s). The
adventure load went from 75.418 to 17.787 s, examining the bell from
63.616 to 6.144 s, and leaving the crypt from 64.357 to 6.568 s.
These are individual end-to-end observations. The exact submissions
and output bytes for the load and both moves matched the profiled
stock run, including the GM reply and eight conversation messages.
There were zero provider calls. On both builds the driver terminated
the REPL after its post-measurement EOF timeout.
[Warm REPL submissions, output and timings](results/dungeon-printers/warm-repl.json)

## Warm Dungeon move latency

The acceptance measure is the median of five provider-free runs of each
complete move, from the PTY submission through the next REPL prompt.
Each median must be below 20 ms, with the same submitted forms and visible
results as the stock driver. Adventure setup and startup have separate clocks.

On merged `d9107ec`, the stock CPU probe measured 6.124 and 6.566 s
for the two moves. A separate timing-only run added stderr markers at
the existing move boundaries. Examine took 6.169 s and exit took
6.628 s. The synchronous `cwr/request-invocation` portion accounted
for 5.539 and 5.597 s respectively. Sending the message took 266 and
270 ms. Awaiting the already-completed outcome took 98 and 96 ms.
Each of those smaller operations also exceeds the entire move budget.

The first VM experiment binds plain positional closure arguments without
constructing a continuation for each argument. The trial keeps the
ordinary evaluator for optional or destructured arguments and for a
nonempty process queue. Screen on the independent prepared graph read
and rerun the real moves before considering retention.

The positional trial produced identical load and move output. The
graph read took 78.73 ms, and the moves took 5.958 and 6.374 s.
Set it aside after screening. A separate scratch trial reused the
existing library guard for canonical `fn` expansion dependencies
and constructed the canonical `let` expansion from its operands in
Bel. The graph read took 39.12 ms and the moves 3.860 and 4.133 s,
again with identical output. These are single screening samples.

A four-second macOS sample during the bell submission on stock main
recorded 1,669 stacks. Of those, 99.5% were inside Bel evaluation.
Allocator leaf frames accounted for 19.5%, list-to-argument conversion
9.9%, and symbol lookup 7.5%. A separate trace that wrapped every CWR
call distorted recursive graph setup enough to stop that trace.

Extending the shared macro trial to `with`, `or`, `and`, and `do`
reduced the prepared graph read to 29.52 ms and the moves to 2.596
and 2.785 s. The load and both moves had exactly the stock output.
This remains a scratch result pending semantic checks.

On that build, timing only major CWR operations put the bell move's
Roller handler at 614 ms and result submission at 911 ms exclusive of
other traced calls. The handler and its output validator independently
calculate `(mod 7 20)`. In separate expectation-checked probes with
operands prepared before timing, the modulus took 561 ms and
`(floor (/ 7 20))` with the ratio prepared took 251 ms. Direct
division alone took 0.006 ms. Stock measurements were 1.082 s,
762 ms, and 0.006 ms respectively. The existing division measurement
could not predict the cost of these composed numeric operations.

To split the prepared read, use the same fresh GM session, checkpoint,
and inbox reference as the end-to-end graph fixture. On the macro
prototype a checked read took 31.67 ms. Authorization took 17.00 ms
including 4.77 ms for session binding. The record visibility check
took 8.00 ms including 6.60 ms to find the record by reference and
checkpoint. A single `get` on the prepared record list took 0.57 ms.
These timings overlap. Each timed subcall included an identity check
against the graph or the expected cell. The macro screening build
passed all 126 existing native tests.

With top-level evaluator timers on the macro prototype, setting the
bell result took 2.830 s out of a 2.868 s submission. Setting the exit
result took 2.872 s out of 3.079 s. The exit submission also evaluates
four example forms; querying reply text took 74 ms and querying the
conversation length took 111 ms. Time outside all recorded top-level
evaluations was 32 ms for bell and 18 ms for exit. The timers write
diagnostics during the run, so these last figures include tracing
overhead. Final acceptance uses the ordinary uninstrumented PTY.

The retained macro candidate at `a6f3a6f` copies each splice spine
that PG's expansion would allocate. A locally rebound `fn` can expose
and mutate that spine. All 131 native tests passed, including that
case. One direct PTY screen on this version measured 9.496 s to load
and 2.846 s and 3.071 s for the moves, with other builds active.

A subsequent arithmetic trial routed ordinary real `floor` and
nonnegative real `mod` through bounded Bel helpers. On the earlier
macro build, the two prepared operations fell to about 0.18 ms and
0.23 ms respectively. A direct PTY run on that combination took
8.772 s to load and 1.571 s and 1.774 s for the moves. All three
outputs matched the stock run. These are single screening runs.

With the arithmetic prototype enabled, instrumentation around
individual calls in the bell move counted 26 calls to `cwr/demo-find`
(289 ms total), 25 to `cwr/demo-session-binding` (185 ms),
10 to `cwr/demo-authorize` (128 ms outside traced children), and
26 to `cwr/demo-read` (101 ms outside traced children). These costs
motivate checking which predicates actually reach the VM when
ordinary Bel closures capture a caller's lexical variables.

Counters enabled only around the bell move's assignment recorded 4,583
public function calls and 1,122 macro calls on the combined trial.
The library guard admitted 1,350 calls. It declined 357 because of the
callback, including 167 calls to `some`, 104 to `keep`, and 52 to
`find`. Both calls to `mod` together used about 0.06 ms inside the
guarded implementation. On the reviewed combination an independent
one-second native sample collected 714 stacks during the bell move.
The top leaves included VM dispatch (76), list decoding (63), symbol
lookup (51), and argument evaluation (46). These observations support
two separate trials: admitting captured predicates and compiling more
of the evaluator's own Bel transitions.

The final numeric implementation adds two entries to the existing Rust
library registry. Validation, arithmetic and normalization run in plain
Bel. Three focused native tests passed, including negative fractions,
cell identity, cyclic numerator rejection, and live dependency changes.
One test calls the helper directly to verify that a zero divisor
declines. The reference evaluator can spend more than a minute in that
case. A separate public call proves that rebinding division after a
successful modulus reaches the replacement. All 26 existing public
AOT tests passed in the focused run.

The whole-closure screen on the arithmetic and macro combination took
1.071 s and 1.172 s for the two moves, with exactly the stock load and
move outputs. Prepared graph reads took 13.56 ms. The scratch compiler
lowers captured predicates and destructuring. Review identified cache
retention, quoted-default identity, and higher-order alias handling as
conditions to verify before integrating it. A separate direct-`let`
evaluator frame was rejected: only 6 bell and 8 exit admissions fell
outside `std/field`, and total move time increased in the screen.

Instrumentation on the numeric and macro combination recorded
1,415,993 non-AOT bootstrap closure entries in the bell assignment.
The leading closure, `host-expand-pattern-fn`, accounted for 286,867.
These counters updated private Rust maps without changing Bel's mutation
revision. The trace adds time, so use the uninstrumented PTY to judge
whether reducing host expansion improves latency.

**Integrated macro and arithmetic candidate at `446fd73`.** Five warm
launches of the unmodified repository reproducer measured median
startup 909 ms, load 8.749 s, bell 1.661 s (1.567–1.920), and exit
1.863 s (1.758–1.994). Each run used `direnv exec .`, recorded zero
provider calls, and matched the stock submission and output strings for
the load and both moves. Two extra runs rebuilt the binary at launch
after test-source edits and are excluded. Other builds and tests were
active on the machine. On this macOS host the reproducer can stay in
`waitpid` after writing its complete JSON. The driver ended that
process only after validating the saved records, beyond the timed
boundary. [Five warm samples](results/dungeon-moves/guarded-macros-arithmetic.tsv)

**Document reading on the same build.** Passing each original fence
body to `rbel/repl-read` with its source already prepared took 19.96 ms
for the bell code and 0.94 ms for its example (medians of five samples,
each averaging five calls). The exit code and examples took
2.41 ms and 8.09 ms respectively. These probes checked for a successful
parse and never evaluated the forms. Replacing the bell's words with
same-length alphabetic strings took 19.98 ms. Shortening each word to
one character took 7.04 ms. On a single 32-character identifier,
finding the word boundary took 2.14 µs, classifying the word and
returning its symbol took 751 µs, and the special-character scan within
that classification took 687 µs. Calling `sym` alone took 0.64 µs.
[Word benchmark](results/dungeon-moves/document-word.rbel.md)

At `446fd73` all 134 native tests passed. Five interleaved samples
against `d9107ec` covered every regular and slow benchmark. Three
one-call medians rose more than 10%: catch/throw, dynamic abort,
and sorting by length. All three ranges overlapped. With the same
forms and expectations timed over 10,000 calls, five paired medians
were 97 → 99 ns, 94 → 97 ns, and 1.776 → 1.730 µs respectively.
The largest remaining median increase on the regular and slow suites
was 5.0% on startup. The 256-example checked submission measured
0.989 → 1.023 ms. Focused Wasm benchmarks passed at 0.365 ms for
modulus, 0.265 ms for floor, and 40.59 ms for a graph read.
[All 49 paired benchmarks](results/dungeon-moves/guardrail-samples.tsv)

**Reader compiler admission.** Adding the existing `rbel/word-special`
function to the bootstrap compiler reduced its 32-character scan from
687 µs to 0.52 µs. The calling classifier measured 56 µs. Parsing the
unchanged bell code and example measured 5.87 and 0.28 ms, and the exit
code and examples measured 1.56 and 1.78 ms. Two new native tests
passed for punctuation, a 4,096-character word, helper rebinding, and
mutation of the scanner's own body. The change uses the existing
compiler and the existing Bel reader source.

The Wasm language harness passed the language examples in both evaluator
modes on the integrated arithmetic build. A separate CLI run of the
entire test document in one environment was stopped after seven minutes.
The repository harness installs a fresh evaluator for each private runtime
mutation test.

**Startup integration and REPL reload.** Upstream `426c09d` installs
RBel and the standard library at startup. The six experimental commits
rebased cleanly, yielding `1be4621`. Its production changes are identical
to those previously measured. On that binary `std/field` returned the
expected value without an explicit load. The modulus benchmark measured
0.235 ms.

On both startup baselines, submitting 32 identical checked examples to
the real REPL three times took about 1 ms each before loading the
adventure. The same paste took 10–11 ms after the load. Instrumentation
on the pre-rebase candidate showed compiled REPL parsing, validation,
and section execution before the first load, then zero entries to those
compiled routines during either move. Reloading the trusted RBel setup
reattached only the bootstrap compiler group. The REPL closures retained
plans tied to the previous dependencies.

The fix records whether the REPL group was active before a trusted
reload and validates it again against the new environment. If a REPL
closure has changed, its live definition runs. The independent bootstrap
group can still attach after passing its own checks. In the real PTY on
`1be4621` plus this change, all six 32-example submissions took about
1 ms, including the three after loading the adventure. The new tests
exercise the decoded REPL image, a changed finisher, and a non-REPL
environment.

Five warm runs per build of the unchanged checked-in reproducer on
clean checkouts of `426c09d` and `1be4621` measured the bell at
7,100 → 1,685 ms and the exit at 8,033 → 1,902 ms. The adventure
load took 21,416 → 7,879 ms. Each build had a separate uncounted
cache-priming run, then sample order alternated. Other builds and tests
ran on the same machine. Both builds recorded zero provider calls and
matched the stock load and both move submissions and outputs exactly.
All 137 native tests passed on `1be4621`. The newer reload fix at
`d1a99d1` is separate from these paired samples. All three of its new
tests and the language harness passed on Wasm.
[Paired samples on universal startup](results/dungeon-moves/universal-startup-paired.tsv)

A separate native PTY screen at `d1a99d1` measured 1,644 ms for the
bell and 1,874 ms for the exit. A byte comparison with `426c09d`
matched the complete terminal output, including escape sequences:
2,424 bytes for the bell and 1,306 for the exit. In a scratch build
with phase timers, work inside the Enter event outside top-level
evaluation took 8.89 and 6.16 ms respectively. Section validation,
including reading all forms, accounted for 6.25 and 3.23 ms of
those totals. A separate sample on `426c09d` collected 1,670 stacks
in the bell move. The leading leaf was VM dispatch (246 samples), then
list decoding (129), symbol lookup (126), and allocator free (125).

At `d1a99d1` all 140 native tests passed. In five paired samples of
all 49 regular and slow benchmarks against `426c09d`, the largest
median increase was 7.5% (1.125 → 1.209 µs for lookup by identity
at the end of a list).
[Paired guardrails](results/dungeon-moves/reload-guardrails.tsv)

**Private macro preparation trial, deferred.** Reusing expansions of
protected private `let` forms eliminated about 60% of first-time
function-macro expansions in the bell move. Three paired PTY samples
on `1be4621` measured median bell 1.651 → 1.486 s and exit
1.881 → 1.665 s. The prototype added a Rust guard specific to the
macro, including a copy of the transformer syntax. We deferred it in
favor of testing whether the compiler can emit captured closures
directly from their existing definitions. This preserves a useful
comparison for that experiment.

On the earlier arithmetic build, the bell assignment triggered 5,705
public function or macro applications and approximately 3.32 million
named bootstrap calls across interpreted and ahead-of-time compiled
code. Exit counted 5,775 and 3.42 million. A standalone field lookup
illustrates the cost difference: calling public `std/field` on a
two-entry record took 1.34 ms on the integrated evaluator. Calling
the same body with the same optional parameter directly in the host
VM took 4.36 µs. Both returned the expected field.

The mixed-call fixture checks reads through a loaded function, a tail
call that writes to a cell, and two nested calls that write different
values to the same cell. The final case reads the cell after each write
and checks both values in order. Five samples on `d1a99d1` measured
medians of 1.359, 2.636, and 7.622 ms. The bootstrap VM executed the
same sequential operation in 0.0188 ms with the lexical callables
prepared before timing. This roughly 400-fold gap is a diagnostic for
the public interpreter and compiler work.
[Effectful call benchmark](results/dungeon-moves/effectful-calls.rbel.md)

### Automatic startup adoption and public call costs

Main commit `6dc50db` removed redundant startup loads from CWP and CWR
documents. All ten patches rebased without changes in the range diff.
We ran the checked-in Dungeon reproducer under `direnv exec .` in two
clean checkouts, excluded one cache-warming run per build, and alternated
the order of the following five pairs. On main, the median adventure
load, bell and exit took 17.236 s, 6.214 s and 6.660 s. On `321d293`,
they took 6.228 s, 1.485 s and 1.661 s. Each run completed with zero
provider calls and the same three submissions and rendered outputs as
the reference. A second PTY capture compared the original terminal bytes
through the next prompt. Both builds emitted identical bytes for bell
(2,424) and exit (1,306).
[Raw warm timings](results/dungeon-moves/automatic-startup-paired.tsv)

A prototype compiled the loaded public field accessor, including its
optional parameter. To separate body execution from call setup, we
prepared the same callable, two arguments, expression and machine,
entered the evaluator at six progressively earlier points, and checked
that each returned `gm`. Five samples of 40 calls on the prototype gave
cumulative medians of 8.59 µs through the compiled library call,
20.68 µs through `applylit`, 31.78 µs through `applyf`, 118.11 µs
through `evcall2`, 156.73 µs through `evcall`, and 158.97 µs through
`ev`. This puts the largest observed increment around argument
evaluation and application in `evcall2`. On the integrated evaluator,
a single comparable sample through `applylit` took 1.160 ms.

Review found three behavioral regressions in the prototype. A loaded
function reading `err` inside `dyn` saw the global primitive. A function
whose parameter shadowed `fn` ignored that binding when expanding
`let`. An optional default using a global function with the same name
as its parameter lost the identity of that public function. Each
reproduced on the prototype and passed on the integrated evaluator.
The prototype remains outside the branch while these cases are fixed.

### Ordinary argument evaluation in the Dungeon moves

A scratch build of `15f9b7b` counted calls at the live `evcall2` entry
during each move assignment. It classified operands by syntax shape
before evaluation. The counts exclude the profiling hook and omit the
adventure load and subsequent REPL examples. Both submissions completed.
Of 4,537 ordinary calls for bell, 2,436 used simple names with optional
literal operands, 28 used only literals or no operands, and 2,073 had
nested expressions. Exit counted 2,476, 28 and 2,103 respectively across
4,607 ordinary calls. Each move also invoked 1,122 macros. Character-
headed lists were grouped with literals in this diagnostic. A compiler
still has to validate actual string and quote semantics before entry.
[Counts by operator](results/dungeon-moves/application-shapes.tsv)

For bell, `car` alone received simple name or literal operands 605 times.
An isolated `(id owner owner)` call with `owner` bound in the supplied
environment took 172 µs from `evcall2` in a 100-call screen. Two quoted
operands took 150 µs, and two nested `car` calls took 491 µs. These
measurements favor compiling ordinary variable reads and nested calls
together. Optimizing the literal-only case would cover under 1% of the
ordinary applications in either move.

The pure closure prototype subsequently passed the dynamic-binding,
implicit-macro-constructor and optional-default regressions described
above. The first strict stack guard also declined common loaded calls.
The mixed execution prototype preserved the effect trace when the same
continuation resumed twice but skipped the final write in a 66-form
`do` and in a long argument list. The unfixed prototype returned
`a` in both cases. The reference returned `ret` and `last` and wrote
`complete` both times. These inputs remain part of prototype review.

### Editing live user syntax without disabling the bootstrap compiler

A constructed public closure changed its own pending branch from
`old-branch` to `new-branch` while evaluating the condition. The
integrated CLI returned the new branch in 0.05 s including startup. The
pure and mixed prototypes exceeded a 3 s diagnostic timeout. Their code
protection marked user expression pairs with the same bit used to
protect bundled compiler dependencies. Editing a marked user pair
therefore invalidated the startup compiler as well.

The mixed prototype now records user-plan writes with a separate revision.
The test returned the new branch in 0.46 s including startup. A direct
guard check compiled a public closure, edited its branch, and confirmed
the canonical startup compiler guard still passed. If the first argument
of an application edited the next argument's source, the first call
returned the previously scheduled value and the second call returned
the new one, matching the reference. The revised executor also passed
both long-spine checks and the multishot continuation trace.

A real PTY screening run on the mixed build measured 4.098 s for load,
0.924 s for bell and 0.987 s for exit. The complete move outputs matched
the raw terminal bytes from `6dc50db`. This build includes an earlier
version of the pure compiler. Its timings cannot establish a separate
benefit from mixed execution or a safe combined result. The pure build
with the stricter dynamic guard measured 1.599 s and 1.745 s in one
PTY run. All 49 existing benchmark cases passed on that build in five
alternating pairs, with the largest median increase at 7.9%. A 150-call
recheck of that case, character deduplication, differed by 0.4%.

### Isolating mixed-plan admission

Two fresh diagnostic builds used the same pure compiler, mixed dispatcher
and startup sources. The control always declined mixed plans at the
admission gate. Three alternating PTY pairs used the checked-in move
submissions and compared raw output with `6dc50db` through each prompt.
All twelve move comparisons matched. With mixed admission enabled,
the median bell move fell from 1,036 to 915 ms (11.7%) and exit from
1,141 to 993 ms (13.0%). Median adventure load fell from 5,695 to
4,068 ms. Both builds still used the earlier pure compiler with known
binding limitations. This isolates the contribution of admission within
the prototype dispatcher. A corrected pure-only baseline is still needed
before selecting a combined implementation.
[All six PTY runs](results/dungeon-moves/mixed-admission-screen.tsv)

A separate move-only counter on the enabled prototype recorded 1,499
attempts and 491 admissions for each assignment. There were 706
handoffs of primitives to public function application, 284 closure
handoffs, 125 operator exits, 40 expression exits and 549 successful
pure evaluations. A one-second native sample of the bell move found
operand-list decoding on 102 of 790 sampled stacks, symbol lookup
on 67 and pure-plan construction on 42. These inclusive counts can
overlap. The next experiments target primitive dispatch and transitions
between pure work and expressions that need a public continuation.

## Dec 3 — Pure evaluator regions with dynamic binding guards

The candidate admitted a pure expression only when the live bindings it
depends on still matched. Five alternating pairs used the real PTY,
the stock submissions and the same loaded adventure. Each of the 20
move outputs matched the raw output from main byte for byte. The
driver recorded zero provider calls in all ten runs. The control used
the warm-move branch with REPL reattachment at b26ba41.

Median bell time fell from 1,609 to 1,220 ms (24.2%) and exit from
1,805 to 1,313 ms (27.3%). Load fell from 6,875 to 5,817 ms.
These measurements precede caching the dynamic dependency flags.
[Five paired samples](results/dungeon-moves/pure-relevant-pairs.tsv)

An instrumented mixed-evaluator prototype separately counted 33,905
distinct anonymous-function body pairs and 37,734 distinct body pairs
passed to host-expand-pattern-fn during the bell move. The most
frequent body head in both groups was if. The profiler retained weak
references to distinguish fresh allocations. Counts span VM and native
dispatch and measure body identities, so they cannot be read as counts
of distinct functions. This motivates measuring compiled execution of
entire pure segments, including the cost of constructing fresh bodies.

The native suite for the first paired candidate passed 148 of 150 tests.
Public apply copied its supplied rest list, so mutating the result
left the original list intact. Two invalid literal parameter patterns
returned values instead of signaling literal-parm. Both error cases
also reproduced on the later build with cached dynamic dependency
flags. A separate set of 154 parameter probes found two further forms
of the literal-parm failure in nested and optional destructuring. The
other 152 matched the control. These findings block integration.

The cached-flags build completed five alternating samples of all 49
standard benchmarks. The largest slowdown was the single-call bracket
reader, 220 to 258 µs. Five alternating samples of 150 calls with a
fresh queue per call gave 221 versus 216 µs, so the slowdown did not
repeat. These results apply to the candidate before the binding fixes.

## Dec 3 — Per-operation timing after PR 50

One provider-free PTY run on the code merged at 71276d3 emitted timing
markers before the move's existing send, invocation, await and read
operations. The driver timestamped each marker as it arrived. The
exit submission also evaluates its existing checked examples after the
move returns. These diagnostic intervals include marker overhead.

| Interval | Examine bell, ms | Leave crypt, ms |
| --- | ---: | ---: |
| Submission through start of send | 18 | 6 |
| Send message | 121 | 124 |
| Synchronous request invocation | 1,297 | 1,301 |
| Await completed outcome | 31 | 35 |
| Read outcome | 45 | 49 |
| Read reply and finish submission | 47 | 228 |

The request accounted for 83% of the bell submission and 75% of the
exit submission. Sending and reading also independently exceed the
20 ms end-to-end target. A change confined to the request handler
would therefore leave both moves above target. This supports testing
general evaluator changes across all phases.
[Raw marker arrival times](results/dungeon-moves/merged-move-markers.tsv)

## Dec 3 — Corrected pure evaluator regions on merged main

Candidate 9514fdb uses the existing VM to execute a guarded subset of
loaded public functions. The Bel lowerer checks expression structure,
parameter binding, optional defaults, and callback eligibility. The
host retains bounded compiled templates, tracks exact dependencies
and syntax mutation, and uses the actual call stack to guard dynamic
bindings. Unsupported calls run through the public evaluator.

Public apply must retain its caller's rest-list spine. The region call
boundary converts operands into a vector, so calls with a root rest
parameter stay in the evaluator. Both the entry guard and nested Bel
lowerer decline literal parameter spines. All 154 differential
parameter probes matched the control. Twelve focused Wasm tests and
the Wasm language-example and error suites passed. Of 50 additional
macro-shadowing probes, 49 returned identical results. One exceeded
two seconds in both builds, leaving its result unverified.

Five warm PTY pairs alternated 71276d3-equivalent native code and the
candidate. All 20 raw move outputs matched the main reference. Median
bell time fell from 1,621 to 1,184 ms (27.0%) and exit from 1,832 to
1,295 ms (29.3%). Both used the stock submissions and recorded zero
provider calls. An independent CPU sample of the integrated bell move
showed 102 of 782 stacks in VM dispatch at the leaf, 70 in list
decoding and 50 in symbol lookup.
[Five paired PTY runs](results/dungeon-moves/guarded-regions-paired.tsv)

Five alternating runs completed all 49 benchmarks on each build.
The largest median increase was the 256-line checked submission,
0.947 to 1.017 ms. A five-pair repeat over 150 submissions per sample
measured 0.912 to 0.911 ms.
[Guardrail samples](results/dungeon-moves/guarded-regions-guardrails.tsv)

An independent run of the unchanged checked-in reproducer used clean
checkouts of 71276d3 and 9514fdb. After one uncounted startup on each,
five alternating warm runs gave medians of 1,655 to 1,179 ms for bell
and 1,840 to 1,298 ms for exit. Startup measured 880 to 899 ms and load
6,979 to 5,895 ms. All ten runs completed with zero provider calls and
identical submissions and rendered results for the load and both moves.
The separate paired captures above also check raw terminal bytes.
[Stock reproducer samples](results/dungeon-moves/guarded-regions-official.tsv)

The integrated candidate matched main on 198 additional list, numeric
and callback probes that completed within the two-second comparison
window. A preliminary comparison of 247 probes found 49 that timed out
on both binaries, generally with invalid argument types. Their final
results were not established.

The full native suite passed all 152 tests, including the previously
failing language examples and error cases (837.85 seconds serial).
One long-running loader test also passed independently on both builds
in 88.1 and 87.6 seconds. The new candidate leaves the protected Bel
reference documents untouched.

## Dec 3 — Native compilation of three bootstrap pattern helpers

A separate trial on the 71276d3 evaluator compiled the existing
host-expand-pattern-fn, host-fresh-name and host-pattern-contains
definitions. Optional guards preserved helper rebinding and source
mutation. A constructor check preserved the already-selected callable
when an operand changed its body during evaluation. The broad native
suite passed 142 tests before this final constructor change. Three
focused tests passed with the final guard, including a callback that
mutates the constructor body and must execute exactly once.

Three alternating PTY pairs gave medians of 1,587 to 1,513 ms for bell
(4.7%) and 1,791 to 1,716 ms for exit (4.2%). All six runs matched
the raw move output with zero provider calls. The gain missed the
10% retention cutoff, so the patch remains experimental. The next
trial targets longer stretches of evaluator execution between effects.
[All six runs](results/dungeon-moves/pattern-helper-screen.tsv)

## Dec 3 — Cost of pure evaluator regions on ac08b00

A profiling build timed closure admission, compilation and execution
during each complete Enter event. Bell made 1,239 admission attempts
in 27.1 ms, including 73 cold or invalid templates in 23.1 ms.
Building dependencies took 8.7 ms. The 49 lowerer calls took 8.7 ms,
including 1.9 ms constructing host bridges. Executing 223 admitted
direct calls took 18.3 ms. Exit made 1,362 admission attempts in
26.9 ms and executed 235 direct calls in 28.6 ms. Timers overlap.
Removing the single instrumentation line from each PTY capture
reproduced all 2,424 bell bytes and all 1,306 exit bytes exactly.
[Counts and inclusive times](results/dungeon-moves/region-profile.tsv)

In a separate marker run, sending the message took 57 ms for bell and
58 ms for exit. The synchronous request took 1,008 and 1,010 ms.
Awaiting the completed outcome took 12 ms in each move, and the outcome
read took 18 and 19 ms. The next experiment should cover whole call
sequences: improving template construction alone cannot account for
the remaining move latency.

A second trace on ac08b00 recorded the reason each closure probe
returned. Bell reached an instantiated target 259 times (141 calls to
std/field, 54 to cwr/demo-state, eight to cwr/demo-find, one to
cwr/action-permitted, and 55 anonymous calls). Of the remaining probes,
530 found an unsupported body, 309 encountered a dynamic binding,
89 had unsupported parameter patterns, 28 had a rest parameter and
24 ended during dependency discovery. The dynamic check precedes the
test for an available target, so 309 is an upper bound on additional
runnable calls. Eighteen dynamic vetoes were for cwr/demo-find. Exit
reached a target 275 times and recorded 309 dynamic vetoes. Removing
the profiler lines reproduced the exact reference bytes on both moves.
[Breakdown by public function and decision](results/dungeon-moves/region-decisions.tsv)

The first staged if/let prototype completed both moves with reference
bytes in one screen (1,061 and 1,145 ms), but exposed inner lexical
bindings outside their scope. A nested let that wrote its inner value
to a cell returned (inner inner inner) where main returned
(outer inner inner). Looking up a private initializer binding through
scope also exposed it to the caller. The generated continuation captured
a reused environment variable. Distinct environment slots fixed both
checks and all 15 independent results for lexical and dynamic scope,
repeated continuations and operator rebinding. Before the fix, 366 of
403 bell segments and 434 of 481 exit segments returned a tail action.
This trial does not meet the retention gate. The follow-up stages
ordinary calls and their arguments.

The interpreter-only smoke from the previous milestone also completed.
Building without startup images and evaluating (+ 1 1) printed 2 and
exited successfully. A stack sample during the long run showed it was
formatting the result through the interpreter.

## Dungeon Crawler checkpoint on ac08b00

Five alternating pairs on the same two PTY submissions screened a staged
call evaluator against merged main. All 20 move outputs matched byte for
byte. Median bell time went from 1,114 to 1,086 ms (2.5%) and exit from
1,238 to 1,174 ms (5.2%). Some samples overlapped test builds. Both moves
missed the 10% retention cutoff. The active PG reference suite also failed
on `(cut "foobar" 2 -1)`, and a call with a literal parameter pattern
incorrectly evaluated its body. Keep this prototype out of the runtime.
[Five paired runs](results/dungeon-moves/call-stage-v2-pairs.tsv)

A separate plain-Bel list-constructor change took bell from 1,114 to
1,029 ms and exit from 1,184 to 1,135 ms across three alternating pairs.
The 13 region tests and focused list checks passed. A preliminary pair
overlapped a build and was excluded. Neither move cleared the cutoff.
[Three paired runs in seconds](results/dungeon-moves/list-region-screen.tsv)

Tracing the admission guard on each move found 112 otherwise viable plans
vetoed by a dynamic error binding, including 18 graph lookups. Removing
trace lines reproduced both reference transcripts. In a prepared graph,
lookup took 1.108 ms directly, 5.731 ms with a dynamic error handler,
and 1.123 ms with a dynamic output stream. The error binding alone took
0.169 ms. Reading a missing record delivered the expected error in 87.953 ms.
This last probe exercises error delivery separately from successful moves.
[Workload](results/dungeon-moves/graph-dynamic-cost.rbel.md) ·
[Five samples per case](results/dungeon-moves/graph-dynamic-five.tsv)

## Dungeon Crawler captured comparison functions on aeb80d0

The runtime tree matches ac08b00. A scratch trace identified closures by
the source location of their body when their public descriptor had no
name. On each move, 193 rejected admission attempts originated in the predicate in
PG's `rem`, and 91 in the comparison function in `put`. Another 45 bell
and 85 exit calls came from `compose`. Both transcripts matched the
reference bytes after removing trace lines.

All 112 viable plans rejected for a dynamic error binding per move were
the 18 calls to `cwr/demo-find` and 94 calls to its predicate. Every
dependency-value invalidation (31 bell, 33 exit) first observed a change
to `cwr/demo-sessions`. Admission counts do not measure elapsed time.
[Source-site counts](results/dungeon-moves/region-source-sites.tsv)

Five runs on the merged runtime with ten calls per sample filtered eight
rows with the same predicate and compared the output to seven expected
rows. Calling equality directly took 0.224 ms (0.216–0.234). Supplying
the same equality function as a lexical argument took 18.138 ms
(17.889–18.648). PG's `put` on these rows took 22.104 ms (21.857–22.263).
The indirect predicate offers a small reproducible workload for a general
VM change. A viable specialization must preserve operator selection order,
live captures, and fallback for effectful or rebound callbacks.
[Fixture](results/dungeon-moves/indirect-callbacks.rbel.md) ·
[Five samples](results/dungeon-moves/indirect-callbacks.tsv)

A second trace separated callable admission from execution. Each move
called `put` 11 times. Its 11 calls to `rem` supplied a comparator
capturing `=`. The 193 admission attempts at the `rem` predicate include
102 checks as a callback argument and 91 public calls. Each of those 91
calls actually invoked the `put` comparator, which selected the captured
`=`. Both move transcripts again matched. This distinguishes the two
levels of indirect call that an evaluator change can exercise.
[Actual call counts and selected operators](results/dungeon-moves/put-callback-trace.tsv)

The full native suite on the frozen staged evaluator from the previous
trial passed 151 cases and failed the active PG document examples at
`(cut "foobar" 2 -1)`. The corrected experimental evaluator returns
`"ooba"` and passes the focused resumed-error and literal-parameter checks.

## Time inside public calls on merged main

A diagnostic build started a timer when the VM received a selected
public callable and stopped it on the next visit to that call's saved
continuation stack in `mev`. Probes only observed runtime events.
Stripping the timing lines left both terminal transcripts byte-identical
to the controls.

In a trace limited to selected functions, all 11 `put` returns were
observed on each move. Together they took 254.8 ms on bell and 252.8 ms
on exit. Their 11 nested `rem` calls took 242.8 and 240.8 ms. The 26
and 28 graph lookups took 145.0 and 163.0 ms. The 141 and 149
`std/field` calls together took less than 3 ms per move.

A broader trace assigned overlapping intervals to the most recently
entered observed call with a matching return. About 250 ms on each
move fell inside `keep`, and 80 and 84 ms inside `some`. Inclusive
times include nested and recursive calls. The final column excludes
the time assigned to deeper observed calls, and still includes work in
unobserved callees. The table also records entries and matched returns
because nonlocal control paths need not revisit the original stack.
[Public call times in milliseconds](results/dungeon-moves/public-call-times.tsv)

The corrected staged evaluator independently passed all 158 native tests
in 832.91 seconds, including the PG reference document and new regression
cases. The earlier performance result remains below the retention cutoff.

## Combined region guard and list lowering screen

On `365617d`, the archived adventure regression fixtures verified with
their capture checker. They leave the provider-free workload and VM
unchanged. A candidate combined five lines of ordinary `list` lowering
in the Bel compiler with a more precise distinction between calling the
private error primitive and reading a dynamic error binding. An earlier
diagnostic skipped the private error's operand expressions. The screened
version traverses every operand, including nested calls.

Five alternating warm runs of the unchanged reproducer on clean main
and candidate `35a801a` measured bell at 1,179 → 1,036 ms (12.1%) and
exit at 1,358 → 1,138 ms (16.2%). Both builds had an uncounted priming
run. All ten runs matched the reference submissions and rendered outputs
with zero provider calls. Five separate alternating pairs matched all
20 raw move transcripts byte for byte, with medians of 1,212 → 1,047 ms
and 1,305 → 1,153 ms. Some paired samples overlapped compilation or
tests. Macro operands that can be binding patterns need an additional
guard before promotion.
[Unchanged reproducer](results/dungeon-moves/guard-list-official.tsv) ·
[Raw-output-checked screen](results/dungeon-moves/guard-list-screen.tsv)

A separate differential check found a slowdown outside these moves.
With a small successful numeric comparison, a dynamic binding named
`throw` took 19.20 s and an unrelated dynamic name took 19.08 s.
The same check under an ordinary lexical `throw` binding took 0.062 s.
Those are single wall-clock CLI samples including startup. Tracing the
actual move submissions found zero rejections for nonstandard dynamic
names in either the library or the region stack guard. Both full move
transcripts still matched, so this case is outside the current critical
path.

## Deferred evaluator experiments at the guard milestone

A speculative lexical-call dispatcher verified each selected public
callable and reused a proved private target. With a captured comparator
it reduced eight-row `put` from 18.50 to 2.21 ms in an isolated screen.
Five paired real moves measured 1,174 → 1,168 ms for bell and
1,273 → 1,276 ms for exit. All move bytes matched. Tracing the dynamic
stack explained the difference. All 91 comparator calls on each move
ran under `lock`, and 88 also ran under `err`. The prototype declined
every one of those calls because its guard rejected all standard dynamic
bindings. An experiment that checks only the selected callable's
dependencies could reach those calls. Its semantic requirements include
checking the current captured cells on every call and preserving live
handlers and callback effects. This change remains unimplemented.
[Five paired samples](results/dungeon-moves/captured-callback-screen.tsv)

The private control-flow prototype showed about 2–3% improvement in
one pair. Profiling placed about 9.7% of bell time in the staged helpers
and their attributed macro work combined. Specializing their selectors
alone had little prospect of clearing the move cutoff.

All 60 dynamic-handler, identity and control-flow differential checks
on the combined operand-scanning trial matched. Ten cases exceeded an
initial four-second observation window on both builds and returned
matching results and diagnostics with a 60-second window. A standalone
checked benchmark reproduced the unrelated dynamic-binding slowdown on
main at 1.038 ms for a lexical binding and 17.694 seconds for a dynamic
binding. These times exclude process startup.
[Reproduction fixture](results/dungeon-moves/unrelated-dynamic-binding.rbel.md)

## Confirmed guard and list milestone

Runtime `2a4b1c9` distinguishes a proved private error call from a read of
the public error binding. It inspects error operands and conservatively
scans unknown macro operands and binding patterns. The exception for the
bundled conditional requires the original descriptor and live transformer
registry entry. Ordinary list construction reuses the existing Bel
compiler helper. Both protected reference documents and the checked-in
reproducer are unchanged.

Five alternating warm runs of that reproducer on clean checkouts gave
the following wall times in milliseconds. An initial uncounted run
primed each checkout. Every run used zero provider calls and matched
all three submissions and rendered outputs. Five additional captures
matched both move transcripts byte for byte.

| Operation | Main median (range) | Final median (range) |
| --- | ---: | ---: |
| Startup | 890 (889–906) | 886 (882–889) |
| Adventure load | 5,885 (5,843–5,906) | 5,568 (5,554–5,623) |
| Examine bell | 1,180 (1,178–1,182) | 1,030 (1,022–1,032) |
| Leave crypt | 1,295 (1,284–1,296) | 1,134 (1,126–1,136) |

The moves improved 12.7% and 12.4%. The end-to-end goal remains 20 ms
per move. The prepared graph lookup under a dynamic error handler
improved from 6.175 to 1.353 ms. Direct lookup measured 1.181 and 1.183 ms.
[Stock samples](results/dungeon-moves/guard-list-final-official.tsv) ·
[Transcript hashes](results/dungeon-moves/guard-list-final-transcripts.tsv) ·
[Graph samples](results/dungeon-moves/guard-list-final-graph.tsv)

All 155 optimized native tests passed. The Wasm runtime passed all 15
region tests, the Bel language examples, and the call and syntax error
tests. Five alternating runs covered all 49 regular and slow benchmarks.
The two largest relative increases were single-call continuation cases
at 208–209 ns on main and 250 ns on the candidate. Five additional
10,000-call batches measured 98 ns on main and 93–94 ns on the candidate.
Checked REPL submission measured 0.924 and 0.925 ms in 150-call batches.
[Full benchmark medians and ranges](results/dungeon-moves/guard-list-final-guardrails.tsv) ·
[Longer batches](results/dungeon-moves/guard-list-final-repeats.tsv)

## Eight-row put and its captured comparator on main

On main `90aa446`, five serial samples on arm64 macOS measured eight-row `put` at 20.127 ms and the same update under the Dungeon benchmark’s dynamic lock and error handler at 20.749 ms. Calling `rem` on those rows with the prepared comparator took 19.557 ms under the same bindings. Replacing its captured equality call with a direct equality call brought the filter to 15.050 ms. These are separately timed workloads with overlapping work.

One prepared comparator call under those bindings took 0.895 ms for a matching row and 0.898 ms for a miss. A direct-equality comparator took 0.349 ms for a hit. Entering the bindings and returning a constant took 0.200 ms. The component benchmark includes entering the bindings once per comparison. The real update enters them around the traversal. [Profile fixtures](results/dungeon-moves/put-components.rbel.md) · [Five samples per case](results/dungeon-moves/put-components.tsv)

A separate three-second macOS stack sample during a 400-call batch of dynamic `put` collected 2,384 main-thread samples. Frequent top frames included VM stepping (307), list decoding (192), tiny allocation (160), freeing (159), symbol lookup (158), and argument evaluation (101). The next question is where the traversal pays this repeated evaluator cost when `rem` invokes its predicate. The isolated comparator already meets its nominal 1 ms target on this machine.

To reproduce, build a native binary from the named revision with `direnv exec . ./coworkers/rbel-bootstrap/build.sh /tmp/rbel-put`. Run it five times with `--benchmark projects/rbel-performance/results/dungeon-moves/put-components.rbel.md` using the fixture from this entry. The separate stack sample used the same dynamic update and expected value with `calls=400`. This pass measured warm in-memory operations.

## One rem predicate inside keep on main

On main `78996b2`, a diagnostic timed the actual public `rem` predicate from entry after argument evaluation through its existing continuation return. Five samples each observed 100 removed rows and 700 retained rows, with every return matched. Median within-sample mean duration was 0.998 ms for removed rows and 0.993 ms for retained rows. A comparator calling equality directly gave 0.435 and 0.437 ms. Instrumentation adds overhead, so these are diagnostic durations. The empty timer pair cost about 15 ns. [Raw samples and instrumentation](results/dungeon-moves/keep-predicate/RESULTS.md)

The normal five-sample 1 ms suite passed all 49 expected results. The new singleton `bel-keep-rem-predicate-dynamic` measured 3.051 ms (3.036–3.132), above its 2 ms buffered ceiling. It prepares the same lexical predicate before timing and includes one real `keep` call, its accepted row and result construction under Dungeon bindings. The captured comparator measured 0.897 ms. [Tier output](results/dungeon-moves/keep-predicate/1ms-tier.txt)

Five separate controls measured the singleton workflow around 3.03 ms, an always-true predicate workflow around 0.50 ms, and the standalone prepared `rem` predicate around 1.31 ms. These distinct call contexts require further attribution before subtracting durations as component costs. [Control fixture](results/dungeon-moves/keep-predicate/keep-controls.rbel.md) · [Control samples](results/dungeon-moves/keep-predicate/keep-controls.txt)

## Keep singleton overhead after predicate attribution

On main `8304ade`, five serial uninstrumented samples measured accepted singleton keep at 3.041 ms, rejected singleton at 2.745 ms and empty keep at 0.701 ms. Nested continuation probes in a disposable build measured about 1.011 ms for the actual predicate, 0.349 ms for the recursive empty keep, and 0.003675 ms for cons. Subtracting those nested spans within each sample leaves about 1.38 ms in keep’s surrounding evaluator work. Around 0.39 ms lies outside keep’s public invocation. The comparator interval is nested within the predicate.

The always-true control spent only 0.00645 ms inside keep’s diagnostic span, consistent with a compiled-region coverage difference. The next experiment should trace admission and fallback for keep with the real captured predicate and its recursive empty call. Guard decisions require direct confirmation before changing dispatch. [Measurements, controls and reproducible instrumentation](results/dungeon-moves/keep-overhead/RESULTS.md)

## Captured-predicate admission investigation

Status confirmed for the first captured-call milestone on December 3. Baseline main `8304ade`, with the saved keep-overhead profile on `6e1ad13`. Hypothesis: a lexical call in keep or its nested predicate prevents a compiled region, leaving repeated reference-evaluator dispatch. Trace the exact guard declines before changing code. Reuse earlier captured-call experiments and preserve live captures, handlers, callback effects and fallback behavior.

A disposable compiler trace on the unchanged singleton returned `((a . z))` and reported two local-operator declines: `(f _ x)` inside rem’s predicate, and `(f (car x) y)` inside put’s comparator. This confirms both nested captured calls reach the unsupported-local-operator guard. The earlier dispatcher’s blanket dynamic-shadow rejection must also be addressed for these calls to run inside Dungeon bindings.

The first scratch candidate extends the prior general captured-call dispatcher. It replaces the blanket dynamic-shadow rejection with per-activation canonical dependency checks and recursively proves the current captured callees under the same shadows. One screen measured the captured singleton at 3.707 → 0.451 ms and dynamic put at 21.308 → 2.187 ms. One real PTY pair measured bell at 914 → 704 ms and exit at 1,014 → 791 ms. Every phase had identical submissions and outputs, completed normally and used zero provider calls. These are single screening pairs awaiting focused regression completion, repeated measurements and full verification. [Screen artifacts](results/dungeon-moves/keep-admission/)

Confirmation passed all 164 native tests in 732.28 seconds, all 24 Wasm region tests, and the Wasm Bel language and call/syntax-error tests. Five alternating samples covered all 56 document benchmarks. Singleton keep improved 3.002 → 0.453 ms, plain put 20.101 → 1.965 ms, and dynamic put 20.401 → 2.212 ms. The only initial increase over 10% was a one-call narration formatter at 10.32%; five 1,000-call batches measured 0.076449 → 0.076930 ms (0.6%), so that regression did not repeat. [Guardrails](results/dungeon-moves/keep-admission/guardrails.tsv)

Five clean alternating real-move pairs (4–8) all matched submissions and rendered output across every phase. Earlier pairs overlapping test compilation or a diagnostic test process were excluded from confirmation. [Move medians and ranges](results/dungeon-moves/keep-admission/confirmed-moves.tsv)

No protected PG reference source changed. The new capability is generic dispatch through current captured values within proved pure regions. Templates retain reusable syntax and canonical rows; activation-specific proofs and derived callable rows stay outside the reusable cache. Dynamic shadow checks are applied to the selected canonical targets and recursively proved captures. A synthetic test that mutated the internal library registry outside its supported reattachment lifecycle was discarded as an invalid fixture; actual dynamic-read rejection and exactly-once error replay tests passed.

The singleton now meets its 1 ms target. Plain put uses the buffer, dynamic put still exceeds the 2 ms ceiling, and both real moves remain well above the 20 ms goal. Rerank remaining move costs after merging this milestone. The existing benchmarks capture these remaining misses.
 Add newly isolated repeatable costs to their expected target tier. Retain performance changes only after the protocol’s correctness and confirmation checks. The collective 12-hour ceiling includes earlier work and verification. The saved goal engine still reports paused after the user’s resume request. Available goal tools cannot set active status. Current-turn work continues under the explicit request, and the user has been notified that unattended continuation needs the Resume control. Finish each trial as soon as its evidence supports a decision.

## Captured-call milestone integrated with REPL output changes

Main advanced to `4383059` during confirmation. The candidate rebased cleanly, then passed all 171 native tests, all 24 Wasm region tests, Wasm Bel language and call/syntax-error tests, and the new multiline stream-output reload test.

Fresh five-sample document comparisons showed singleton keep at 3.058 → 0.450 ms, plain put at 20.476 → 1.971 ms and dynamic put at 20.737 → 2.191 ms. No case regressed more than 10% relative to this main. The new main has a separate checked-submission regression: 27.379 ms on main and 27.416 ms on candidate, compared with approximately 1 ms before the REPL-output changes. The existing checked-submission benchmark remains assigned to the 1 ms tier and captures this miss. Profile its output/framing path in the next reranking.

Five fresh alternating real PTY pairs, following an excluded priming pair, matched every submission and rendered output exactly with zero provider calls. Bell improved 927 → 705 ms (23.9%) and exit 1,027 → 800 ms (22.1%). Startup through the direct native driver stayed around 17–18 ms; this clock excludes the repository launcher. The goal’s end-to-end move clock still spans PTY submission through the next prompt. [Integrated verification and raw samples](results/dungeon-moves/keep-admission/rebased/)

## Post-captured-call reranking

Status running on December 3 after merging PR #60 at `e9d690c`. Both moves remain above 20 ms. Profile the merged runtime’s public call lifetimes and admission overhead, preserving the stock submissions and checking rendered output against an uninstrumented control. In parallel, inspect the existing sequential-writes benchmark for shared effectful-call limitations. Rank measured contributions before choosing the next VM change. The known checked-submission regression from upstream remains represented in the 1 ms tier.

The user resumed the saved goal engine after the first milestone, resolving the paused-status limitation.

A corrected interval-sweep profile excluded incomplete named calls and attributed each observed time interval once to the most recently entered complete call. Both real moves matched their control submissions and rendered outputs after stripping diagnostics. This observation attribution includes unobserved callees and private VM work. Bell’s leading balanced scopes were submit-result (62.8 ms), graph find (50.3), request-action (49.3), run-invocation (46.7), read (37.5), reduce (35.7), and session binding (34.6). Exit’s leading scopes included graph find (69.2), reduce (66.9), and submit-result (62.6). Guard preparation was about 22 ms per move. Keep and field access were about 2 ms each in aggregate; put was about 22 ms inclusive. [Profiler, intervals and attribution](results/dungeon-moves/post-captured/README.md)

Five clean component samples measured prepared session binding under lock/err at 1.857 ms (1.827–1.899), a two-argument loaded writer at 0.981 ms (0.964–0.996), and a two-write literal-value sequence at 3.291 ms (3.242–3.366). Direct mutation under the same bindings was 0.615 ms. Added representative session-binding, loaded-writer and two-write-sequence cases to the 1 ms tier. These separate ordinary call and sequencing costs from the existing 6.3 ms field-reading sequence. [Diagnostic fixture and samples](results/dungeon-moves/post-captured/writer-controls.rbel.md)

Lightweight admission tracing found graph find prepares a target on every observed call but still invokes the public find path. Session binding fails lowering on all observed calls. Trace execution decline results and isolate unsupported error arms before choosing a candidate.

Execution-result tracing corrected the initial graph-find inference: all 26/28 named graph-find target executions succeeded. Public find events came from other wrappers. Rem’s 11 speculative executions each declined with the existing private region-decline error. Compiler-only probes proved session binding and demo-read both fail original-body admission, while copied bodies with only error-call subforms replaced by nil are admitted, including under lock/err. The copied targets were never executed and the actual workload remained unchanged.

The exact new suite fixtures passed all expected results across five serial samples of all 52 warm cases using direnv. New medians were session binding 1.848 ms (1.839–1.873), loaded writer 0.979 ms (0.975–0.987), and two-write sequence 3.282 ms (3.260–3.305). [Full warm samples](results/dungeon-moves/post-captured/new-tier-samples.tsv)

Next trial planned: lower trusted public error calls in otherwise pure regions to the private decline mechanism, keeping ordinary public error replay and live handlers on failure. Prove operator calls separately from error-binding reads, scan operands and respect lexical/macro shadows. Any effectful operand must return to ordinary execution before effects run. This is a general compiler facility for successful functions with error arms.

For the collective 12-hour ceiling, the prior goal had used 12,855 seconds before this resumed investigation. Current-turn work began before the first recorded clock at 22:44 UTC and continued while the goal engine was paused. Use a conservative overall stop by 07:00 UTC on December 4 (02:00 Eastern), with confirmation/debrief starting by 05:00 UTC if still working. This includes the uncounted paused-engine work. Finish earlier on verified success or exhausted useful in-scope experiments.



## Pure regions with guarded error arms

Status confirmed on baseline `04164e2` (runtime-identical to `e9d690c`). Compiler-only probes isolated the canonical error call as the lowering blocker in repeated session-binding and resource-read helpers. The VM now verifies the public primitive descriptor, private Error target and registry, and supplies a private fixed-decline wrapper for this call. The wrapper evaluates normal pure operands but discards the user payload before declining, avoiding payload formatting or traversal. The original public evaluator handles the actual failure with its live handler.

Expression-aware dependency scanning distinguishes canonical error calls from dynamic value reads and structural binding patterns. It still scans operands, retains the public binding identity guard, and treats unknown macro operands conservatively. Quoted expressions stay opaque while structural patterns and captured quote cases retain their read guards. This change adds a reusable compiler capability in the VM, with no application-specific cases or protected-source edits. Rust changes are confined to the existing VM proof and bridge module because they inspect native closure identities, registry state, and dynamic-read metadata. Existing Bel lowering and interpreter replay handle execution.

All 29 focused native and Wasm region tests passed, including exactly-once operand/handler effects, cyclic and complex payloads, warm registry/global binding changes and lexical/dynamic shadow cases. Wasm language and call/syntax-error cases passed. All 176 native tests passed in 255.03 seconds.

Five alternating samples of all 59 document benchmarks showed no regressions over 10%. Session binding improved 1.851 → 0.574 ms and the field-reading sequential-write case improved 6.283 → 4.329 ms. The first real move pair improved bell 702 → 667 ms and exit 804 → 731 ms, with exact submission/rendered-output parity. This candidate advances because it crosses the isolated component’s 1 ms checkpoint and improves that primary workload by 69%, consistent with the component-first protocol. Five clean alternating real pairs after an excluded priming pair confirmed bell 709 → 631 ms (11.0%) and exit 804 → 728 ms (9.5%). All phases had identical submissions and rendered output with zero provider calls. The end-to-end 20 ms goal remains unmet. [Move samples](results/dungeon-moves/error-arms/moves.tsv) [Guardrails and focused checks](results/dungeon-moves/error-arms/)

## Call and sequencing overhead after error-arm support

Status surveying on merged `0f24e23`. Both provider-free moves remain above 20 ms at 631/728 ms. The isolated field-reading sequence is 4.329 ms and the literal two-write sequence is 3.371 ms. A single loaded writer is approximately 1 ms, compared with approximately 0.62 ms for direct mutation under the same dynamic bindings.

Review the rejected E09 binding trial and the later staged-call/control trials before prototyping. Separate installed parameter-handler work from surrounding dispatch and scheduling. Candidate approaches include a guarded single-runnable-thread flat public-environment builder preserving the original initial mev/two futures, or general native compilation of existing evaluator continuation closures. Preserve validators, helper rebindings, literal/rest/typed/optional patterns, result stacks and queued-thread interleaving. No new implementation is selected yet.

Two test-only diagnostics measured the installed handlers with prepared inputs and five serial samples. Every warm environment/alias check and writer mutation-count check passed. Two-parameter pass cost about 0.080 ms; okenv cost 0.003–0.012 ms across environment lengths 0/4/16. Perfectly eliminating either is insufficient evidence for the next broad call-overhead change, so defer flat-binding and validator-compilation prototypes.

A second matched writer diagnostic measured raw mutation at 0.000085 ms, primitive-result at 0.000188 ms, installed applyprim at 0.008958 ms, primitive applylit at 0.078434 ms, and evcall with quoted operands at 0.293779 ms. About 0.215 ms of the controlled difference precedes primitive dispatch. Direct private handler comparisons use different entry contexts from the normal loaded-writer benchmark and cannot be added as exact self times. [Inputs and all samples](results/dungeon-moves/private-handler-costs/README.md)

Next measure the operator/operand/future-frame assembly prefixes by replacing only the final transfer in cloned diagnostic evcall/evcall2 handlers, keeping the real workload and installed production handlers unchanged for acceptance. Any proposed native compiler feature must preserve the original CPS transfers, scheduling, aliases, helper rebindings and effects.


The cloned final-transfer prefix experiment measured approximately 0.013 ms for modern evcall and 0.065 ms for modern evcall2 after subtracting the diagnostic transfer. Compiling a single handler prefix cannot explain most of the 0.294 ms quoted primitive call. Defer that feature and inspect repeated expansion and operand evaluation across the evaluator instead.

## Default private macro memoization screen

Status planned on merged `0f24e23`. The private and/or/case/fu control macros are ordinary macros and reconstruct syntax repeatedly, including lookup disjunctions and future closures. Test an explicitly diagnostic cache eligibility rule using immutable fresh-bootstrap descriptor snapshots and the existing expansion-revision/callable guards. Preserve normal macro tags and direct macro application. Cached syntax must still create fresh closures when evaluated. Measure five component samples and an exact-output real-move pair before designing any production change.

The snapshot rule alone is not a sound production certificate because transformer bodies and helpers can mutate or be rebound. Treat its performance as an upper-bound screen only. If the result warrants further work, require exact source and transitive dependency certification, invalidation and freshness tests before retaining anything. No protected Bel source changes are authorized by this trial.


The diagnostic screen passed all expectations in five alternating component pairs. Literal two writes improved 3.281 → 2.780 ms (15.3%), field-reading sequence 4.191 → 3.575 ms (14.7%), and loaded writer 0.973 → 0.899 ms (7.5%). A single real pair matched every submission and rendered output, with bell 626 → 498 ms and exit 719 → 563 ms. Adventure load improved 4,385 → 3,256 ms. These are preliminary results from unsound diagnostic eligibility, not an accepted implementation or confirmed speedup.

The safety audit identified two independent obligations. Private helper rebindings can change the global dependency epoch without changing the expansion epoch, so every cache-hit path needs a certificate guard. Also, a lexical replacement for fn/if/quote can expose freshly constructed expansion scaffolding and make sharing observable. Pure transformers alone are insufficient: a pure macro can allocate a fresh quoted list whose identity must remain fresh. Proceed with per-macro ablations and consumer-guard overhead measurements before selecting a sound certificate design.


Three-sample ablation on the original baseline found no single macro supplies most of the gain. Field-sequence baseline was 4.144 ms; individual and/or/case/fu modes measured 4.078/4.248/4.110/4.072 ms. Enabling all measured 3.477 ms, and all with five preliminary consumer guards measured 3.554 ms. Literal two writes measured 3.231 ms baseline, 2.685 ms with all and 2.755 ms with the preliminary guards. The production guard set must additionally include id/car/cdr and recursively emitted and/or operators; the five-name guard is not sufficient. No diagnostic eligibility rule is accepted for production.

Main advanced to `9cc3884` with the composable-pack/runtime refactor while this screen ran. The checkout fast-forwarded before any production implementation. The VM change is confined to the unrelated Codex-turn argument API, but Dungeon documents and runtime have changed substantially. Preserve the above evidence on its original `0f24e23` workload and establish a fresh baseline on the landed main. The unchanged reproducer must still complete with its original submissions and checks. Compare candidate output against the new baseline rather than treating old workload timings as interchangeable.


## Certified private control-macro cache trial

Status planned on `9cc3884`. Implement syntax-only memoization for the audited private and/or/case/fu group without changing their descriptors or the public macros. A certificate must start only at known fresh bundled construction/restoration, require verified source assumptions and attached compiler dependencies, and protect the private dependency graph. Existing mutation and global epochs plus canonical caller-scope consumers must guard every hit. Include fn/if/quote/let/future-frame/id/car/cdr/and/or to conservatively cover generated operators. A failed certificate returns to ordinary macro execution. Generic decoding and compiler reattachment must not establish trust. Omit normal-macro cache records from startup export and reject them on decode.

Only a valid prior certificate may survive a successful audited REPL load with unchanged protected syntax and original certified identities. Other mutations keep fallback behavior even after reattachment. Verify fresh closures/future frames, custom macros allocating quoted data, lexical replacements after a warm cache, source/helper/descriptor writes and rebinding, and custom startup images. The VM must own this facility because it controls cached syntax, live lexical lookup, mutation epochs and image restoration. No application-specific paths or protected reference changes are part of the candidate.

The literal two-write sequence and field-reading sequence are primary existing 1 ms-tier fixtures; both exceed their expected budget. Require at least 10% repeatable improvement with all safety checks present, then run the full benchmarks and five matching real-move pairs on the new main. Stop the trial if guarding erases the benefit or semantics cannot be established within a small reusable change. All budgets remain ceilings.


## Checked-submission framing isolation

Five serial diagnostic samples on runtime `0f24e23` measured the existing 256-example submission at 27.129 ms and a single submission at 0.570 ms. Prepared evaluation/check and the explicit constant-result helper each took about 0.00043 ms. Silent output lifecycle took 0.0231 ms, finish 0.0367 ms and complete run-example 0.1031 ms. Output rejoining measured 0.0012 ms empty, 0.0119 ms for one output and 0.0829 ms for interruptions. All expected results passed outside timed batches.

This corrects the source-only shortcut hypothesis: although the compiler's named special case no longer reaches the new wrapper, evaluate-form's existing native constant guard already handles quoted forms cheaply. Repeated orchestration, framing and finishing dominate this workload. Multiplying the independent run-example median by 256 gives 26.39 ms, indicative of scaling but not a self-time attribution. Every isolated component is below 1 ms, so this survey adds no new miss to the 1 ms tier. Keep the existing 256-example and single-submission benchmarks at their intended targets. This path contributes a sub-millisecond single-submission floor and does not explain the hundreds of milliseconds in a Dungeon move.


The fresh unmodified `9cc3884` build completed the unchanged real reproducer with all original checks and zero providers. One initial run measured load at 26.724 s, bell at 258 ms and exit at 369 ms; startup was 137 ms. These are screening observations, not medians. The refactor changes graph setup and narration, so earlier output/timing samples are not the new baseline. [Fresh driver and transcript](results/dungeon-moves/latest-main-9cc3884/README.md)


## Fresh main move profile

A diagnostic lifetime build on `9cc3884` passed exact submission/rendered-output parity for startup, load and both moves. The balanced interval sweep measured 262.534 ms for bell and 339.742 ms for exit. Each move has five unmatched observations, excluded by name from the balanced ranking. The event clock excludes reporting overhead. Completed interval attribution still includes unobserved callees and private VM work, not exact function self-time.

Bell's leading balanced scopes were rule-response 31.175 ms, finish-response 25.468, demo-read 22.858, send-message 16.845, read-resource 15.589 and authorize 14.102. Exit included the move wrapper 53.296 ms, rule-response 32.066, reduce 30.468, demo-read 29.364 and finish-response 25.135. Guard intervals totaled about 18.4 ms per move and overlap the scope totals. [Fresh spans, sweep and parity](results/dungeon-moves/latest-main-9cc3884/profile/README.md)

The profile suggests two further component checks, without selecting a new optimization: three sequential withs bindings versus equivalent nested lets, and len on the eight-message conversation list under the actual lock/err bindings. The reference len recursively constructs a composed call, which could explain part of the observed reduce cost. Add an isolated 1 ms-tier miss only if the matched measurement establishes one.


Five baseline samples confirmed new component misses on `9cc3884`. Public len over a prepared eight-item spine took 58.402 ms directly and 59.088 ms under lock/err. Three loaded sequential withs bindings took 17.874 ms directly and 18.617 ms under lock/err; equivalent nested lets took 0.001862 and 0.344385 ms. The matched effectful two-write/read sequence took 20.537 ms with withs and 3.623 ms with nested lets. All full expected outputs passed outside timed batches. The len result uses the canonical public numeric representation because this benchmark harness reads bare numeric expectations as symbols. Two failed preflights and the corrected exact unwrapped len inputs are preserved. [Fixture, controls and five samples](results/dungeon-moves/withs-len-costs/README.md)

These isolate additional 1 ms-tier workloads rather than assigning their costs to the full move. Len inspects the spine, so the eight symbol elements serve as prepared placeholders rather than claiming to reproduce full graph refs. The actual dynamic bindings match the Dungeon path. Add the dynamic len, pure sequential withs, and effectful withs cases to the 1 ms suite while preserving the existing nested-let sequence control.

The reproduced lifetime patch also exposed a documentation defect: its new-file diff lacked explicit new-file metadata, so git apply failed. Added only `new file mode 100644` to that header and verified git apply --check against a clean e9d690c archive. Instrumentation source is unchanged. Reproduction blocks now stop on failed dependent steps. The new-main raw patch is retained exactly as applied and documents the working patch -p1 route.


The cache audit also narrowed fu eligibility to ordinary flat/rest symbol parameters. Pattern fn expansion can synthesize additional caller-visible syntax, so transformer identity plus the ordinary consumer set is not enough for arbitrary typed/destructured patterns. A proposed underargs freshness test failed on both untouched `9cc3884` and candidate: that helper's quoted error node is already shared by the reference implementation. Preserve that failed assumption as fixture evidence, not a production regression. The follow-up constructs both typed futures before invoking a lexical predicate macro that records its generated operand AST, isolating an actual freshness obligation without mutation invalidating the cache before construction.


The strict certificate variant passed all 14 focused tests, including a valid typed-FU counterexample: untouched main and the flat-gated candidate produce fresh generated predicate operands; the unsafe diagnostic shares them. Warm lexical id/car and alias consumers, descriptor/helper/global changes, custom macros, generic images and REPL refresh also passed.

Five alternating component pairs on `9cc3884` measured field/read sequence 4.209 → 3.904 ms (7.2%), literal two writes 3.335 → 3.025 ms (9.3%), and writer 0.982 → 0.965 ms (1.7%). The newly added withs control improved 20.227 → 17.792 ms (12.0%), but it was not the predefined primary. The original two primary improvements fail the 10% retention gate. Preserve this variant and its raw samples separately.

A single follow-up cleanup is planned before rejecting this cache approach: cache completion repeats all caller-scope consumer checks already proved at entry. The saved VM frame restores the same immutable Scope. With unchanged expansion revision and the original valid certificate epoch, no global binding, protected helper or consumer descriptor can have changed. Keep full checks on entry and every cache hit, but use the saved epoch on completion. Rerun the same predefined primary workloads. Reject the cache if this smaller variant still misses the gate; do not retroactively choose the new withs case as the primary.


The completion-only cleanup passed all 14 focused tests again. Five alternating pairs cleared the original primary screen: field/read 4.211083 → 3.784992 ms (10.12%) and literal two writes 3.363109 → 2.968121 ms (11.74%). The field result is borderline and needs independent confirmation. Writer improved 1.79%; secondary withs improved 12.02%. No samples were discarded. The original strict binary and patch remain separately preserved.

A new uninstrumented real screen matched every submission and rendered output: bell 254 → 222 ms, exit 335 → 279 ms, load 27.031 → 21.386 s. These are one-pair screen timings, not confirmation medians. Main was fetched again and remains `9cc3884`. Freeze production code before the audit-disabled build, full native/Wasm checks and independent five-sample document/real-workflow confirmation. Retain only after those results support it.


## Computed macro operators and captured operands

The preceding frozen cache variant passed all 190 native tests in 671.95 seconds. A subsequent concrete review counterexample nevertheless found a correctness failure, so that result does not establish acceptance of the revised source.

The VM captures an operand vector before evaluating a computed operator. If that operator rewrites the call's original operand spine and returns a canonical macro, the first invocation correctly uses the old captured vector. The cache incorrectly stamped that expansion with the later revision, allowing the next invocation to reuse the old operands. Clean main returned `(old new)` for normal and, while the candidate returned `(old old)`. A static quote variant reproduced the underlying bug on clean main as well. These are tiny behavior probes, not performance measurements.

Fix the shared operator path by carrying the operand-capture revision across computed-operator evaluation. A changed revision invokes the transformer once through the ordinary macro continuation and skips cache lookup/storage for that activation. Preserve the separate pre-transformer revision and existing static-transformer source-mutation behavior. This changes no operator/initializer evaluation order and replays no effects.

A feature-independent regression covers normal and and an explicit static transformer with `old/new/new`, checks the first activation leaves no cache, and checks a later quiet static activation can cache. It passes alongside three existing static tests, all 14 certificate tests and the existing image/source-mutation test with its original assertions unchanged. Keep this correctness fix independently identifiable if the performance cache later fails retention. Refreeze the source and restart acceptance checks after review.

The benchmark/profile PR #64 merged at `d1b9221` after explicit user approval. Automatic approval review had initially rejected that protected-main merge for missing explicit approval and review/CI confirmation; the user then approved #64 directly. Draft #65 now targets main. The pre-fix validation tree is preserved at 6d5ae5b and on archive branch codex/rbel-call-entry-survey; the rebased pre-fix PR head 09e1876 has the identical tree. The next fix changes that frozen runtime, so new validation must name the revised commit.


## Private macro cache rejected; retain the generic correctness fix

Final frozen `5797190` failed the original primary gate with five alternating samples: field/read 4.237425 → 3.839567 ms (9.389%), literal two writes 3.364770 → 3.028517 ms (9.9933%). The latter is strictly below 10%; do not round it into retention. Writer improved 3.68% and secondary withs improved 12.43%, but those do not replace the predefined primaries. All expectations and focused checks passed. Stop longer performance-cache validation, remove the cache from the production candidate and preserve the complete record. [All rejected variants, patches and raw results](results/dungeon-moves/private-macro-rejected/README.md)

Keep the operand-capture fix independently because its static variant corrects a preexisting wrong result. Prepare it against merged main `d1b9221`, with only the shared revision propagation/bypass and the feature-independent normal/static regression. The original normal AND and static QUOTE fixtures both return `(old new)` with the fixed build. Neither protected reference source changes. The cache implementation, additional source receipts and memo additions are removed from the live candidate and retained in the archive branch `codex/rbel-rejected-macro-cache` at 5797190.

The next production PR scope is this generic correctness fix and its evidence. Validate it against the original cases, core language/native/Wasm checks and benchmark guardrails. Existing len and withs misses remain unchanged on main and become the next optimization priorities after this milestone. Their independent source-replay/canonical-expansion trial preparation remains unbuilt and unmeasured.


## Standalone operand-capture fix confirmed

Production runtime differences from merged main are confined to base.rs (15 implementation additions plus the feature-independent regression). Frozen b6e65aa and artifact-only 18d5eb1 have identical runtime and benchmark source. All 177 core native tests passed in 792.84 seconds. Wasm passed 29 region tests, the generic computed-operator case, static cases, unchanged image/source-mutation regression, language examples and call/syntax errors. Both original normal AND/static QUOTE fixtures now report `(old new)`.

Five alternating full document pairs covered all 62 IDs and passed every expectation. Two tiny initial flags had overlapping ranges: dynamic abort 0.000208 → 0.000250 ms and integer sort 0.002709 → 0.003084 ms. The abort values lie on approximately 41.7 ns clock ticks. The protocol's single extra diagnostic pair retained the entire root document/setup/order and changed only batching to 100,000 abort calls and 10,000 sort calls. It measured 0.092 → 0.089 µs and 1.846 → 1.835 µs per call. Neither original flag repeated; official expressions, expectations and directives remain unchanged. Preserve both the original flags and this diagnostic rather than rewriting the original summary.

An excluded priming pair preceded five serial alternating real PTY pairs. Every submitted source and rendered output matched in every phase, all runs completed, and all had zero provider calls. Medians baseline → fix were startup 19 → 20 ms, load 26,414 → 26,403 ms, bell 256 → 254 ms and exit 333 → 333 ms. There is no repeatable regression above 10% and no speedup claim for this correctness fix. [Complete checks, paired samples and transcripts](results/dungeon-moves/operand-revision-fix/README.md)

Retain the generic correctness fix for review and merge this milestone before continuing. The rejected performance cache remains archived. The end-to-end 20 ms goal is still open; next priorities are the measured len and withs component misses.


## Original-source len replay trial

Status planned on merged `dca1e8a`. PR #65 merged after full verification, and its main tree exactly matches the verified branch. Start branch codex/rbel-len-source-replay from this milestone. The core-only binary built from 18d5eb1 is runtime-source-equivalent to the new main and can serve as the paired control.

Hypothesis: most of the 59.088 ms eight-item dynamic len case is public self-interpreter/composition overhead. Add len to the existing FUNCTIONS and SUPPORT membership lists so the already Bel-parsed original PG definition runs through the guarded private VM, using its existing compose, reduce, inc and arithmetic. This is source replay through the existing execution machinery, with no Rust length algorithm or replacement Bel body. Existing dependency, source, mutation, dynamic-stack and scheduling guards must remain intact. Two metadata changes are the first screen; reject unsupported broadening rather than add a function-specific implementation.

Primary is the unchanged official len-eight-symbols-dynamic benchmark, with a 1 ms checkpoint. Preserve its input, lock/err bindings and canonical numeric expectation. Measure five alternating baseline/candidate samples after nearest correctness checks. Include empty and longer spines, original-source/body and zero-literal identity, nonzero result freshness, improper inputs, helper redefinitions/mutations, dynamic helper shadows, aliases and scheduler restrictions. Check large/cyclic behavior without weakening the original inputs. Confirm the real exit path and all benchmark/test guardrails for any retained change.

This experiment begins after the rejected private cache and merged generic correctness fix. Their implementations are not part of the new candidate. The collective 12-hour ceiling and conservative 07:00 UTC stop remain in force, with up to two hours reserved for confirmation/debrief. Finish each stage as soon as its evidence permits.


## Len source replay clears the initial screen

The candidate changes only two membership entries in library.rs: len joins FUNCTIONS and SUPPORT. Eleven focused semantic tests pass, including exact original parameters/body with no native plan, the actual public zero literal and aliases in one evaluator, nonzero result freshness, eleven transitive helper rebindings, dynamic/lexical helper shadows, improper-input nonlocal error payloads, source mutation, queued argument mutation and cyclic-spine repair before parameter binding. A cyclic element inside a finite spine is not traversed. No protected source or Rust length algorithm changes.

The initial fixtures exposed two harness mistakes, preserved with their failed runs. A returning error handler on an improper len input resumes the failed computation and also loops in the frozen baseline; the error comparison now uses a nonlocal handler, while the primary proper-list benchmark retains its exact original returning handler. The scheduler fixture initially used private fu as a public binding; it now evaluates a runtime form with the actual public len descriptor and queued worker. Neither correction weakens the primary or requires a production workaround.

Five alternating exact official len-eight-symbols-dynamic pairs pass all expectations: baseline median 56.879150 ms, candidate 8.155933 ms, an 85.660944% reduction. The 1 ms target is still missed. Three alternating controls pass: empty 0.412295 → 0.137595 ms, 32-item plain 229.889058 → 31.882479 ms, 32-item dynamic 234.734817 → 31.966563 ms. This clears the 10% screen and warrants full validation; it does not establish end-to-end improvement or retention yet. Raw screen and controls are temporarily in /tmp/rbel-len-source-replay and will be packaged with confirmation evidence.

Freeze this candidate before full native/Wasm, all 62 document cases and five warm real workflow pairs. Do not build or time another candidate concurrently. Investigate the residual approximately linear cost only after confirmation, starting with original private inc/composition/arithmetic rather than a Rust implementation of length. Merge a verified milestone before further production work.


## Frozen len confirmation progress

Runtime a145b23 passed all 188 native tests in 769.06 seconds and all selected Wasm checks: len 11, regions 29, canonical macros 5, computed operator 1, static 2, changed-shape image 1, language 1 and errors 1. All 62 official benchmark cases passed in five alternating paired sweeps through direnv exec. The primary repeated 56.921721 → 8.121975 ms (85.73% faster), still above 1 ms. Pure withs +0.33% and effectful withs +0.88% remain effectively unchanged.

A single overlapping-range flag remains inconclusive: bel-list-traversal-8, measured with only three calls, was 4.611 → 5.903 microseconds (+28.02%). Preserve all original samples. After the uninterrupted real cohort, authorize exactly one extra full-root-document pair, changing only that case's scratch call count to 10000. Do not claim no repeatable regression until it finishes. Real priming matched exactly and the five measured pairs are running. [Confirmation evidence](results/dungeon-moves/len-source-replay/README.md)


## Len source replay retained after full confirmation

The real excluded prime plus five alternating measured pairs passed exact submissions/rendered output across every phase, completed successfully and reported zero provider calls. Independent parent audit agrees. Medians baseline → candidate: startup 22 → 22 ms, adventure load 26134 → 19209 ms (-26.50%), bell 255 → 255 ms, exit 330 → 285 ms (-13.64%). The end-to-end 20 ms goal remains unmet for both moves, and len remains above 1 ms.

The one authorized longer-batch traversal diagnostic retained the complete 52-case root document and changed only the flagged case's scratch calls from 3 to 10000. Both runs passed all expectations: 4.888 → 4.540 microseconds (-7.12%). The initial +28.02% overlapping-range flag did not repeat in that pair. Preserve all original five samples plus the extra independently. Smaller median increases include sort +9.83%, integer formatting +9.44% and tokenization +7.31%; all 62 medians/ranges are retained rather than only selected gains.

Retain the two metadata additions and eleven tests at frozen runtime a145b23. Full native/Wasm, repeated primary, all document expectations and real parity confirmation support retention; there is no repeatable regression above 10% under the prescribed protocol. No Rust length implementation or protected reference change was added. PR #66 packages the source, complete validation, raw results and fixture corrections. Merge this major milestone before further production work, then measure private inc/composition residuals without assuming a cause. [Full record](results/dungeon-moves/len-source-replay/README.md)


## Merged len milestone and residual component survey

PR #66 merged at 2b1c4f6 after the final head had no configured workflow/status checks, no pending reviews/comments, was ready and mergeable, and all local acceptance evidence was complete. Fetching main confirmed its entire tree exactly equals validated branch df67368, whose runtime remains frozen a145b23. Start codex/rbel-len-residual-survey from that main, reusing the exact validated executable without a rebuild.

Before selecting another optimization, measure prepared private inc on 0/7/31, composition construction, preconstructed composition invocation, direct versus composed len steps, and matching public inc/identity controls under standard lock/err frames. Three samples per diagnostic, through direnv exec, with expected results checked outside timing. Prepared fixtures and their generator are in /tmp/len-residual-probes. No implementation change is authorized by a static hypothesis alone. Keep failures and distinguish pure composition construction from recursive arithmetic; preserve all original workloads.

Static review narrows the hypotheses: private simplify already skips general factorization on normal positive unit-denominator counts and preserves an i1 tail through unit-quotient. Remaining inc still invokes the original +/foldr/c+/sr+/r+ pipeline, while each len step also constructs composition closures. Existing literal arithmetic lowering does not automatically support arbitrary parameter n. Generic numeric AOT reuse would need canonical required-pattern binding/attachment support rather than a function-specific Rust algorithm. These are source observations, not measured cost attribution. Add confirmed new component misses to their intended tier before choosing the next production trial.


## Increment baseline and threshold-driven continuation

The fresh Dungeon goal replaces the previous capped run and has no elapsed time limit. Both real moves still need to reach 20 ms, measured as five warm PTY medians with exact output parity and zero provider calls. The 1 ms and 20 ms tiers and their reporting buffers are unchanged.

On merged 2b1c4f6, 22 prepared increment/composition cases and 48 private arithmetic cases passed three samples each. Private increment took about 0.95–1.04 ms while composition construction took 6.4 microseconds. Private two-argument addition took about 0.95–1.05 ms. Its two right-fold steps repeatedly call complex and rational addition and generic unary multiplication. Unit quotient is comparatively small. These timings are component probes, not additive self-time.

Add two prepared public increment cases with Dungeon lock and err bindings to the 1 ms tier. Five full root runs through direnv passed all 54 expectations per run, preserving the original 52 cases. Increment seven measured 1.306057 ms (1.300420–1.328925); increment thirty-one measured 1.401746 ms (1.396945–1.420503). Both miss the target and remain inside its 1 ms buffer. [Profiles, fixtures and all samples](results/dungeon-moves/len-residual/README.md)


## Compiled append scan limit experiment

Planned on merged main 2eaf829 after PR #67. The existing generated append path copies prefixes with a bounded Bel scan and retains the final tail. It falls back after 12 scan steps. Test whether increasing this scan fuel reduces fallback on medium prefixes that occur in arithmetic and text work. Leave the argument-count ceiling at 13 to isolate the scan limit. No new host algorithm.

Prespecify prepared private append of a 31-cell prefix onto a supplied tail as the primary. Measure five alternating pairs through direnv with identical inputs and expectations. Include 12 and 13 cells around the old limit and 512 and 513 around the proposed limit, and verify tail identity, fresh prefixes, malformed input errors and bounded decline for cyclic prefixes. The increment-seven, increment-thirty-one and eight-item len cases are secondary, along with both real Dungeon moves. A primary gain must repeat and the ordinary guardrails must pass before retention. Record whether the real workflow benefits and rerank the bottlenecks accordingly.


### Append screen results

The generated Bel algorithm and 13-argument limit are unchanged. Three focused native tests passed, covering the old and new scan boundaries, copied-spine freshness, retained element and tail identity, dotted errors, cyclic prefix decline, and live rebinding. The generated scan and reversal are tail loops, and pair-spine release is iterative.

Five alternating samples through direnv passed all expectations. The prepared 31-cell primary fell from 0.078658 to 0.002313 ms (97.06%). Controls in ms: 12 cells 0.001002 → 0.001068, 13 cells 0.005129 → 0.001059, 512 cells 1.993208 → 0.041208, 513 cells 1.999556 → 0.058056. The 513-cell direct plan still declines. Its whole call can subsequently reenter the plan on a smaller prefix during the original evaluator path. Record that distinction. The 12-cell sampled ranges overlap.

Public increment seven moved 1.302430 → 1.326687 ms, increment thirty-one 1.405687 → 1.348486 ms, and eight-item len 7.970371 → 8.042733 ms. The scan increase does not resolve the arithmetic bottleneck. Add the measured 512-cell append to its intended 1 ms tier. The matched real screen preserved every submission and rendered output, with zero provider calls. Single-run medians are not inferred: observed startup 19 → 22 ms, load 19.098 → 19.326 s, bell 266 → 269 ms and exit 281 → 289 ms. Keep the 3 ms startup observation as a flag to check across the full cohort. Proceed with full confirmation for the independent append gain and rerank other causes of the Dungeon latency. [Initial evidence](results/dungeon-moves/append-scan/README.md)


### Next attribution after append validation

The initial real pair gives little reason to expect a move gain from the append limit alone. One already-measured opportunity with a direct call site in both moves is sequential macro expansion. The real text-adventuring/rule-response begins with three withs bindings, including a resource read. The earlier balanced profile on 9cc3884 attributed around 31–32 ms to this response region in both moves; the region also includes work besides expansion. The current 1 ms-tier loaded withs cases remain around 18–20 ms. Measure on refreshed main before treating either figure as a current breakdown.

The existing canonical macro expander can be tested for one-layer withs expansion through the same verified source/dependency guard and original interpreter fallback. Preserve the recursive withs call so later macro lookup occurs after earlier initializers. Do not prewalk the binding spine: only the first binding pair is inspected by the source before evaluating the initializer, and an initializer can escape even when the remaining spine is cyclic. Preserve odd singleton behavior, dotted-tail error order, shared operand subtrees and fresh generated body-spine cells. This is a prospective experiment, pending the append milestone and current attribution.


### Append candidate retained after confirmation

The frozen PR #68 candidate passed all 190 native tests and nine selected Wasm filters. Five alternating sweeps through direnv passed all 65 benchmark expectations on both binaries. The official 512-cell append fell from 1.996070 to 0.036125 ms, meeting 1 ms. No document median regressed by more than 10%.

The excluded prime and five warm measured Dungeon pairs matched all submitted source and rendered output, completed and used zero providers. Startup was 23 → 23 ms, load 19272 → 19260 ms, bell 254 → 262 ms and exit 284 → 286 ms. The earlier single-run startup flag did not repeat. Both move ranges overlap and neither move reaches 20 ms. Retain the verified append component gain. Refresh the shared move profile after this milestone, including the demonstrated withs call site and broader evaluator costs. [Full evidence](results/dungeon-moves/append-scan/README.md)
## Refreshed shared move profile after len

Merged main 2eaf829 was profiled independently while the verified append milestone awaited approval. Full phase submissions and rendered output exactly matched an uninstrumented main control after removing the profiler's four named diagnostic lines. Both runs completed without providers. Instrumented bell/exit wall observations were 268/297 ms. These single runs locate costs; use the paired confirmation for performance claims.

Balanced observed segments (bell / exit): rule-response 30.689 / 31.085 ms, finish-response 25.778 / 25.240 ms, demo-read 22.435 / 29.219 ms, read-resource 15.439 / 22.606 ms, authorize 13.967 / 17.858 ms. There were 12 / 14 demo-read calls. Comparisons using <= occupy 5.670 / 9.533 ms in the sweep. The rule-response begins with a real three-binding withs, but the named region alone does not measure expansion. Preparation guards overlap these intervals. The remaining unnamed time and the exit move wrapper cannot be compared directly because the loaded move is only named at entry on exit.

Keep the previously isolated sequential withs cases for a one-layer canonical expansion experiment after the append milestone. In parallel with the external merge wait, isolate checkpoint predicates and real prepared graph read calls through the same public lock and err bindings. Existing find benchmarks cover plain or err-only paths. Add a representative 1 ms case if the new measurements expose a distinct miss. [Raw profile and parity](results/dungeon-moves/main-2eaf829-profile/README.md)


## Checkpoint-zero graph read baseline

Five direnv samples of the unchanged 2eaf829 runtime passed all 12 prepared cases. With the Dungeon lock and err bindings, find took 1.291508 ms, read 1.333865 ms, authorized latest read 7.318413 ms and authorized exact-checkpoint read 7.318217 ms. The binary comparison took 0.912194 ms and the three-operand range check 1.209083 ms. The actual inbox/version zero fixture and full envelopes are preserved; these numbers are nested components and cannot be added as self-time.

Add locked find, read, and latest authorized read to the prepared graph 1 ms tier. Preserve the original three cases byte for byte. Follow the initial survey with an independently verified nonzero checkpoint from the prepared adventure, and separate the exact captured find predicate on matching and skipping records. [Raw zero samples](results/dungeon-moves/checkpoint-read-probes/README.md)

The standard live PTY workflow captured actual version 5, checkpoint 18 and latest 18 after the unchanged two moves; first four phases matched the uninstrumented control exactly. It completed without providers. A separate loaded document had denied the same invocation source under its load policy, and that failure is preserved. Five portable prepared-input samples measured the locked binary comparison at 1.379542 ms and the locked ternary range check at 1.923646 ms, with all expectations passing. Add these distinct misses to the root 1 ms tier. The actual-value provenance, canonical representation and latest/checkpoint identity are retained.

The timing difference does not yet identify which comparison route executes. The existing guarded library admits ordinary lock and err frames. The static two-real lowerer handles proved binary operands, while three-way and variable-driven comparisons have different eligibility. The private whole-order path also maps a structural number check over all inputs before comparing counts. Measure actual locked admission and the prepared callback before choosing between reducing entry overhead and reusing the existing compiled Bel value checks.


Five separate captured-predicate samples on the fresh graph checked both branches of the original four-field destructuring closure. With prepared capture and record, matching took 0.965889 ms and nonmatching took 0.427065 ms. The latter skips the checkpoint comparison. Both are below 1 ms; retain their raw diagnostic samples without another official case. Use the real nonzero standalone comparisons and whole-read cases to track the current misses.


### Prepared comparison route decomposition

Three separate direnv samples passed all twelve expectations on merged 2eaf829. Under identical prepared lock/err frames, direct fast-library returns a singleton result for both public comparisons, so these otherwise ordinary dynamic bindings do not force this call to fall back. Prepared public binary/ternary took 1.007251/1.513393 ms, direct bridge 0.974143/1.489675 ms, and private whole-le 0.975074/1.501353 ms. Matching public rest-identity controls were 0.276291/0.439389 ms. Compare these overlapping observations without subtracting them as self-time.

The existing private whole-count took 0.344942 ms for 5 and 0.598490 ms for 18. The already compiled Bel checked-real-part took 0.001532/0.002361 ms on the same verified values with prepared 64-step fuel and retained original field identity. The evidence points toward reuse of that validator in the existing private whole-number classifier. Before prototyping, check exact shape/identity, shared constants, live helper mutations and dependencies, and untouched fallback for unsupported values. Keep the original locked public comparator cases as future candidate inputs. [Raw route probes](results/dungeon-moves/checkpoint-read-probes/order-routes/README.md)


### GM authorization acceptance component

Three corrected public-evaluation samples on unchanged merged `2eaf829` passed all 16 diagnostic expectations. The full original GM authorization acceptance measured 2.681265 ms (2.676746–2.705854), above its new 1 ms component target. Inline/prepared some and direct predicate controls remained below 1 ms and do not establish callback-construction overhead; these inclusive observations overlap and must not be subtracted as self-times. The first private closure-mode attempt failed before timed output because `dyn` is public syntax; its original fixture and raw failure are retained alongside the header-only correction.

The official graph case runs the exact locked GM read-resource form and `(gm t)` actor and graph identity check. Its setup reuses the original first GM session and appends the operation and grant aliases. The complete seven-case PR #69 graph document passed all 35 expectations in five serial runs on the unchanged main-equivalent runtime. The GM authorization median was 2.712623 ms (2.666863–2.959062), above the 1 ms target and buffer. [Raw authorization evidence](results/dungeon-moves/authorization-acceptance/README.md)


### VM dispatch counts on both original moves

A separate count-only build of merged `2eaf829` replayed both unchanged provider-free moves. All phases matched the clean control after removing the two diagnostic lines. Bell and exit made 3.14 and 3.58 million private VM dispatches, with 313,552 and 360,307 generic closure body entries. The generic `host-expand-pattern-fn` accounted for 40,140 and 42,721 entries. The already compiled `bootstrap-expand-fn` ran 40,050 and 42,637 times. The source calls the compiled simple expander after the parameter classifier succeeds. Profile that generic wrapper and its simple-path control against identical prepared operands before choosing a compiler change.

On both moves, region dispatch built 12 canonical bridge lists and examined 924 rows. Reusable templates numbered 218 and 249, with 47 cold or invalidated entries per move. These counts locate repeated work and leave its time cost open. Direct generated calls can bypass the counted step entry. [Counts, original output parity and reproducible instrumentation](results/dungeon-moves/main-2eaf829-vm-counts/findings.md)


### Prepared private fn expansion profile

Three serial samples on merged `2eaf829` passed all 39 expectations. The direct host transformer on one symbol took 0.793 µs (0.792–0.825), versus 0.316 µs (0.314–0.320) for its compiled simple helper with the same prepared operands. Empty, two-symbol, dotted, and rest controls showed the same direction. The wrapped destructuring case measured 40.593 µs. All cases meet 1 ms per operation. The original move counts justify screening a guarded simple-arm optimization on the whole workflow alongside the prepared fixture.

The Python emitter can lower the unchanged host transformer body. The complex arm can invoke live rebound helpers with effects before constructing its result. Prepare an optional simple-arm plan and require an unchanged canonical classifier and expansion dependency proof before it runs. Keep the exact live transformer on decline and verify the behavior of identity, type checks, and errors before testing any speedup. [Cases, raw samples, and generator preflight](results/dungeon-moves/host-fn-expansion/README.md)
## One-layer canonical withs screen

Test the existing canonical macro expansion gate on merged 2eaf829 independently of the pending append milestone. The plain bootstrap expander emits one let and a recursive withs or an empty-binding do. It leaves the remaining binding object intact and copies only the generated body spine. Tested semantics include live helper changes, effect/error ordering, cyclic first-initializer escape, aliasing, and actual admission under ordinary lock and err.

The predefined effectful three-binding case passed the five-pair screen at 20.091275 → 5.227864 ms (-73.98%); the pure control was 18.282465 → 3.345958 ms (-81.70%). Writer and nested-let controls moved less than 3%. Five new focused tests and five existing canonical macro tests pass. Preserve the initial test-only compile fixes and the invalid cyclic public apply fixture, which timed out on both binaries because it supplied quoted arguments. The corrected test constructs raw cyclic forms and checks the real nonlocal escape.

One independent real pair preserved exact phase submissions/output and zero providers. Bell 254 → 246 ms, exit 281 → 272 ms, load 19.481 → 19.266 s, startup 18 → 22 ms. Full paired confirmation must assess whether the startup flag or move changes repeat. This clears the local 10% gate, neither component is below 1 ms, and neither move reaches 20 ms. [Screen record](results/dungeon-moves/withs-one-layer/README.md)


### One-layer withs confirmation

The frozen candidate passed all 193 native tests, all nine selected Wasm groups and 640 document expectations. The effectful and pure cases repeated at 20.391933 → 5.308239 ms and 18.360673 → 3.315620 ms. No document median regressed over 10%. This supports keeping the change; neither component reaches 1 ms.

An excluded prime and five alternating warm Dungeon pairs all preserved exact submissions and rendered outputs, completed, and used zero providers. Medians: startup 22 → 22 ms, load 19223 → 19187 ms, bell 254 → 241 ms, exit 280 → 271 ms. The initial startup flag did not repeat. The move ranges overlap, so record the lower medians without treating them as a clean causal speedup. Both moves still miss 20 ms. [Raw confirmation evidence](results/dungeon-moves/withs-one-layer/README.md)
## Whole-number validation breakdown and CPU sampling attempt

These diagnostics ran independently on the unchanged merged 2eaf829 runtime after the withs confirmation released the machine. Three direnv runs passed all 16 prepared expectations each. Original structural equality of the number and prepared reconstruction took 0.321903 ms for 5 and 0.565710 ms for 18. Composite whole-count was 0.341534 and 0.593957 ms. Unary extraction, finite spine, proper, callback application and reconstruction were comparatively small. Exact current equality is the measured optimization target. Keep the existing classifier and numeric representation live while investigating generic evaluation of equality. The prepared route observations overlap and are not additive self-time. [Raw numeric evidence](results/dungeon-moves/whole-count-legs/README.md)

In a separate diagnostic, standard macOS sample attempted to attach to the owned RBel PTY child before each original move. The unchanged replay completed with zero providers and exact output parity, but both sampler processes exited 255 without reports. Record no stack attribution or latency claim from this attempt. The original workload, profile preparation, and both errors are preserved. [Sampling attempt](results/dungeon-moves/cpu-sampling-attempt/run/STATUS.md)


### Planned bounded structural equality trial

Primary: the exact prepared equality check against the reconstructed 18 value in the recorded whole-count fixture, measured in five alternating pairs. Preserve its same numerator and constant sharing, expectation, and timing boundary. Secondary: the locked binary and ternary checkpoint cases, their whole-count controls, and the two unchanged real Dungeon moves. A 10% local gain and existing correctness/regression guardrails are required for retention. The current work starts from merged 2eaf829 and is independent of pending PRs.

Consider an optional compiled plan for the original private binary equals definition, using a bounded Bel walk that compares cars before cdrs and retains the original VM fallback. Pair identity alone does not prove that the reference returns on a cyclic value. Opaque private closures/primitives report pair type but lack ordinary car/cdr fields, so the new path must decline where the reference could error. Preserve ordinary atom identity, dotted shapes, oversized inputs, and nonbinary calls. Prove dependencies on default private syntax and helper definitions at entry and after reattachment; do not trust a newly attached epoch alone. If this would require a large special-case safeguard, keep the baseline and reconsider compiling the original code instead.


For the first safety screen, use a nonrenewable dependency mark from authenticated embedded library, eval, and REPL image activation. The existing attachment marks private globals and their reachable syntax, and the existing dependency tuple catches private global assignments and writes to marked cells. Generic startup-image decode/restore and subsequent reattachment must not create or renew the mark. Gate only the optional equality plan so independent plans keep their existing behavior. This deliberately declines after broader private revision changes; verify admitted comparisons and the real workload rather than assuming useful coverage. The private syntax dependency audit covers normal and/apply descriptors, static if/fn/quote registry lookups and their transformer bodies. Normal comparison reads actual input cells; it caches no results.


Initial generator review found the equality source assertion used a desugared fn for the reference bracket expression. The generator receives raw bracket tokens and silently emitted its disabled-compiler sentinel. Direct render exposed the assertion. An in-memory correction with the exact original parser tokens produced one (2,2) optional native row for = and the original source guard, with no unconditional generated callers. Check the actual revised scratch generator before compiling or timing. The historical source and exact 18-value fixture are unchanged.


### Structural equality initial screen

The generator correction now emits one guarded optional binary plan with unchanged parsed reference source and no direct compiled-call routing. Six focused native tests passed, including actual plan attachment, pair/atom and opaque fallback, car-first cycle cases, bounded fuel, rebind/restore/reattach and generic image handling, and finite nesting depths from 1 through 300. No proof was inferred from running an unbounded original cycle.

Five alternating direnv pairs used the exact predefined private equality and locked public comparison fixtures. All expectations passed. The prepared 18 comparison improved 0.559146 → 0.009392 ms, and the original whole-count on 18 improved 0.588730 → 0.036018 ms. Nonzero binary checkpoint comparison improved 1.341944 → 0.485585 ms and the ternary comparison improved 1.876665 → 0.564946 ms. Both meet their 1 ms checkpoints in this screen. The original matched Dungeon screen follows before any full-validation decision.


The one matched real equality pair completed both moves with exact submissions/output and zero providers. Single observations: startup 18 → 22 ms, load 18.771 → 17.845 s, bell 252 → 214 ms, exit 277 → 231 ms. Preserve the +4 ms startup flag. The component and real screens justify proceeding with frozen native, Wasm, official benchmarks and five real pairs, without inferring medians or completion from this trial. [Full initial screen](results/dungeon-moves/binary-equality/README.md)


### Structural equality confirmed on merged 2eaf829

Frozen runtime `85629f55` passed 194 native tests and nine selected Wasm groups. Five alternating paired sweeps passed all 640 official document expectations. The prepared graph lookup improved from 1.073 to 0.509 ms and its dynamic-error variant from 1.252 to 0.675 ms. Both meet the 1 ms target. Increment and length remain above their targets. The original catch/throw and continuation-abort flags had overlapping sub-microsecond ranges. One additional paired run of the complete root document increased only their scratch call counts to 100,000. Abort measured 0.089 µs on both builds, and catch/throw measured 0.094 → 0.089 µs. No repeatable regression above 10% or new document target miss was observed.

After an excluded warmup pair, every submission and rendered output matched across all five alternating real PTY pairs, with zero provider calls. Native startup was 21 → 21 ms, load 18,788 → 17,935 ms, bell 249 → 214 ms, and exit 276 → 229 ms. The bell and exit ranges were disjoint and both still miss 20 ms. Retain the bounded Bel equality plan for review in PR #71. The published evidence compares against unmodified merged main. Validate the integrated runtime after merges before attributing combined gains. [Confirmation, transcripts, and checks](results/dungeon-moves/binary-equality/README.md)
## Guarded simple private fn expansion screen

Start from merged `2eaf829`. The original move counters observed 40,140 and 42,721 generic private `host-expand-pattern-fn` calls and 40,050 and 42,637 calls to its compiled simple helper. The fixed one-symbol fixture measures the private call with prepared operands. [Counter profile and prepared measurements](https://github.com/getworkloop/coworker-protocol/tree/b465a5a/projects/rbel-performance/results/dungeon-moves/host-fn-expansion)

Frozen runtime `f990ddc` attaches a binary optional plan to the original private wrapper. It reuses the certified canonical `if` snapshot, exact AOT dependency guards and existing bounded fuel. The Bel helper produces a fresh three-cell expansion with shared parameter and body objects. The original transformer handles decline and all complex helpers. All six focused checks passed. Five paired component runs improved the primary median from 0.789 to 0.227 µs with every expectation passing. Two unchanged sub-microsecond controls initially flagged +11.36% and +10.62%. A single longer-batch pair measured +9.42% and +0.47% while the existing helper's generated code remained byte-identical. Preserve both observations.

The one real native PTY pair matched each exact submission and rendered output with zero provider calls. Bell was 250 → 228 ms, exit 276 → 249 ms, load 18.901 → 16.538 s and startup 18 → 24 ms. The component gain justifies full verification. Preserve the single-pair startup flag and keep these timings distinct from five-pair medians. [Source proof, screens and raw evidence](results/dungeon-moves/simple-fn-expansion/README.md)


### Guarded simple fn expansion confirmed

Frozen `f990ddc` passed all 194 native tests in 699.02 seconds and nine selected Wasm groups. All 640 expectations passed in five alternating official benchmark pairs with no new target miss. The largest document median increase was 5.53% for integer comparison, from 0.001500 to 0.001583 ms. Checked REPL submission improved 26.525 → 22.060 ms. The earlier isolated direct helper increase remains recorded with the longer-batch result.

Five warm PTY pairs after an excluded priming pair matched the original submissions and rendered outputs with zero provider calls. Startup 22 → 21 ms had overlapping ranges, and the initial startup flag did not recur. Load improved 18,807 → 16,542 ms, bell 248 → 226 ms, and exit 275 → 251 ms. The move ranges were disjoint and both moves remain above 20 ms. Retain the guarded plan for review. These figures compare against merged `2eaf829`; verify combined performance after the milestone changes land. [Independent audit and all samples](results/dungeon-moves/simple-fn-expansion/confirmation/independent-audit.json)
## Speculative compiler budget error correction

On merged `2eaf829`, the original generated lookup exceeded a ten-second watchdog with a one-cell cyclic current globe, missing key and shared 512-cell limit. A direct attempt to print the resulting budget symbol also exceeded the watchdog. Running the lookup with the existing formatting guard returned `public-plan-lookup-budget`. This identifies formatting as the stall after the bounded lookup abort. [Baseline reproduction](results/dungeon-moves/planner-budget-printer/README.md)

Frozen `695e192` emits the existing internal failure result for static budget tags in compiler-only helpers. Ordinary Bel and generated user errors retain their printer path. Four bounded focused tests passed, including the exact original normal-format cyclic lookup, nested budget outcomes and exactly-once ordinary formatting. The unchanged Dungeon replay matched source and output in all four phases and completed without providers. Preserve the raw old timeouts and candidate evidence. [Focused checks and exact replay](results/dungeon-moves/planner-budget-printer/fix/)

The frozen fix passed all 192 native tests with four correctness test threads and all nine selected Wasm groups. Five serial alternating document pairs passed all 640 expectations with no new latency target miss. The initial integer-sort flag, 2.333 → 2.583 µs, had overlapping ranges. The single longer pair retained the full 54-case root document and changed only the flagged case to 10,000 calls. Sort measured 1.868 → 1.809 µs. Preserve the original flag and the longer-batch result.

The excluded prime and five measured PTY pairs matched source and output exactly across every phase with zero provider calls. Startup was 21 → 21 ms, adventure load 18,814 → 18,741 ms, bell 249 → 248 ms and exit 275 → 275 ms, with overlapping ranges. Retain the correction for review on its separate branch. [Full verification and raw samples](results/dungeon-moves/planner-budget-printer/README.md#full-verification)
## Cold public region preparation breakdown

A separate coarse trace on merged `2eaf829` verified both original provider-free moves against the exact clean PTY reference. The validated interval sweep assigned 17.083 ms on bell and 19.487 ms on exit to region preparation. Cold dependency discovery accounted for 7.557 and 8.738 ms, and Bel lowering accounted for 8.101 and 8.849 ms. Both moves visited 47 cold templates, of which 26 declined during dependency discovery and 19 more during lowering. Canonical bridge filtering was below 0.4 ms per move. These are instrumented wall intervals rather than benchmark timings. [Interval summaries and transcript](results/dungeon-moves/cold-region-preparation/README.md)

Split the cold stages further into whole-globe binding collection, dependency traversal, bridge generation, the Bel lowerer, and factory construction. Use exact declines and component measurements to decide whether to reduce the cost of discovering a rejection or to admit a previously unsupported shape. Preserve the original workload and the first coarse trace.

The split trace passed the exact workflow and interval checks on the same baseline. Cold globe collection accounted for 2.459 and 2.477 ms. Dependency walking accounted for 5.052 and 5.072 ms, including 26 exact node-budget declines per move. The Bel lowerer accounted for 6.961 and 6.926 ms, including 19 successful `nil` declines per move and zero errors. Measure work in its bounded cell lookups before designing a reused index. [Cold-stage detail](results/dungeon-moves/cold-region-preparation/README.md#cold-stage-decomposition)

Lookups in the 21 cold Bel lowerer attempts per move were counted in another exact replay. There were 424 successful lookups of the current globe with the shared 512-cell fuel object in each move. Bell traversed 135,714 globe cells and exit traversed 136,108. The deepest hits were at positions 467 and 468. Other lists accounted for 7,982 inspected cells in each move. Test reuse of the existing VM cell index while keeping the bound, first cell identity and normal Bel walk for declined paths. [Lookup counts](results/dungeon-moves/cold-region-preparation/README.md#bounded-lookup-counts)


### Existing printer stall after a speculative lookup budget failure

The original generated lookup on merged `2eaf829` exceeded a ten-second watchdog when the live globe was replaced with one cyclic cell and the lookup used a missing key and the original 512-cell limit. A formatter-only probe exceeded the same watchdog. The same bounded lookup returned `public-plan-lookup-budget` with the existing reentrant formatting guard. Preserve the original case and treat compiler budget signaling separately from the indexed lookup performance trial. [Baseline reproduction and raw results](results/dungeon-moves/planner-budget-printer/README.md)


### Indexed bounded compiler lookup screen

Runtime `e08f43b` reuses a current public-cell index for bounded compiler lookups. It keeps the original live first cell and checks the stored position against the shared fuel limit. The original generated walk handles cold or stale indexes and other operands. Five focused checks passed, preserving invalid shapes and using a fresh valid evaluator for normal formatting of alternate malformed operands. Record the earlier fixture timeouts separately from the compiler-decline correction.

Five alternating pairs passed all 90 expectations in the identical prepared lookup fixture. A warm hit at position 450 improved from 10,408.2 to 26.7 ns. Two first-cell controls increased from 18.0 to 26.7 ns and from 17.6 to 29.0 ns. Preserve those increases. Proceed to one uninstrumented, exact-output Dungeon pair on the frozen code before deciding on full verification. [Fixture history and paired results](results/dungeon-moves/indexed-compiler-lookup/README.md)

One exact real pair completed without provider calls. Bell measured 248 → 250 ms, exit 275 → 274 ms, load 18.970 → 18.891 s and startup 22 → 189 ms. The direct lookup gain did not repeat as a detectable move gain in this screen. Leave the candidate unconfirmed while measuring current-index admission in the cold lowerer. Preserve the original one-pair startup flag for any later comparison. [Real screen](results/dungeon-moves/indexed-compiler-lookup/real-screen/)

The exact candidate admission replay found indexed hits for all 424 verified current-globe/shared-fuel calls in each move. It found no stale or cold index in the covered calls. Ordinary lookup rebuilt the index nine and ten times per move, outside the measured lowerer calls. The experiment can keep the existing cache policy. Compare identical cold-stage instrumentation across baseline and candidate to measure the local gain in context. [Admission counts and raw exact replay](results/dungeon-moves/indexed-compiler-lookup/admission/)

An exact matched diagnostic pair used identical stage instrumentation. The Bel lowering call improved 7.852 → 3.675 ms on bell and 7.168 → 3.633 ms on exit. Region preparation as a whole improved 19.597 → 13.891 ms and 17.890 → 13.805 ms. Time outside the measured region differed in both directions. The drop inside the measured stage supports full correctness and benchmark verification on the frozen candidate. Preserve the independent uninstrumented screen and its startup flag. [Matched stage evidence](results/dungeon-moves/indexed-compiler-lookup/stage-comparison/comparison.tsv)


Full verification on `e08f43b` passed 193 native tests, nine selected Wasm groups and 640 document expectations. An earlier native executable included one ignored diagnostic fixture absent from the frozen source. The rebuilt exact commit passed and the excluded run is preserved. The only document flag was integer sort at 2.291 → 2.542 µs. One full-root diagnostic with longer sort sampling measured 1.916 → 1.808 µs and passed all 108 checks. No document newly missed its tier. The two first-cell microbenchmark increases of 8.6 and 11.4 ns remain.

Across five warm, exact-output PTY pairs, startup stayed at 21 ms. Bell moved 249 → 246 ms with overlapping ranges. Exit improved 275 → 272 ms with disjoint ranges. Both still exceed 20 ms. Retain the bounded lookup change for review after its repeated component improvement and small exit gain. The next independent merged-main diagnostic samples generic closure binding and dispatch work, where both moves still take more than 300,000 generic private closure calls. [Confirmation and raw samples](results/dungeon-moves/indexed-compiler-lookup/README.md#frozen-runtime-confirmation)
## Private VM dispatch sampling

An optimized observer on merged `2eaf829` sampled one in 32 private closure admissions after the AOT check. Each exact provider-free move matched its clean PTY control. The trace saw 313,552 generic admissions on bell and 360,307 on exit. Projected gross parameter binding with local bindings was 21.28 and 24.04 ms. Next-step construction was 13.66 and 15.69 ms. The diagnostic adds clocks, recording, and terminal transfer. Reproduce the cost in a prepared component before choosing a change.

The earlier counts on the same revision show substantial generic traffic through the original private `some`, `reduce`, and `map` bodies. Capture actual callbacks and argument shapes in both moves. Time the resulting prepared wrappers with the existing call path, and compare each with the callback alone. Use the existing VM's compiled `repl-fold` continuation as the reference for resuming after an effectful call if the wrapper overhead warrants a compiler trial. The first offline analysis rejected a timestamp tie. The corrected analysis passed the original data, and both runs are preserved. [Profile and exact replay](results/dungeon-moves/private-dispatch-sample/README.md)


An independent exact replay found 29,212 and 36,175 observed private `reduce` calls with `join`, mostly one- and two-cell inputs. The original two-cell wrapper measured 0.981 µs and the three-cell wrapper 1.437 µs. The direct callback measured 0.090 µs. `some` with `no` and `map` with `car` also appeared repeatedly, and have prepared controls. Add one case each in the 1 ms tier through the existing bootstrap closure benchmark entry. Treat private dispatch and public callback admission as separate measurements.

The first bounded right-fold candidate starts from merged `2eaf829`. Use plain Bel for the reduction and keep the compiler's ordinary VM fallback, including for other callbacks, invalid spines and any scope where canonical dependencies cannot be proved. Compare three paired samples of the exact prepared two-cell case and preserve the three-cell and callback controls. If it clears the screen, test one original exact PTY pair. [Shape counts and trial design](results/dungeon-moves/private-dispatch-sample/README.md#callback-and-input-shapes)


The bounded right-fold screen passed all five focused tests and all 72 component expectations. Two-cell `reduce` with `join` moved 975 → 464 ns. Three-cell moved 1,435 → 599 ns. `map` with `car` improved 5,509 → 4,639 ns. Keep the original fixture typecheck failure and the corrected equivalent assertion. One exact warm PTY pair measured bell 250 → 248 ms, exit 277 → 268 ms and startup 18 → 23 ms. Confirm the frozen candidate with five warm pairs and both correctness backends. Run the same new 1 ms cases on both executables, and check whether the startup flag repeats. [Right-fold screen and provenance](results/dungeon-moves/bounded-reduce-join/README.md)


Full confirmation retained the bounded right fold on merged `2eaf829`. All 193 native tests, nine selected Wasm groups, and 670 benchmark expectations passed. The 1 ms two-cell fold moved 0.973 → 0.462 µs, `map` with `car` moved 5.571 → 4.612 µs, and the prepared `some` control stayed near 0.88 µs. Existing variadic `cons` moved 1.879 → 1.029 µs. No document crossed its target or regressed by more than 10%. Five exact warm PTY pairs gave bell 249 → 242 ms, exit 276 → 270 ms, and startup 21 → 21 ms. Move ranges touch at their boundaries. Both are above 20 ms. [Full validation and all samples](results/dungeon-moves/bounded-reduce-join/README.md#full-confirmation)


## Merged Dungeon milestone and remaining VM costs

PRs #68–#75 were all present on `main` at `4a4f8b3`. The combined runtime passed 34 focused native integration tests after resolving the compiler and test fixture conflicts. One excluded priming run and five measured runs of the original provider-free PTY workflow matched the exact clean input and rendered output. These runs used a prebuilt native executable under `direnv exec .`. [Runtime revision](https://github.com/getworkloop/coworker-protocol/commit/4a4f8b3ef2a671d60230793367d40a87612cca7c) · [Warm samples and executable hash](results/dungeon-moves/merged-main-4a4f8b3/warm-summary.json)

| Move | Previous `main` median | Combined `main` median (range) | Above 20 ms |
| --- | ---: | ---: | ---: |
| Examine bell | 249 ms | 176 ms (174–178) | 156 ms |
| Leave crypt | 276 ms | 190 ms (188–197) | 170 ms |

Separate public, private VM, and region-preparation diagnostic replays matched the same real PTY transcript with zero provider calls. The public trace assigned 23.5 and 32.5 ms to resource reads and authorization, 16.8 ms per move to response completion, and 26.7 ms per move to sending and rule evaluation. About 57 and 53 ms remained unassigned or attached only to the outer move. Measured terminal output and prompt view took under 0.1 ms per move. The cold-stage replay used `c7d7320`, which differed from `4a4f8b3` only in intent documents. [Public attribution](results/dungeon-moves/merged-main-4a4f8b3/public-spans/summary.json) · [Replay parity](results/dungeon-moves/merged-main-4a4f8b3/profile-parity.json)

The private VM trace counted 1.83 and 2.01 million dispatch transitions and 162,054 and 180,002 generic closure calls. Sampled binding, routing, and next-step construction project to roughly 25–28 ms per move. Fixed calls with one or two arguments and rest calls with two or three arguments accounted for about 84% of the sampled generic admissions that bound locals. Region preparation occupied 14.48 and 14.81 ms in the separate compiler-stage trace. Each move had 47 cold or invalidated preparations, including 26 dependency-budget declines. Globe collection and dependency walking together occupied roughly 8 ms per move. These observations describe overlapping views of the same workflow. [VM sample coverage](results/dungeon-moves/merged-main-4a4f8b3/vm-dispatch/summary.json) · [Compiler-stage attribution](results/dungeon-moves/merged-main-4a4f8b3/region-preparation/summary.tsv) · [Raw evidence checksums](results/dungeon-moves/merged-main-4a4f8b3/SHA256.json)

PR #78 assigned the 67 warm cases by expected work. It places 10 in `0-nano`, 52 in `0-micro`, and five in `1ms`. The first two buckets both require a median below 1 ms and report in their respective units. Startup, adventure load, and complete moves have separate targets. Larger observed misses such as the eight-item `len` stay in the intended bucket. [Merged benchmark assignments and runner](../../../rbel/benchmark.rbel.md) · [Benchmark bucket PR](https://github.com/getworkloop/coworker-protocol/pull/78)

### Next benchmark fixtures

1. Use `0-nano` for prepared private closure calls with one and two fixed arguments and two and three supplied rest arguments. Compare a captured form with a matching uncaptured control, prepare the callable and input outside the timer, and use a trivial body. Count dispatch transitions so a reusable VM improvement can demonstrate work removed across both moves.
2. Use `0-micro` for cold public region preparation. Identify an actual budget-declined shape, verify that the original evaluator handles the decline, and pair it with a matching admitted warm control. Record dependency traversal, globe collection, and both miss and reuse counts. Use a fresh template for each cold sample.
3. Use `0-micro` for the loaded four-field record destructuring used in reads and response completion. Prepare the record and keep the live `lock` and `err` around the public call. Check the returned field identities. The existing prepared graph finder and direct read measured 0.62–0.64 ms in three samples, while authorization measured 2.26 ms and the authorized read 5.06 ms. Retain those enclosing cases as guardrails. [Graph samples](results/dungeon-moves/merged-main-4a4f8b3/graph/summary.json)


## Guarded private ordinary `or` tail transfer

The corrected compiler entry verifies the authored ordinary transformer and the actual private quote descriptor, registry target, closure source, parameters, and captures. It preserves the existing thunk builder, ordinary caller continuation, and fresh expansion syntax. The first candidate failed an alternate-image quote witness, which the corrected optional attestation passes. A separate same-arity image regression confirms the direct `and` entry declines when its binding points to the compiled `or` transformer.

The clean `bdd13943` prepared primary changed from 1,485 to 865 ns. All five corrected warm pairs reproduced the exact original submissions and rendered output with zero providers. Bell medians changed from 144 to 141 ms, and exit from 157 to 154 ms. Every pair improved on each move, with median paired savings of 4 and 2 ms. Prepared adventure load improved from 12.887 to 12.452 s. The pinned earlier count-only replay identified 5,032 and 5,546 live multi-operand sites.

All 241 native tests and 14 focused Wasm tests passed. The five wider pairs passed 830 expectations and introduced no target miss. The only timing flag cleared in the original and longer repeat batches. [Exact build, replay, and guardrail evidence](results/dungeon-moves/private-or-tail-transfer/README.md)

## Direct fresh private rest lists on merged #84

The compiler now lowers an ordinary private rest constructor whose source appends its fresh arguments to nil. It verifies that the live append would take the existing compiled append body before constructing the fresh list directly. The source, capture, argument count, depth, and current runtime guards preserve fallback on changed dependencies.

For the standalone Trial K candidate `d5a5119` against clean #84 `bdd13943`, the two-argument prepared primary measured 480 → 131 ns and three arguments 581 → 165 ns. Exact five-pair warm REPL medians changed from 153 to 149 ms for bell and 169 to 161 ms for exit, with exact source and output and zero providers. All five pairs improved on both moves. Median paired savings were 4 and 6 ms. Separate observer replays recorded 103,656 and 109,205 fewer pairs and 37,644 and 39,694 fewer VM transitions.

All 238 native tests and four focused Wasm tests passed, with the focused Wasm tests also passing AOT disabled. The five wider pairs passed 830 expectations and added no target miss. The three overlapping timing flags cleared in a longer-batch paired repeat. [Complete evidence](results/dungeon-moves/private-fresh-rest-list/README.md)


## Corrected private fresh rest lists

On the runtime merged in #87 (`318d38b`), the protected private rest constructor reduced the two-argument prepared median from 493 to 134 ns and the three-argument median from 605 to 170 ns. Five alternating Dungeon pairs saved a median 2 ms on bell (146 → 143 ms) and 5 ms on exit (161 → 156 ms). All 12 runs, including the prime pair, exactly reproduced the archived submissions and rendered output. The full native suite passed all 248 tests. Each native and WASI AOT mode passed all 21 focused tests. The wider sweep passed 830 expectations with no new target miss. Its sole flag, literal destructuring, measured −0.8% at 10 calls and +1.0% at 20,000 calls across five further alternating pairs. Checked submission was slower in all five pairs, with a 5.5% median increase. [Corrected measurements](results/dungeon-moves/private-fresh-rest-list-corrected/README.md) · [Earlier standalone #84 trial](results/dungeon-moves/private-fresh-rest-list/README.md)


## Shared fixed primitive result symbols

The private VM shares immutable symbol-name storage for successful identity and the four labels returned by the type primitive. The ordinary classify-and-compare behavior and named rebinding semantics are preserved. The original protected Bel documents are unchanged.

On merged `d694d9f`, the prepared pair-classification primary measured 87 → 64 ns. The separate live incidence and per-case weighted projection measured approximately 4.48/4.79 ms of opportunity. The clean exact five-pair provider-free comparison measured bell at 145 → 137 ms and exit at 155 → 149 ms. The median paired savings were 10 and 5 ms. The checked 256-example submission control measured 24.139 → 24.219 ms.

All 249 native and 22 focused WASI tests passed, including the focused WASI tests with AOT disabled. The wider five pairs passed 830 expectations and introduced no new target miss. The prepared Bel reader was the sole initial timing flag (+14.2%). Its five-pair recheck measured −7.5% with the original ten-call batch and −2.5% over 1,000 calls. [Full fixed-symbol evidence](results/dungeon-moves/fixed-primitive-symbols/README.md)

## Trial M. Guarded two-cell private quasiquote

Start from merged `e7ebbe5`. Optimize a private quasiquote containing one literal symbol and one lexical substitution, with fresh output cells on each invocation. Certify the live descriptor and helpers, preserve rebinding and mutation, and leave the original transformer in charge of all declined calls. The stock prepared predicate is the primary and the original source and transcripts are required on both moves.

The prepared predicate improved from 11.407 to 3.672 µs for a matching descriptor and from 10.379 to 2.687 µs for a second-field mismatch. A separate observer confirmed 1,492 and 1,602 native lowerings on the two moves, plus 142,340 during adventure load.

The excluded prime and five warm alternating pairs matched the archived provider-free fixture exactly. Bell improved 137 → 126 ms, with 11 ms median paired savings. Exit improved 150 → 136 ms, with 12 ms median paired savings. Adventure load fell 11.715 → 10.534 s. The direct-binary initial prompt remained 19 ms. The true cached launcher measured 0.889 → 0.892 s.

**Retained for review.** All 252 native tests and 24 focused WASI tests in each AOT mode passed. The wider five pairs passed 830 expectations and introduced no target misses. The checked-reader, first association-list hit, catch/throw and bracket shorthand flags cleared in matched repeats. The initial 10,000-call apply-or check showed +11.8%, and the final matched repeat showed +1.1% at 10,000 calls and −1.0% over 100,000. Both Dungeon moves remain above 20 ms. [Paired samples, guardrails, and observer](results/dungeon-moves/fixed-private-quasiquote/README.md)

## Trial N. Compile a bounded private symbol membership scan

Start from merged #90 at `3234b19`. Clocked #89 root scans attributed 8.50 and 7.87 ms to disjoint pattern scans. The #90 observer matched the original phases and identified one repeated 211-value miss in 59 bell and 54 exit roots. Compile the authored car-before-cdr identity loop with a protected optional plan, retaining the reference for unsupported shapes, bounds and live rebinding. Build the observed tree before timing.

Five prepared pairs took the observed miss from 137.753 to 1.371 µs. A separate candidate replay admitted all 1,395 load, 63 bell and 57 exit roots and preserved exact source and rendered output. It avoided 261,464, 12,502 and 11,424 recursive generic calls compared with the baseline observation.

**Retained for review.** All 12 real replay transcripts matched. Across the five warm pairs, bell went 124 → 113 ms and exit 135 → 126 ms. Median paired savings were 11 and 10 ms. Adventure load went 10.430 → 10.231 s. The true cached launcher stayed within its 1 s target at 0.920 → 0.933 s.

All 255 native tests and 27 focused WASI tests in each AOT mode passed. The wider sweep passed 830 expectations with zero new misses. The three small costs carried over from #90 were retested. A one-shot map flag cleared in the full-document repeat and the long map and rest batches stayed within 1%. The final emitter rejects duplicate and shadowing parameter names and leaves the timed generated Rust byte-identical. [Trial N evidence](results/dungeon-moves/compiled-symbol-tree-scan/README.md)

## Trial O. Compile private REPL field bindings with a lexical initializer

The #90 observer showed that the standard checked submission runs two- and three-field binds under current protected compiler dependencies after loading the REPL. Those sites are fresh, so a restored-only rule would miss them. The protected compiler entry binds the same fields in order and retains the authored hidden input binding. The actual operator, template builder, bootstrap helpers and local environment must all pass before entering. All declined calls keep the original evaluator.

Five prepared pairs took the checked-example runner from 87.831 to 46.852 µs. The official checked batch moved 24.685 → 13.005 ms, with a median paired saving of 11.798 ms. The single checked submission moved 0.581 → 0.330 ms. The separate observer recorded 776 compiled field bindings in the checked batch and 148 bell and 119 exit bindings with exact terminal parity.

**Retained for review.** On #90 all 12 uninstrumented Dungeon transcripts matched. Warm bell went 126 → 123 ms and exit 137 → 135 ms. Median paired savings were 3 ms each. Both moves remain above 20 ms and the checked batch still exceeds 1 ms.

All 255 native tests and 27 focused WASI tests in each AOT mode passed. The wider comparison passed 830 expectations with no new target misses. Repeated rejoin, append and fraction-add timings cleared the 10% guard. The final original and long append batches were at most 5.7% slower. The cached launcher met 1 s in both arms, with a median of 0.906 → 0.913 s. [Prepared and real samples, counts and guardrails](results/dungeon-moves/compiled-repl-field-bindings/README.md)

**Corrected comparison on merged #91.** The body-marking fix preserved all 776 checked-batch admissions and all 148 bell and 119 exit admissions. Across five alternating pairs the checked batch fell from 24.158 to 13.295 ms, bell from 122 to 117 ms and exit from 134 to 130 ms. All 260 native tests, 32 focused Wasm tests per compiler mode and 830 workload expectations passed. [Corrected evidence and slower controls](results/dungeon-moves/compiled-repl-field-bindings/corrected-on-91/report.md)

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

## December 4. Audited ordinary macro expansion

**Retained for review.** Attach the existing ahead-of-time compiler to an audited closed transformer selected from an ordinary bootstrap macro descriptor. The compiled `and` transformer creates a fresh expansion for each invocation and returns through the ordinary macro continuation. Focused tests cover caller scope, source and computed operator mutation, fresh pairs, operand identity, exactly-once effects, and larger calls that use fallback.

The prepared two-operand median improved from 1.324 to 0.250 µs in the three-pair screen. The live observer matched all 9,001 bell and 9,669 exit admissions to the compiled transformer. On merged `1619841`, five exact provider-free REPL pairs measured bell at 191 → 175 ms and exit at 209 → 186 ms. The median within-pair savings were 10 and 19 ms. Exit included one 266 ms candidate sample. A separate comparison with the same compiler-walk change on both sides measured 186 → 168 ms and 205 → 182 ms, with median paired savings of 8 and 23 ms.

The standalone and combined workload sweeps passed all 750 and 870 expectations, respectively, and neither had a new target miss. The longer private and public append rechecks cleared the initial flags. All 223 optimized native tests and both focused standalone Wasm tests passed. [Reproduction, build identities, and raw results](results/dungeon-moves/ordinary-macro-and/)

## December 4. Reuse symbol observations within a dependency walk

**Retained for stage performance.** Record the first bound or unbound observation of each symbol in the bounded dependency walk. Keep the node budget, live identities and canonical private error guard. On the named cold request decline the dependency-walk median improved from 193.375 to 165.625 µs. With the isolated timer the stage improved from 193.958 to 161.917 µs (16.5%). Each observed sample kept the same named budget decline and warm reuse route.

The isolated full cold call measured 1.484 → 1.507 ms. Exact provider-free bell and exit medians were 179 → 180 and 195 → 196 ms, with overlapping ranges. The native, focused Wasm and document checks passed. [Fixtures, reproduction and validation](results/dungeon-moves/dependency-symbol-reuse/)

## December 4. Enter restored private let bodies directly

A certified single-symbol private `let` evaluates its initializer in the caller and enters the original body with a fresh lexical binding. Four focused cases cover capture, mutation, shadowing, depth and fallback. The prepared binding-marker comparison improved by 41.3% across three alternating pairs on the PR #80 runtime.

Against merged main `3fe8e0a`, five warm Dungeon pairs improved every bell and exit move. Bell changed from 182 to 150 ms and exit from 194 to 164 ms, with median paired savings of 29 and 26 ms. The full candidate native suite passed all 227 tests, and the focused Wasm tests passed with AOT enabled and disabled. [Reproduction and full-move evidence](results/dungeon-moves/direct-image-let/)

All 750 wider workload expectations passed. No new target miss or median regression above 10% appeared. The checked example paste slowed from 663 to 701 µs in all five pairs and stayed under 1 ms. The warmed launcher-to-prompt medians were 0.918 and 0.920 s, both within the 1 s target. [Wider workload comparison](results/dungeon-moves/direct-image-let/workload-analysis.json)

## December 4. Reuse uniquely owned scope storage

**Retained for component review.** Reuse the private VM's existing scope allocation when it is uniquely owned and the next generic closure call has prepared bindings. The captured one-argument median improved 120 → 103 ns on the paired stack, 115 → 99 ns on merged #81, and 121 → 106 ns on merged #82. The measured work reduction was allocation reuse. The scope path kept the same generic admissions and VM transitions in the separate exact observer.

On #82, scope reuse removed 40,944 and 44,712 generic-call scope allocations. The excluded prime and five pairs matched exact provider-free REPL source and output. Bell measured 149 → 150 ms, with paired savings `0, −2, −3, −1, +2 ms`. Exit measured 164 → 164 ms, with paired savings `+1, +8, −1, −2, +5 ms`. This composition did not demonstrate an incremental move speedup.

All 227 native tests, eight focused Wasm checks, and 830 composed workload expectations passed. The first parallel test builds shared an intermediate basename. The successful native and Wasm test builds used distinct output names. [Prepared measurements, exact pairs, allocation counts, and validation](results/dungeon-moves/private-scope-reuse/)

## December 4. Evaluate a certified private conjunction directly

The private `and` macro generates a fresh `if` that the VM immediately expands again. A pointer-tagged replay on `6294e3a` identified 6,779 such stages on bell and 7,257 on exit. On `286f256`, the trial resolves both live macros and uses the existing VM branch to evaluate the first operand. It keeps a fresh suffix with the original operand values for the truthy case. Mutating a later expression or rebinding `and` during the predicate takes effect when the suffix runs. Direct calls to the transformer keep returning fresh Bel syntax.

Review found that an alternate startup image could give the conjunction descriptor an unrelated native transformer with the same arity. The corrected candidate checks actual source and captures at certification. All five uninstrumented move pairs on this version improved. Bell measured **149 → 144 ms** and exit **161 → 157 ms**, with median paired savings of **6 ms on each**. The excluded prime and ten measured runs matched the frozen input and output with zero providers. [Timings, behavior and reproduction](results/dungeon-moves/direct-and/)

The corrected prepared primary measured 1,134 → 469 ns. A separate replay counted 6,779 and 7,257 admitted stages on the two moves. All 234 native tests, seven focused WASI tests in each AOT mode and 830 workload expectations passed. No measured workload acquired a new target miss or a median regression above 10%. The matched launcher medians were 0.900 and 0.904 s, within the one-second target.

## December 4. Compile bounded private identity prefix comparisons

Trial P matched the authored private prefix body and compiled calls with the explicit identity primitive under the certified startup dependencies. On merged `f9595a7`, the prepared second-cell mismatch improved from 2,421 to 85 ns (96.5%). A separate observer counted 1,551 and 1,627 admissions in the original moves. Five warm paired REPL replays matched the frozen source and rendering. Bell fell from **119 to 114 ms**, with a 7 ms median paired saving. Exit fell from **135 to 124 ms**, with an 8 ms median paired saving. Both improved in every pair and remain above 20 ms.

All 257 native tests, 29 focused Wasm tests in each mode, and 830 wider expectations passed. No new target misses appeared. The multiline narration timing flag cleared at both recheck lengths. The cached launcher reached the prompt in 0.907 s. The saved compiler rule is ready for isolated review. [Prepared results, transcripts and guardrails](results/dungeon-moves/private-identity-prefix/)

**Validated on merged #92.** The prepared second-cell mismatch fell from 2,477 to 85 ns. The two independent five-pair move cohorts saved 1 and 4 ms on bell and 2 and 8 ms on exit. Across all ten pairs the median savings were 3.5 and 4.5 ms, with both moves faster eight times. All 24 terminal transcripts matched. All 262 native tests, 34 focused Wasm tests in both modes and 830 wider expectations passed. [Paired evidence and smaller costs](results/dungeon-moves/private-identity-prefix/on-92/README.md)

## Lexical overflow lookup on merged #93

A 64-bit mask records the byte lengths of names in each lexical overflow table, modulo 64. It ruled out 289,778 bell and 319,198 exit lookups. A prepared miss fell from 71 to 63 ns. Across two opposite-order release cohorts, the two Dungeon moves saved a median of 2 and 2.5 ms within pairs, and adventure load saved 393 ms. All 24 terminal transcripts matched. The 512-element append microbenchmark slowed 15.34% at its original three-call count and 4.53% over 512 calls on recheck. Both remain below 1 ms. Native and Wasm checks passed, all 830 wider expectations passed, and the candidate introduced zero new target misses. [Release evidence, controls and rechecks](results/dungeon-moves/lexical-overflow-name-lengths/report.md)

## Fixed three-operand branch on merged #94

The VM reads a well-formed `rbel-branch` directly into its branch controller, capturing all three live operands before the predicate runs. This avoided 71,393 and 85,890 operand vectors during the original moves. Across ten paired Dungeon releases bell saved a median 6.5 ms, exit 7 ms, and load 486 ms. The prepared truthy and nil branches fell from 284 to 264 ns and 281 to 254 ns. All 24 replay transcripts matched, all 264 native and six focused Wasm tests per mode passed, and the wider suite introduced zero new target misses. Eight-item append slowed 5.9% and 8.9% in its original and extended rechecks. [Release measurements and controls](results/dungeon-moves/fixed-branch-operands/report.md)

## December 5. Verify an optional profile-guided native release on Dungeon

Two frozen training documents, each run three times on an instrumented #95 executable, produced a profile for a fresh native release. The training set excluded the Dungeon replay, the official 256-example batch and the primary nested-arguments benchmark. The latter two took 10.917 ms and 86.118 µs, down from 12.764 ms and 110.849 µs. Training and extra compilation added 28.33 seconds to a clean build on Apple Silicon.

Across ten paired replays using the executable from the new build command, **bell fell from 106.5 to 86.5 ms, exit from 119 to 96 ms and load from 9.5545 to 7.996 s**. Every pair improved and all 24 transcripts matched. The native test harness passed 264 tests. All 850 wider expectations passed and no previously met target was missed. The normal launcher remains on the stock recipe. The optional native recipe trains for the local compiler host. [Build command](../../../../coworkers/rbel-bootstrap/README.md#build-a-profile-guided-native-executable) · [Inputs, paired results, controls and validation limits](results/dungeon-moves/native-profile-guided/report.md)

## December 8. Profile text-file reads and general evaluator costs

On PR #115 with checked ASCII fixtures, single warm reads measured 42.132 s for 616 bytes and 89.808 s for 2 KiB, missing the 1 ms and 10 ms targets. Queue controls showed substantial cost without file input. A continuation-based diagnostic attributed roughly 80% of an eight-item accumulation evaluation and 74% of a 16-byte file-read evaluation to overlapping public macro-transformer work after exclusive nested accounting; observer limitations and controls are documented with the raw data.

No runtime candidate was retained. Borrowed short operands, compiling interpreter dispatchers or canonical expansion helpers, and four inline scope slots all missed their predeclared component screens. The actual expensive transformer closures do not currently lower through the general public-region compiler; three also have rest parameters whose original argument spine must retain identity. Preserve live bindings, effects, syntax identity, errors and continuations in any future general compilation strategy. [Benchmarks, rejected patches and profiling evidence](results/read-text-2026-12-08/README.md)

## December 8. Text-read experiment outcome index

The text-read investigation's failed and diagnostic experiments are indexed in its [results record](results/read-text-2026-12-08/README.md#experiment-outcome-index), with candidate patches, raw samples, tests, and observer limitations where available. The final generic rest-binding handoff was entered in a diagnostic run and passed focused native checks, but missed its predeclared screen (230.578 → 229.949 ms, three of five pairs faster) and was shelved. The disposable backquote-staging images showed headroom but changed observable behavior and are not a retained optimization. Neither the 1 ms small-file nor 10 ms larger-file target was met.

## December 8. Text reads after the embedding merge

On the benchmark branch merged with `main` at `dbe36a0`, after repairing the embedded-printer source certificate, one checked warm sample measured 50.199 s for 616 bytes and 101.662 s for 2 KiB. These are not paired comparisons or five-sample medians; both still miss their respective targets. [Baseline, build identity and focused checks](results/read-text-2026-12-08/README.md#recheck-after-the-embedding-merge)

## December 8. Run the original source matcher through the VM

Keep the PR #124 Bel definitions verbatim. The native late hit took about
5 seconds on `765780a`. A scratch probe that reused the same offset on each
step took 0.94 seconds, indicating substantial costs in both canonical unary
arithmetic and public evaluator dispatch. A native CPU sample showed pair
operations, allocation and release, the append fast path, and bootstrap VM
dispatch. Test general tail-recursion lowering first and keep the original
call and exact results as the acceptance case.

The VM now lowers guarded fixed-arity self tail calls in pure public regions.
The image-certified binary addition path counts nonnegative whole operands
and builds the same fresh unary result with its shared unit tail.

Five alternating baseline and VM pairs used the same checked inputs on
Apple Silicon, Rust 1.100.0 with optimization, and Python with Wasmtime 51.0.0.
Native times cover only the prepared public evaluation. Python/Wasm times
include UTF-8 delivery and result conversion in an initialized, reused evaluator.

| Runtime | Match | Baseline median (range), ms | Candidate median (range), ms |
| --- | --- | ---: | ---: |
| Native | early | 5.119 (4.969–5.541) | 0.121 (0.116–0.163) |
| Native | late | 5302.472 (5117.944–5449.386) | 24.785 (23.579–26.007) |
| Python/Wasm | early | 8.756 (8.194–9.017) | 1.369 (1.228–1.522) |
| Python/Wasm | late | 6604.570 (6578.878–6961.763) | 25.614 (25.444–25.719) |

Samples in run order, milliseconds per match.

| Runtime | Match | Baseline | Candidate |
| --- | --- | --- | --- |
| Native | early | 5.541 / 5.119 / 5.107 / 5.327 / 4.969 | 0.121 / 0.121 / 0.116 / 0.119 / 0.163 |
| Native | late | 5302.472 / 5117.944 / 5449.386 / 5142.401 / 5388.559 | 26.007 / 24.148 / 23.579 / 25.102 / 24.785 |
| Python/Wasm | early | 8.194 / 8.505 / 8.756 / 9.017 / 8.761 | 1.461 / 1.522 / 1.228 / 1.369 / 1.268 |
| Python/Wasm | late | 6594.668 / 6961.763 / 6794.585 / 6604.570 / 6578.878 | 25.575 / 25.444 / 25.614 / 25.672 / 25.719 |

The regular `1ms` suite reported 0.125 ms for the early hit and 23.084 ms
for the late hit. The late hit remains above its 1 ms target. It still
materializes a unary integer on every increment.

All 300 native tests passed. The AOT emitter tests, Python embedding checks,
and simulated reviewer integration passed. Baseline and candidate Python/Wasm
runs agreed on Unicode character offsets, first-hit behavior, the empty
needle, and the missing-clause error.

Run `direnv exec . ./coworkers/rbel-bootstrap/bench.sh 1ms` for the regular tier.
For a focused comparison, pass the same `areas/rbel/benchmark-source-match.rbel.md`
to each native binary with `--benchmark`. Run
`python projects/writing-graders/benchmark_source_match.py PATH_TO_BRIDGE_WASM`
for a warm bridge sample. Build the bridge with
`areas/rbel/python-integration/build-wasm.sh`.

## December 8. Keep local loop counters unboxed

On `cdd98f9`, the traversal-only probe for the unchanged source matcher
takes about 2.93 ms at a 1,000-character gap when the offset is held constant.
Test whether a compiled pure region can keep a nonnegative whole accumulator
in a VM-local machine word until it escapes. The proof must exclude observable
intermediate pair identities and retain the original input object when the
loop performs no updates. Re-run the original #124 matcher on native and
Python/Wasm at gaps of 100, 1,000, and 8,000 characters.

The compiled region now retains one provably local nonnegative whole
counter in a machine word, including when the loop is inlined inside a
receiver. The VM materializes the reference integer shape on return
after an update, and preserves the original pair on a zero-step return.
Unsupported uses and inputs retain the boxed region or reference evaluator.

Five alternating comparisons used optimized native binaries and locally
built Wasm bridges from `cdd98f9` and this change. Python uses a warm
evaluator and direct UTF-8 input. Native timing starts after input
preparation and expectation checking. Every completed run checked its
exact numeric result. Each 8,000-character baseline was stopped after
110 seconds of elapsed wall time without a result. The old binary
addition fast path begins falling back when the sum exceeds 4,096.

| Runtime | Gap | Baseline median (range), ms | Candidate median (range), ms |
| --- | ---: | ---: | ---: |
| Native | 100 | 0.706 (0.642–0.749) | 0.404 (0.383–0.443) |
| Native | 1,000 | 23.369 (21.315–24.541) | 3.292 (3.137–3.351) |
| Native | 8,000 | Timed out | 24.355 (23.785–27.051) |
| Python/Wasm | 100 | 1.953 (1.857–6.518) | 1.705 (1.582–1.791) |
| Python/Wasm | 1,000 | 24.062 (22.956–48.433) | 5.039 (4.849–5.286) |
| Python/Wasm | 8,000 | Timed out | 32.032 (31.717–32.655) |

Raw samples in execution order, in milliseconds.

| Runtime | Gap | Baseline | Candidate |
| --- | ---: | --- | --- |
| Native | 100 | 0.749 / 0.675 / 0.642 / 0.706 / 0.741 | 0.443 / 0.404 / 0.383 / 0.422 / 0.383 |
| Native | 1,000 | 21.798 / 24.428 / 24.541 / 23.369 / 21.315 | 3.328 / 3.137 / 3.270 / 3.351 / 3.292 |
| Native | 8,000 | Timed out | 27.051 / 24.232 / 25.634 / 23.785 / 24.355 |
| Python/Wasm | 100 | 6.518 / 2.106 / 1.857 / 1.894 / 1.953 | 1.791 / 1.617 / 1.705 / 1.582 / 1.768 |
| Python/Wasm | 1,000 | 48.433 / 24.062 / 24.055 / 24.159 / 22.956 | 4.996 / 5.039 / 5.286 / 5.132 / 4.849 |
| Python/Wasm | 8,000 | Timed out | 32.655 / 31.717 / 32.067 / 32.032 / 31.770 |

The original native benchmark document still returned both expected results.
Its early and late cases measured 0.122 ms and 3.302 ms on a focused run.
The 1,000-character late match remains above the regular 1 ms target.

For native scaling, use the code block from
`areas/rbel/benchmark-source-match.rbel.md`, substitute the desired number
of filler characters before `target`, and check the corresponding unary
offset with `rbel --benchmark`. For Python/Wasm, use
`python projects/writing-graders/benchmark_source_match.py PATH_TO_WASM --gaps 100 1000 8000`.

## December 8. Reduce dispatch inside scalar accumulator loops

Use the merged accumulator patch at `f2459f4` as the baseline. Five
optimized native samples placed the unchanged 1,000-character late match
at about 3.24 ms. A CPU sample at the same input size showed repeated
bootstrap evaluator dispatch, lexical lookup, and scope allocation.
Test direct parameter slots and known pure operations inside the compiled
region. Keep the public matcher and benchmark timing boundary unchanged.

The accumulator VM now evaluates supported branch tests and next arguments
from fixed parameter slots, including statically resolved nested tail calls.
Unsupported expressions retain the scalar loop evaluator. Runtime pair
shape failures replay through the existing guarded path.

Five alternating comparisons used the same optimized build settings and
checked the original #124 offsets. Python/Wasm samples include direct UTF-8
delivery and result conversion in a reused evaluator.

| Case | Baseline median (range), ms | Candidate median (range), ms |
| --- | ---: | ---: |
| Native early | 0.125 (0.122–0.138) | 0.106 (0.106–0.158) |
| Native late | 3.313 (3.245–3.352) | 0.326 (0.279–0.353) |
| Python/Wasm late | 5.259 (5.089–5.455) | 1.496 (1.402–1.610) |

Raw timings in execution order, in milliseconds.

| Case | Baseline | Candidate |
| --- | --- | --- |
| Native early | 0.135 / 0.122 / 0.125 / 0.123 / 0.138 | 0.158 / 0.106 / 0.106 / 0.120 / 0.106 |
| Native late | 3.352 / 3.313 / 3.264 / 3.347 / 3.245 | 0.326 / 0.353 / 0.279 / 0.321 / 0.330 |
| Python/Wasm late | 5.455 / 5.298 / 5.089 / 5.242 / 5.259 | 1.402 / 1.610 / 1.496 / 1.577 / 1.456 |

The regular `bench.sh 1ms` run reported 0.115 ms for early and 0.349 ms
for late. Both met the 1 ms target. The full native suite passed all
306 tests. AOT emitter, Python embedding, and simulated reviewer checks
passed as well. The focused dispatch regression checks parallel argument
updates, nested calls, and the public error handler after a decline.

## December 8. Split the warm Python/Wasm text call

Baseline `9d1ce7b` runs the original #124 1,000-character late match
in about 1.4–1.5 ms. A 25-call Python phase sample of the optimized bridge
measured 38 µs to allocate, 5 µs to write, 1,236 µs in the Wasm export,
and 47 µs for output read, JSON decode, and free. A separate timed Wasm
build measured medians of 490 µs for receiver parsing, 12 µs for input
construction, 649 µs for evaluation, and 31 µs for result serialization.
These are independent medians. The instrumented export includes an
additional diagnostics write outside those four phases.

Test compiling more of the existing reader phases using the guarded
source compiler. Keep receiver source and input data behavior intact.

The first compiler trial could not lower the higher-order string iterator
and all list-closing helpers through the current source subset. Test a
guarded complete-form reader using the existing bootstrap cursor instead.
Keep fresh pairs and delegate numeric and other expanded words to the
Bel reader. The reference reader still handles richer syntax and errors.

The fast path reads complete parenthesized forms and strings with the
existing bootstrap cursor under the bundled-reader and binding guards.
It preserves source markers, resolves expanded words through the Bel
reader, and uses the same Bel constructor for plain whole-number
spellings. Computed operators enter the ordinary evaluator directly
when the top-level planner cannot lower them. The Python bridge uses
one per-call scratch allocation for the disjoint request and response.

| Instrumented Wasm phase | Baseline median, µs | Optimized median, µs |
| --- | ---: | ---: |
| Receiver parse | 490 | 60 |
| Input construction | 12 | 14 |
| Bel evaluation | 649 | 646 |
| Result serialization | 31 | 38 |

The Python-side allocation and free medians fell from 38 and 43 µs to
26 and 25 µs in the corresponding instrumented runs. The two profile
builds added timestamps and a diagnostics write outside the measured
Wasm phases. Treat the phase medians as attribution rather than a sum.

Uninstrumented samples used ten alternating pairs of reusable sessions
through each build's own Python host. Each session loaded the same
benchmark document, primed with a no-op receiver, and timed the next
eleven calls with the original matcher and exact offset check. Setup
is outside the timing. The ten first calls and 100 later calls are
reported separately.

| Group | Baseline median (range), ms | Candidate median (range), ms | Candidate under 1 ms |
| --- | ---: | ---: | ---: |
| First match after load | 1.520 (1.360–1.801) | 0.909 (0.837–1.029) | 9/10 |
| Subsequent matches | 1.389 (1.200–10.754) | 0.793 (0.709–1.041) | 98/100 |

All first-call samples in order, in milliseconds.

- Baseline 1.801 / 1.402 / 1.480 / 1.412 / 1.577 / 1.600 / 1.450 / 1.741 / 1.560 / 1.360
- Candidate 0.949 / 0.864 / 0.899 / 0.919 / 0.930 / 1.029 / 0.837 / 0.852 / 0.950 / 0.871

The full native suite passed all 307 tests. Python embedding passed
against both bridge generations, the simulated reviewer passed, and
the focused reader regression checked syntax, source markers, fresh
pairs, errors, and public parser rebinding.
The optimized native matcher retained its target at 0.326 ms median.

## Decimal comparison after #175

On merged main `fd471457`, the public decimal comparison diagnostic took
2.761 ms median and `bin<` took 2.415 ms. A sampled profile showed evaluator
and compact-candidate scan work. Two general visited-set experiments failed
paired screening and were discarded; no runtime change was retained. See the
[profile, methods, and raw measurements](results/decimal-scan-2026-12-10/README.md).

## December 10. Bound JSON string control checks

The synthetic notification benchmark spent most of its time in string parsing.
The original control check searched the character table for every character;
only its first 32 entries can be controls. Prepare that prefix once per string,
while falling back to ordinary calls if either character reader is rebound.
The trial record includes the profile, initial candidates, paired samples,
correctness checks, and confirmation status. [Results](results/json-decode-2026-12-10/README.md)

The subsequent guarded default-registry experiment reduced compact decimal
comparison from 1.600 ms to 12.35 µs median on the updated bootstrap. The
implementation, mutation and profiler guards, source-digest refresh, and
paired measurements are in the same [experiment record](results/decimal-scan-2026-12-10/README.md).

## December 11. Non-tail self recursion in pure regions

Baseline 5dfda0f, Studio PGO. JSON string control-list preparation uses a non-tail recursive function, which general region admission currently declines. Test allowing checked self calls in non-tail positions of an otherwise admitted, effect-free public region. The initial workload is checked eight-element list copying; expect at least 2% or measured A/A noise, with four of five alternating paired wins. This is an enabling general evaluator experiment, not a claim that typed first is optimized. Preserve live rebinding, mutation, continuations, argument and error order, depth limits, identity and native/Wasm behavior. Require focused semantics tests and the full applicable guardrails.

On the Studio (M2 Max), five serial alternating screen pairs and ten fresh confirmation pairs all favored the candidate; the median confirmation improvement on checked eight-item copying was 86.85%. The predeclared threshold was 5.24%, from baseline A/A variation. This is an enabling evaluator improvement; the typed `first` used by JSON remains outside the admitted region. Two full native suites passed 459 tests each, with focused recursion and rebinding checks. Five paired comparisons covered 126 benchmark cases with no median slowdown above 10% and no newly missed micro target. See [samples and verification](results/nontail-recursion-2026-12-11/README.md).
## December 11. Text read after PR #193

Rebuild merged main and profile the one-byte public text read before choosing the next experiment. The [trial record](results/text-read-2026-12-11/README.md) will retain the baseline and results.

## December 11. Character guard binding validation

On main `1f558da`, cache successful character-guard binding validation until a watched binding structure, key, relevant value, or guarded dependency changes. Ten fresh alternating pairs of the unchanged 616-byte read all improved, with a 5.81% median paired gain. The full benchmark suites, native tests and paired guardrails are recorded with the [measurements and validation](results/relevant-binding-2026-12-11/README.md).

## December 11. Text reads after PR #198

Rebuild merged main and remeasure before retesting public binding lookup alongside the character-guard improvement. The [trial record](results/text-read-after-198/README.md) pins the baseline and screening rules.

## December 11. Post-#202 text-read baseline

Rebuilt merged main `00bfd4d`. Concurrent multi-core tests and compiler work made the 616-byte read unstable; a baseline-against-baseline retry still had paired differences up to 22.33%. No runtime candidate was tested. [Measurements and contention evidence](results/text-read-after-202/README.md).

## December 11. JSON decoding with a checked leading argument

Pin `9e40623` on Apple arm64 with Rust 1.100.0 and the default PGO launcher.
The [full response](benchmarks/thread-start.rbel.md) took 3.641 s with the
schema and 3.604 s without it over five checked samples. A
[string probe](benchmarks/string-costs.rbel.md) spent 12.87 ms preparing and
checking the control prefix against 16.50 ms for a one-character decode.
Try compiling closed fixed-arity recursive functions with a leading numeric
type predicate. The hypothesis is that avoiding re-entry to the public
evaluator at every recursion will reduce `json-decode-string-1` by at least
10% and also reduce the full response time. Five baseline pairs varied by
3.27% in absolute median and at most 4.29%. Require 10% median paired gain,
4/5 screen and 8/10 fresh confirmation wins on the original string case.
Preserve the type check at every call, live predicates, argument order,
error behavior and element identity. Verify all applicable project guardrails
before retention. [Baseline samples](results/json-regions/response-baseline.txt)
and [noise pairs](results/json-regions/noise.jsonl).

**Rejected.** The compiler tests and a focused native test passed, but only
one of the [five pairs](results/json-regions/typed-screen.jsonl) improved.
The median paired change was a 1.49% slowdown. The compiler could prepare
the checked function, but the separate character-table and compact-value
guards still exclude this large input from ordinary region execution.
Keep those guards and discard the patch.

## December 11. Bounded JSON control table traversal

On the same baseline, compare building the control prefix by traversing
two lists in parallel with decrementing an integer 32 times. Keep the
live character table, the same 32 entries, the original escaped character
path and custom reader fallback. Test fresh spines and table rebinding.
Use the same checked one-character decode and 10% threshold with 4/5
screen and 8/10 confirmation wins. Recheck the full response, JSON errors,
native and Wasm behavior, and the full suite before accepting any gain.

The [five screening pairs](results/json-regions/control-screen.jsonl)
and [ten fresh confirmation pairs](results/json-regions/control-confirm.jsonl)
all improved on the one-character decode. Median paired improvements were
79.25% and 78.38%. The [response](results/json-regions/response-pairs.jsonl)
improved in all five pairs (33.24% median gain).
Among the [44 additional probes](results/json-regions/scaling-pairs.jsonl),
the one-call empty array showed a 19.36% slowdown. Before deciding,
repeat it using 20 checked single invocations per process, grouped by
median. Run five baseline pairs to measure noise, then ten fresh alternating
pairs. Investigate if the median paired slowdown still exceeds 10%.

The [empty-array repeat](results/json-regions/array-check.jsonl) showed a
2.64% median paired slowdown with 2.19% median absolute baseline variation.
All five optimized correctness runs passed. The original 130 cases had
no new misses. Only the one-byte read appeared more than 10% slower
(12.36%) in the separate suite runs. Check ten fresh alternating pairs
of its original document for a repeatable slowdown above 10%.

The [ten fresh pairs](results/json-regions/read-check.jsonl) showed a 3.53%
median paired slowdown on the one-byte read. The apparent slowdown above
10% did not repeat. Retain the Bel control traversal for review. See the
[complete results and validation](results/json-regions/README.md).

## December 11. Recheck the live numeric bindings in the JSON reader

**Hold 975af2f.** An extended differential check after the original local
verification exposed two changes in behavior. Replacing `whole` with an
always-false predicate or replacing `snap` with a function that returns a
fabricated tail causes the reference `first` to fail. The traversal skipped
that computation and decoded the string. No PR was published.

Compare against 9e40623 again. Test guarding the dependencies of the
typed counter and subtraction before choosing the map traversal.
Keep the original first expression when those bindings change. Require
identical observable results and errors on the new cases as well as
the existing checks. The primary metric remains json-decode-string-1.
Retain the original 10% minimum paired gain or raise it if a fresh noise
check requires it. Require 4/5 and 8/10 wins and the full guardrails.

The revised source restored the snap and whole cases. All five screen
and ten fresh confirmation pairs improved on the string case. But
json-decode-true slowed down by 11.32% in the ten pairs, and by 15.28%
in the five schema-free scaling probe pairs. Hold this version. Before
choosing a different fix, cross the two binaries and source trees.
Use the same original small JSON document and measure the median
paired effect on true in five pairs per comparison. These diagnostic
comparisons cannot replace separately built acceptance runs.

The source change alone slowed true by 8.00% on the old binary and 8.68%
on the new binary, in each case with all five slower. Changing binaries
with identical original source cost 2.64% median. Reject the first
guarded version. A control-free input never calls the new prefix reader.
Test capturing the binding snapshot lexically to remove five globals
that affect unrelated lookups. Use the same 9e40623 baseline and original
10% paired threshold on the one-character decode. Repeat both true probes
and all guardrails on separate builds if the source screen succeeds.

**Rejected after mutation testing.** Capturing the bindings locally
brought the paired slowdown on true down to 0.91%. The one-character
decode improved by 76.34% in five screening pairs and 76.27% in ten fresh
pairs, with every pair improving. The schema-checked response improved by
32.20% in five pairs. The [local results](results/json-regions/local-bindings/README.md)
include 30 matching native and Wasm checks. An additional in-place edit
preserved the identity of the function but changed its behavior.
[Reproducer and outputs](results/json-regions/local-bindings/mutation.jsonl)

```lisp
(let slot (cddr (cddr first))
  (xar slot '(list (list \a)))
  (onerr 'caught (std/json/decode "\"a\"")))
```

The baseline returns `caught` and the candidate returns `"a"`. Discard
the traversal and its binding checks. Keep the original Bel definitions.
Use a fresh evaluator for this test because it changes a shared definition.

## December 11. Reduce the cost of VM argument scans

Main is still 9e40623. The public call path checks for compact numbers
before it tries to compile a closure. An ineligible typed function can
trigger a fresh hash table and up to 513 ordinary pair visits on every
recursive call. In particular the string reader calls `first` with a
large table. Test replacing the per-scan visited set with temporary
marks on the same pairs. Preserve traversal order, identity, budgets,
early exits and cycle handling. This scan runs synchronously without
calling user code. Check that marks clear on every return, across shared
subgraphs and after mutations. Leave all language definitions intact.

Primary metric is the existing `json-decode-string-1` on separately
built default PGO binaries. Expect at least 4% gain. Before screening,
use five fresh alternating A/A pairs and raise the 4% threshold above
twice the median absolute paired difference if needed. Require 4/5
and 8/10 wins, repeat the mutation reproducer, and check other JSON cases,
the full response, native and Wasm behavior and the full suite for
a surviving trial.

The [five A/A pairs](results/json-scans/noise.jsonl) had 0.98% median
absolute variation, with a maximum of 3.93%. Keep the 4% paired threshold.
The 39 numeric tests, 18 JSON checks, 44 scaling probes and in-place
mutation reproducer passed on the revised native evaluator.

**Rejected.** The [screen](results/json-scans/screen.jsonl) improved
four of five pairs but its 1.63% median gain missed the 4% threshold.
Drop the scan marks. Separate the arithmetic, type check, comparison
and recursion in the original reference case before the next trial.

## December 11. Single-operand whole addition inside subtraction

The original [counter probes](results/json-scans/counter.rbel.md) at
9e40623 took [249 µs](results/json-scans/counter.txt) for subtraction
with a checked result compared with 17.6 µs for addition of negative
one. The type check took 27.9 µs and the comparison 3.46 µs. The Bel
definition of binary subtraction computes `(+ y)` before inversion
and the final addition. The existing compiled addition accepts two
arguments. The same right fold on one argument is addition to zero.

Extend the arity of that existing whole-add plan to handle this case
with its existing certification, magnitude limit, representation check
and result construction. Leave `-`, the evaluator's routing policy and
the JSON implementation untouched. Check the fresh result and its
shared unit cell against reference execution. Reject negative, malformed
or oversized inputs through the ordinary fallback. Test mutation,
rebinding, fractions and other arities. Compare default PGO builds on
the same arm64 machine. Require a 6% median gain on the original
`json-decode-string-1` or twice fresh A/A median absolute variation,
whichever is larger. Require 4/5 screening and 8/10 fresh wins.
Recheck the counter probes, progressive and complete JSON workloads,
the full suite and native/Wasm behavior for a surviving trial.

The plan test checked the reference result, aliases, fresh cells, shared
unit cell and declines. The 18 JSON checks, 44 scaling checks and edit to
`first` passed. [A/A](results/json-unary/noise.jsonl) median absolute
variation was 1.37%, so retain 6%. An extra in-place edit of the public
`+` body did not finish within 60 s on 9e40623. Investigate separately.

A reused script pointed at the previous scan binary for [five extra
pairs](results/json-scans/extra-screen.jsonl). Its 2.81% median gain
still missed that trial's 4% threshold. The A/A command used the correct
baseline twice. Correct the candidate path and run the original five
screening pairs on the unary build with the unchanged 6% threshold.

The [corrected screen](results/json-unary/screen.jsonl) improved by
42.97% with five wins. [Fresh confirmation](results/json-unary/confirm.jsonl)
improved by 43.08% with ten wins. In five additional pairs the
[notification](results/json-unary/notification.jsonl) improved by 26.15%,
the [schema-checked response](results/json-unary/response.jsonl) by 18.41%
and [the plain response](results/json-unary/plain.jsonl) by 18.36%.
The [counter](results/json-unary/counter.jsonl) now takes 45.5 µs for
checked subtraction. All 44 [scaling probes](results/json-unary/scaling.jsonl)
passed. None slowed by more than 10% in paired median time.

The [CLI mutation probe](results/json-unary/mutation.jsonl) timed out in
60 s across all three builds and in 420 s on the baseline. The [checked
benchmark](results/json-unary/mutate.rbel.md) with the same edit and
a prepared argument returned the expected symbol on all three builds.
Keep the CLI delay open. [Validation details](results/json-unary/README.md#validation)
include 29 other matched native and Wasm outputs.

Five correctness runs passed. All 130 workloads retained their target
status. The largest slowdown was 9.59% on the compact decimal predicate,
close to the limit. Repeat the original nano document in ten fresh
alternating pairs to check the decimal and integer predicates against
the 10% regression limit.

[Ten paired repeats](results/json-unary/nano-repeat.jsonl) showed a 0.26%
slowdown for decimals and a 1.40% gain for integers. Retain single-operand
addition for review. [Full suite and results](results/json-unary/README.md)
show five passing correctness runs, no newly missed targets and no
regression over 10%. Remote checks and verification on merged main
remain outstanding. The next profile should measure the remaining
prefix cost alongside control membership for longer strings.

The [follow-up traces](results/json-unary/README.md#validation) show
that the in-place edit completed successfully on both native evaluators.
The CLI stalled after evaluation, while printing the bare symbol. Returning
its name with `nom` produced `"replaced"` on all three builds. The
replay now covers 30 matching outputs. The bare symbol delay predates
the addition change and remains unresolved.

## December 12. Rebuild merged main after PR #205

Merge 1 of 5 before independent review. [PR #205](https://github.com/getworkloop/coworker-protocol/pull/205)
passed all three checks and merged as de809ae01fecfd79bb4f6ca255536b45cc21fb18.
The merged tree matched e6b3ef1 exactly. The initial harness used a long
custom temporary directory and a background shell job. The observer socket
and subprocess interrupt tests failed. Both passed when launched directly.
Discard that run. The foreground runner with the default environment passed
five times. The [suite](results/json-callbacks/main/suite.txt) retained all
107 passing targets. The [schema-checked response](results/json-callbacks/main/thread-start.txt)
measured 2,925.816 ms and [plain decoding](results/json-callbacks/main/thread-start-plain.txt)
measured 2,917.190 ms. Use the rebuilt native PGO executable on Apple
arm64, Rust 1.100.0, SHA-256
`bd971162a37c6a7313797adc53d0edcf7e5c6c79548c6084e7133da4329e4ee8`.

Eight-item append increased from 1.25 to 1.50 µs in the separate suite
runs. Check for a repeatable slowdown above 10% with ten alternating
pairs of the original microsecond document against 9e40623.

[Ten individual pairs](results/json-callbacks/main/append-repeat.jsonl)
had a median slowdown of 10.36% and absolute median change of 13.19%.
Two pairs tied. For a less noisy decision, group ten serial alternating
process pairs at a time. Each process runs the unchanged entire original
microsecond document. Take the median paired change within each group.
Measure five A/A groups then ten new A/B groups. A median slowdown above
10% in the latter with at least eight slower groups and A/A variation
below 10% warrants an immediate regression investigation. Treat a noisy
or mixed result as inconclusive.

The [grouped run](results/json-callbacks/main/append-groups.jsonl) had
3.44% median absolute A/A variation. Five of the ten fresh groups were
slower and five were faster. The median time fell 0.08%. The apparent
append regression did not repeat across 100 pairs.

## December 12. Lookup order for captured callbacks

At de809ae the [prefix](results/json-callbacks/main/string-costs.txt)
cost 5.95 ms per string and a missed control check cost 0.54 ms per
character. The [same control rows](results/json-callbacks/callbacks.rbel.md)
took [0.404 ms](results/json-callbacks/main/callbacks.txt) through a
captured function and 0.176 ms through its global name. The compiled
dispatcher looks up the captured callable by identity on every row.
Test moving already admitted captured callees to the front of the
private dispatch list. Preserve order among rows with the same
identity, local closure precedence, dynamic shadows, optional callback
rejection and public data identity. Keep all other bridges available
for calls where a parameter shadows the capture. No reader changes.

The primary metric is the original eight-character decode. Expect
at least 4% gain or twice median absolute A/A variation, whichever
is higher. Use the same default PGO toolchain. Require 4/5 screening
and 8/10 fresh confirmation wins, then the original full response,
scaling, behavior and suite checks. Use the callback probes only
for diagnosis.

[Five baseline pairs](results/json-callbacks/front/noise.jsonl) had
4.035% median absolute variation. Require 8.07% median paired gain.

**Rejected.** All 42 focused tests and 18 JSON checks passed. The
[screen](results/json-callbacks/front/screen.jsonl) won three of five
pairs with 3.34% median gain, below the declared 8.07%. The captured
callback [probe](results/json-callbacks/front/callbacks.jsonl) gained
only 0.63%. Drop the lookup-order change.

## December 12. Decline guarded parameter patterns before scanning arguments

Start again from de809ae. On the one-character decode the leading
32-row prefix alone takes 5.95 ms. Its recursive calls take a typed
argument and a long table. Schema helpers and character readers have
optional parameters. With the character guard installed, the public
region check already rejects both patterns, even for supplied defaults.
Test an early bounded check of the live formal parameters before
scanning actuals or preparing the region. Keep library targets and
callback conversion unchanged. Verify ordinary and mutated formals,
cycles, omitted and supplied defaults, and the unguarded path.

Expect 5–10% lower time for the original one-character decode.
Require at least 2% median paired improvement or twice the median
absolute variation in five A/A pairs, whichever is higher. Use 4/5
screen wins and 8/10 fresh confirmation wins with the same threshold
and default native PGO. Retain the other micro cases, control probes,
full response, scaling, parity and suite checks.

[Single-process A/A samples](results/json-callbacks/patterns/noise.jsonl)
showed 5.36% median absolute variation, comparable to the expected
effect. Before editing or timing the candidate, switch to groups
of three fresh alternating process pairs. Use each group's median
paired change. Calibrate with five new A/A groups. Require the greater
of 2% and twice the grouped median absolute variation, with at least
four of five screen groups and eight of ten fresh confirmation groups
improving. Preserve the original document in every process.

[Grouped A/A](results/json-callbacks/patterns/grouped-noise.jsonl)
gave 1.642% absolute median variation. Require 3.29% for both stages.

75 focused tests, 18 decode and binding examples and the five
callback probes passed. The [screen](results/json-callbacks/patterns/screen.jsonl)
improved in four of five groups with 8.18% median gain. Run 30 fresh
pairs in groups of three for confirmation. Recheck any suite slowdown
over 10% or new miss with ten fresh pairs of the unchanged document.
Use grouped A/A and grouped repeats if single timings are noisy.

[Ten fresh groups](results/json-callbacks/patterns/confirm.jsonl)
all improved. The grouped gain was 7.65% with medians of 9.490 and
8.771 ms. [The full response](results/json-callbacks/patterns/response.jsonl)
improved 7.64% across five pairs, down to 2,725.651 ms with schema.
All 38 CLI comparisons matched across baseline native, trial native
and trial Wasm, and four native PTY comparisons matched. The reference
checks passed. [Details and reproduction](results/json-callbacks/README.md).

The [full suite](results/json-callbacks/patterns/suite.txt) passed
five times and retained all 130 classifications. Seven cases slowed
by over 10% across suites. In fresh [nano](results/json-callbacks/patterns/nano-repeat.jsonl)
and [printer](results/json-callbacks/patterns/text-repeat.jsonl)
pairs, none of those seven slowed by more than 2.94%. Two cases
had absolute paired variation above 8%, public-get-first-id and
prs-nested-string-64. Recheck both original documents in groups
of five alternating pairs. Use five A/A groups and ten fresh A/B
groups. Treat a median slowdown above 10% with eight slower groups
and A/A noise below 10% as repeatable. Also compare the 1 ms REPL
document for ten fresh pairs, since checked submission and paste
slowed by 8.50% and 5.72% in the suite.

**Confirmed.** Grouped A/A variation was 5.93% on lookup and 0.72%
on the nested printer. In ten fresh groups the slowdowns were 3.04%
and 0.64% respectively. Neither was slower in more than six groups.
The reader paste slowed 3.86% in ten REPL pairs. Checked submission
improved 0.27%. Correctness took 85.82 s against 84.14 s on main.
No repeatable regression above 10% or new miss. Keep the early
parameter check. The [record](results/json-callbacks/README.md)
includes all rechecks and smaller slowdowns.

## December 12. Rebuild merged main after PR #206

Merge 2 of 5 before independent review. [PR #206](https://github.com/getworkloop/coworker-protocol/pull/206)
passed all three GitHub checks. The GitHub-verified squash commit
a0d10cf84b9fb5b2f31f3b0648e443bac03f9478 matched the tested tree
bcbeaead exactly. A clean default [suite](results/json-counts/main/suite.txt)
on Apple arm64 with Rust 1.100.0 passed five times with median 85.93 s.
All 130 classifications held, including 107 within target. No slowdown
above 10%. Reader paste measured 0.420 ms and bootstrap closure 148 ns.
The rebuilt native PGO binary has SHA-256
`2dae9d33622b8edd55eb067f8299896bef9aec86d637dbe85f2aa0a588343230`.

The full response measured [2,707.552 ms with the schema](results/json-counts/main/thread-start.txt)
and [2,692.052 ms without it](results/json-counts/main/thread-start-plain.txt).
The [scaling probes](results/json-counts/main/decode-scaling.txt) still
show about 11 ms per additional Boolean field. The [prefix](results/json-counts/main/string-costs.txt)
cost 5.49 ms per string, and the [counter probes](results/json-counts/main/counters.txt)
showed a type check of 28.99 µs at 32. Checking the same prefix over
a short list took 5.62 ms, close to the full table at 5.55 ms.

## December 12. Check unary integer cells with the existing Bel traversal

On a0d10cf8 the recursive prefix calls whole on each counter value.
After ruling out cycles, the private numeric validator checks a
proper spine, then invokes a predicate on each cell. The existing
Bel printable-count helper checks both properties in one traversal.
Pass the same finite spine as the fuel. Keep cycle detection, the
live unit and imaginary tests, original cells and public fallback.
Test malformed cells, dotted tails, cycles, zero, negative and
fractional inputs, mutation, and indexing identity.

Expect a 3–6% gain on the original one-character JSON decode.
Use the same grouped comparison as PR #206, in groups of three
fresh alternating process pairs on the unchanged micro document.
Require 2% or twice median absolute variation in five fresh A/A
groups, whichever is higher. Require 4/5 screen and 8/10 fresh
confirmation groups, then full response, scaling, parity, suite and
regression checks. Compare the counter separately for diagnosis.

The five [grouped A/A samples](results/json-counts/unary/grouped-noise.jsonl)
varied by 0.78% in absolute median. Use 2% as the threshold for both stages.

The numeric and library filter passed 55 tests, the printer filter
passed 14, and the new identity, mutation and cycle test passed again
with compilation disabled. Checked the printer semantics with the
updated source digest, all six fingerprint tests, 18 decoder cases
and ten native comparisons including rendering and indexing. The
[screen](results/json-counts/unary/screen.jsonl) improved 4.09%
in five of five groups. The [counter check](results/json-counts/unary/counter.jsonl)
fell from 28.4 to 14.2 µs. Confirm with 30 fresh pairs in ten
groups. Recheck every suite slowdown over 10% and any new miss
with ten fresh alternating pairs of the original document.

[Confirmation](results/json-counts/unary/confirm.jsonl) improved
4.02%, from 8.713 to 8.349 ms. Eight of the ten groups improved.
The [schema-checked response](results/json-counts/unary/response.jsonl)
gained 0.65%, below the threshold for a separate claim. All 40
three-way CLI comparisons and ten native PTY comparisons matched.
The [trial record](results/json-counts/README.md) includes the smaller
scaling regressions and input-specific results.

All five correctness runs passed. There were no new misses. Recheck
integer comparison, character deduplication and word tokenization with
the full original microsecond document. Recheck the 3.47% slowdown
on a list of objects with ten fresh pairs of the scaling document.

[Ten micro pairs](results/json-counts/unary/micro-repeat.jsonl)
put integer comparison 2.88% faster. Tokenization slowed 8.35%.
Deduplication slowed 18.24% with six slower pairs, and decimal
reading slowed 10.24% with nine slower pairs. Their median absolute
changes were 18.24% and 11.72%. Use the [protocol](experiment-protocol.md)
for noisy samples. Group ten fresh alternating pairs at a time, with
five A/A groups then ten A/B groups for the entire same document.
A repeatable slowdown above 10% with at least eight slower groups and
A/A variation below 10% rejects the candidate. Investigate ambiguous
outcomes before merging. [The list of objects](results/json-counts/unary/scaling-repeat.jsonl)
gained 1.88% across ten fresh pairs.

**Confirmed.** Over ten [fresh groups](results/json-counts/unary/micro-grouped-repeat.jsonl),
deduplication improved 0.60% and decimal reading slowed 1.88%.
[Baseline variation](results/json-counts/unary/micro-grouped-noise.jsonl)
was 1.70% and 0.49% respectively. The largest grouped slowdown was
4.36% on eight-item append. The [five-run suite](results/json-counts/unary/suite.txt)
kept all classifications. Correctness took 85.38 s against 85.93 s,
paste took 0.419 ms and bootstrap closure 148 ns. No slowdown over
10% repeated. Retain the private Bel traversal change.

## December 12. Rebuild after PR #207 and check timing drift

Merge 3 of 5 before independent review. [PR #207](https://github.com/getworkloop/coworker-protocol/pull/207)
passed CI and merged as aac8d2337fc80f92571136f325cf1bbbc0ebd794.
The tree matched e485bbb1. The clean [suite](results/json-parallel/main/suite.txt)
retained the same 130 classifications with five passing correctness
runs, median 85.13 s. The [response](results/json-parallel/main/thread-start.txt)
took 4,038.536 ms and the [plain response](results/json-parallel/main/thread-start-plain.txt)
varied from 2,729 to 4,062 ms. The previous trial measured 2,678 ms
with the schema. Check both fixtures again with the original five
samples, then compare the schema case against the previous main in
five alternating pairs. Recheck the 12.31% increase in
bel-put-comparator-dynamic in ten alternating pairs. Use the native
PGO builds on the M4 Max with Rust 1.100.0. The merged binary has
SHA-256 `e9ae2c9044d11b8fc3870c66242b8e9f76b12fa46a0faf8fc2331266f480ecd2`.

## December 12. Parallel discovery on aac8d233

Use separate branches and baseline binaries at the same commit.
The VM agent on the first M2 Max will investigate revalidating
simple leading typed parameters on every recursive call. Aim to cut
the original one-character decode by 10% while preserving mandatory
predicate calls, errors, live edits and scheduling. The binding agent
on the second M2 Max will test multiple trailing implicit-nil optional
parameters against the original empty object with schema. Aim for
10% with binding order, defaults, rest parameters and arity preserved.
The data agent will profile repeated scans and allocation in the full
response and eight-character string, initially by source analysis only.
Use same-machine pairs for discovery. Keep original workloads and
five alternating pairs per screen. Record follow-on hypotheses before
editing. Only optimized, independent reference runs count for acceptance.

The [schema repeat](results/json-parallel/main/repeat-thread-start.txt)
remained slow at 4,155.507 ms on battery. During the [plain repeat](results/json-parallel/main/repeat-thread-start-plain.txt)
the laptop switched to AC and timings returned to roughly 2.7 s.
The laptop reports different power modes on battery and AC. This
observation suggests a source of drift but does not establish causality.
In [five alternating pairs on AC](results/json-parallel/main/response-repeat.jsonl)
the new main won five times with 1.66% median gain, 2,705.137 ms
versus 2,746.096 ms. The [comparator](results/json-parallel/main/put-repeat.jsonl)
was 0.94% slower in ten new pairs. Neither slowdown reproduced under
paired measurement. Use AC for subsequent reference comparisons.

## December 12. Pre-expand private two-operand apply

The data agent counted 1,348 ordinary characters in 89 strings.
A failed membership test traverses 32 control rows. On the dynamic
callback route the dispatcher and guarded target each expand a
two-operand private apply around a complete argument list. Test using
the existing expansion directly there and in the corresponding
numeric wrapper. Keep the same operands, evaluation order, guarded
targets, compact-value scans and public apply macro. Cover live
rebinding, edited rows, identity, arity, defaults and printer behavior.

Pin aac8d233. Expect 10% on the checked eight-character decode.
Use five exploratory pairs and the callback probes. Calibrate with
five groups of three A/A pairs. If the trial merits acceptance testing,
require the greater of 2% and twice grouped median absolute variation
on the same workload for a separate 4/5 screen and 8/10 confirmation,
each with three alternating pairs per group. Keep all original checks.

The [A/A groups](results/json-parallel/bridge/grouped-noise.jsonl)
varied by 1.217% in absolute median. Require 2.44% median gain for
both formal stages. [Five schema-free runs on AC](results/json-parallel/main/ac-thread-start-plain.txt)
measured 2,773.702 ms, range 2,724.059–3,305.033 ms.

The first Studio used Rust 1.100.0 from the pinned Nix environment.
The [typed validation trial](results/json-parallel/studio-typed/screen.jsonl)
won all five pairs on the one-character decode with 11.64% gain.
The [counter probe](results/json-parallel/studio-typed/screen-counter.jsonl)
gained 17.92% on the full table. Eight focused checks passed.
Promote to reference exploration. The second Studio could not access
its Nix daemon. Queue the binding trial on the first Studio after
the VM trial finishes. Keep the verified `no-pgo` baseline unchanged.

**Drop the private expansion.** On the M4 Max, 66 focused tests,
18 decoder cases, five callback checks and 14 native comparisons passed.
[Captured calls](results/json-parallel/bridge/dispatch.jsonl) improved
12.51% in five wins. The [eight-character decode](results/json-parallel/bridge/discovery.jsonl)
slowed 0.31% with two wins. That misses the discovery target.

The [optional binding trial](results/json-parallel/studio-binding/screen.jsonl)
on the first Studio used the same `no-pgo` baseline binary as the
typed trial. Five checks and three additional runs with compilation
disabled passed. The schema-checked empty object went from 2.226 to
1.947 ms, a 12.85% paired reduction with five wins. Baseline variation
was 1.31%. Promote both changes to a combined trial.

## December 12. Validate ordinary closure parameters together

On aac8d233, combine the two bounded checks at the same literal
dispatch site. The accepted parameter shapes are disjoint. Expect
about 10% each on the one-character string and schema-checked empty
object. Both are primary checks. The whole response may benefit less
because these changes leave the per-character scan in place. Estimate
roughly 0.1 s saved if the fixed string cost falls by 1 ms per string.
Check both changes separately and together on the same Studio base.
Reserve optimized acceptance for the M4 Max on AC. Use five groups
of three alternating pairs to estimate A/A noise separately per
primary. Round twice each median absolute group change up to the
next 0.01 percentage point and take at least 2%. Require both floors
and 4/5 screening and 8/10 fresh confirmation wins per primary with
the same group size. Preserve evaluation of live type predicates,
implicit defaults, arity errors, identity, mutations and scheduling.
Check the complete response and all existing guardrails.

The [reference A/A sample](results/json-parallel/parameters/grouped-noise.jsonl)
gave median absolute group changes of 1.6476% on the one-character
string and 1.2688% on the empty object with schema. Use **3.30%**
and **2.54%**, respectively, in both stages. Independent cross-review
found no overlap in parameter shapes. Strengthen the tests by checking
exact arity errors, the direct binding route, mixed forms, and fallback
with a queued thread.

The [combined Studio build](results/json-parallel/studio-combined/screen.jsonl)
won five pairs on both checks, gaining 13.10% on the one-character
string and 12.71% on the schema-checked empty object. On the reference
machine, 63 focused tests, four behavior tests with AOT disabled, 29
checked examples, 35 native CLI comparisons and 11 REPL submissions
passed. Both workloads won all five [screening groups](results/json-parallel/parameters/screen.jsonl)
and all ten [confirmation groups](results/json-parallel/parameters/confirm.jsonl).
The one-character string improved 13.89% then 13.55% (1.224 ms).
The empty object with schema improved 11.67% then 11.46% (0.171 ms).
Both remain above 1 ms. Continue with larger paired inputs, native
and Wasm comparisons, the full suite and regression checks. Sample
the checked response on the idle Studio for diagnostic attribution.

The [larger checks](results/json-parallel/README.md#larger-workloads)
show five wins with 3.34% gain on the 1,785-byte schema response
and 3.53% without. The notification gained 2.49% in four wins. The
schema-checked median is 2,717.14 ms. All 44 scaling checks improved.
The average marginal string cost stayed near 1.05 ms per character.
A [Studio sample](results/json-parallel/README.md#profile-of-the-remaining-work)
found character lookup checks and compact scans on 304 of 1,475
stacks. The candidate matched all 65 cross-backend checks.

The full suite passed five times with a median of 88.65 s versus
85.13 s previously. All 130 statuses were unchanged. Deduplicating
characters rose 20.61% and real REPL startup rose 25.26%. Recheck
the original micro document and startup to the first PTY prompt
in ten alternating pairs. Keep the Nix launch, input and terminal
dimensions fixed. If the micro document is noisy, use the previous
ten-pair group design with five A/A groups and ten A/B groups.

In [ten pairs](results/json-parallel/parameters/micro-repeat.jsonl)
the deduplication difference fell to 0.002%. Fraction addition,
integer comparison and decimal input slowed by 18.11%, 10.45% and
10.34% with median absolute changes over 10%. Run the predeclared
groups for the whole micro document before a decision.

**Reject this build.** In [ten PTY pairs](results/json-parallel/parameters/pty-repeat.jsonl)
with the actual Nix launcher, startup slowed 1.21%, with identical
submissions, rendered move output and zero provider calls. The
[ten groups](results/json-parallel/parameters/micro-grouped-repeat.jsonl)
showed a repeatable fraction addition slowdown of 16.98% across all
ten groups, compared with [3.22% A/A variation](results/json-parallel/parameters/micro-grouped-noise.jsonl).
Integer addition slowed 8.77%. Character deduplication improved 1.59%.
The [Studio combination](results/json-parallel/studio-combined/arithmetic.jsonl)
slowed fraction addition 0.20% in ten pairs. Keep builds separate.
The reference result prevents merging despite the JSON gains.

## December 12. Keep the validator out of the library dispatch path

The pinned M4 Max PGO binaries have no separate symbol for
`builtin_literal`. The text interval for `try_dispatch_applylit`
grew from 8,412 to 10,372 bytes. The two arithmetic expressions are
eligible for cached public plans. They need no new parameter binding.
The independent suite build measured fraction addition 4.10% faster,
so code generation or layout may matter. Keep the fallback in a
separate function using an inlining boundary. Leave the arithmetic
implementation unchanged. Expect the same roughly 10% gains on both
JSON cases and fraction addition within 10% of main. Verify fallback,
argument identity and live bindings as before.

Stay on aac8d233 with the same PGO baseline on AC. Keep the 3.30%
and 2.54% thresholds from the original A/A checks and require fresh
4/5 and 8/10 groups of three on both cases. Repeat the ten groups of
ten micro pairs with fraction addition as an explicit guardrail.
Test a second optimized build on arithmetic as well. Require the full
verification again before accepting this change.

The inlining boundary reduced the dispatcher text interval to 4,332
bytes. The same 63 focused tests, four checks without AOT, 29 examples
and 35 native comparisons passed. A PTY harness stopped draining output
at EOF and timed out waiting for the original executable to exit. A
fresh native replay matched all 11 transcripts and exited. Recheck with
output drained through shutdown. The [screen](results/json-parallel/outlined/screen.jsonl)
gained 14.76% and 9.39% in five wins each, then [confirmation](results/json-parallel/outlined/confirm.jsonl)
gained 14.90% and 13.12% in ten wins each. In [ten groups](results/json-parallel/outlined/micro.jsonl),
fraction addition still slowed 15.96% and integer addition slowed 10.58%.
This also fails the regression gate. Complete the planned independent
build for diagnosis only. Do not carry the inlining change forward.

The second PGO executable built from identical source slowed fractions
2.85% and integer addition 2.40% in [another ten groups](results/json-parallel/outlined/second-micro.jsonl).
The largest slowdown was 3.83% on integer sorting. Both native
executables exited cleanly after draining terminal output. Check the
effect of executable location separately by copying the baseline and
both builds into neighboring paths of equal length and timing each
against the original baseline or its copy for ten pairs. Record these
as diagnostics. Keep the original gate decisions.

## December 12. Control executable location

The [same executable against its copy](results/json-parallel/outlined/path-a.jsonl)
showed a 15.12% slowdown on fractions, ten losses in ten pairs.
Both files have SHA-256 `e9ae2c9044d11b8fc3870c66242b8e9f76b12fa46a0faf8fc2331266f480ecd2`.
The two separate [outlined builds](results/json-parallel/outlined/path-b.jsonl)
[compared at matching lengths](results/json-parallel/outlined/path-c.jsonl)
slowed 6.13% and 1.49%. At those same lengths the [original combined
build](results/json-parallel/outlined/path-d.jsonl) slowed 0.74%.
This reproduces most of the apparent regression without a source
change. The exact cause is unknown. The earlier A/A controls ran
the same binary at the same path, while the comparisons used different
path lengths. Keep the earlier observations and reject that comparison
design for attribution.

Return to the first combined patch without the extra inlining boundary,
same verified binary hashes. Predeclare two independent comparisons on
AC. For each, name both binaries `native` and put them in sibling
directories whose names differ by one letter. Use lengths 8 and 40
for the directory names, matching each original path length. Run A/A
with separate copies in each location, then swap the two assignments
between screening and confirmation. Check hashes before each stage.
Use five A/A groups of three for JSON. Keep the original floors of
3.30% and 2.54%, raising each to twice the new median absolute group
variation rounded up to 0.01% if larger. Expect about 10% for each
primary. Require 4/5 screen and 8/10 confirmation groups for each at
**both** lengths. For all arithmetic guardrails, run five A/A and
ten A/B groups of ten at each length, reversing locations halfway
through A/B. Require no repeatable slowdown over 10% in either
comparison. Repeat larger inputs with both arms at the short length if
the controls and primary tests pass. The unchanged combined source
already passed its five-run suite, CLI, terminal and Wasm checks.

**Confirmed after matching both locations.** The new A/A thresholds
were 4.88% and 6.50% at length 8 and 3.30% and 8.32% at length 40.
The [matched comparisons](results/json-parallel/README.md#control-executable-location)
passed all four screens, including four wins for empty objects with
schema at length 40. All four confirmations had ten wins. Gains were
14.36% and 13.87% on one character and 12.10% and 12.07% on the
empty object with schema. Fraction addition slowed 1.56% and 2.62%.
The worst micro slowdown was 5.76%. The [larger checks](results/json-parallel/README.md#final-checks-on-larger-inputs)
gained 3.86% on the notification, 4.08% on the checked response and
4.03% without the schema. Retain the original combined patch. Its
exact VM diff matches the full suite and cross-backend tests. The
new comparisons supersede the original mismatched-path timings for
acceptance. Apply the path control to future direct comparisons.

## December 12. Rebuild after PR #208 and automate the experiment loop

Merge 4 of 5 before independent review. [PR #208](https://github.com/getworkloop/coworker-protocol/pull/208)
passed all three checks and merged as af8afc13d8fc59bb9d5c4ffc708ad6133e05423f.
The verified commit d09532dab71cc3e1076ffc37f697329748289cc4 and
merged main share Git tree 834894bfc0f38efcbed385c1fbe093acb71a93f8.
The previous [full suite](results/json-parallel/parameters/suite.txt)
had five passing correctness runs and retained 107 of 130 at target.

A pause interrupted the fifth correctness run of the duplicate suite.
Exclude that partial run. With approval to reuse complete pre-merge
evidence for identical trees, rebuild clean main and measure the nine
micro cases, notification, full response with and without schema,
44 scaling probes and five string controls. The M4 Max on AC with
Rust 1.100.0 took 228 seconds from build through the last measurement.
The preceding full refresh took about 17 minutes under different
conditions. These times describe the verification workflow.
The [checked response](results/json-pipeline/main/thread-start.txt)
took 2,690.031 ms (2,686.631–2,718.111). The [plain response](results/json-pipeline/main/thread-start-plain.txt)
took 2,709.984 ms. The [notification](results/json-pipeline/main/benchmark-json-decode.txt)
took 88.996 ms. Both scaling and string documents have a `decode-one`
case. The first summary detected the collision. Keep each document's
readings separate. Revalidated all 305 recorded samples by document
and ID without overwriting or retiming any samples.

Automate trial setup, native and Wasm checks, noise calibration, timing,
suite comparisons, rechecks and exact-revision CI verification. Prioritize
fast feedback on the next JSON trial. Require retained raw evidence,
fresh matched processes and rejection of incomplete or stale runs. Exercise
the runner against the previous pass and deliberately failing fixtures
before trusting it with a new candidate.

The [replay](results/json-pipeline/README.md#replay-a-verified-optimization)
passed all 65 native and Wasm comparisons. The quick probe correctly
reported an inconclusive result for the empty object with schema.
The independent replay of the previous three-pair groups passed both
primaries with ten wins each. Use grouped comparisons for noisy cases
and keep the decision separate from the earlier discovery sample.

## December 12. Check the character guard before allocating a list

Pin af8afc13. The [previous profile](results/json-parallel/studio-combined/counts.json)
found 90 of 1,475 stacks in field extraction during character lookup
checks. The discovery agent on the first Studio will try a bounded
five-field read for literal closure candidates. Aim for 5–10% on the
checked 113-character string and roughly 0.1 s off the full response
if the profile transfers. Use the same `no-pgo` build flags on both
sides. Recheck ordinary data, captures, shadowing, malformed lists,
cycles, edits and character-table identity. Keep rejection before
any lookup effects. If the gain is small, only pursue the change
as part of a measured improvement to the full guard traversal.

**Rejected.** The `no-pgo` [five pairs](results/json-pipeline/guard/screen.jsonl)
improved 0.45% with three wins, less than the 0.56% median absolute
[A/A change](results/json-pipeline/guard/noise.jsonl). This did not
justify a full response run. All 64 focused tests, five with compilation
disabled and 18 checked JSON examples passed. Drop the change.

## December 12. Bind plain suffixes after evaluated parameters

At af8afc13 the evaluator still destructures plain suffixes of typed
patterns one step at a time. On the first Studio, try the existing
bounded binder for plain patterns inside the general evaluator's
`pass` when no other thread is queued. Preserve the original predicate
evaluation and continuation. Test argument errors, captures, sharing,
mutation, shadowing and pending threads. Aim for 10% on the checked
one-character string, which builds a control table with 33 typed
calls, and 3% on the complete response. Use separate `no-pgo` builds
for discovery and compare five A/A and five A/B pairs before deciding
whether to continue.

## December 12. Compile dynamic tail calls in the private dispatcher

In parallel on the reference M4 Max, pin af8afc13 and isolate the data
agent's trial from the main checkout. Check whether the private dispatcher
runs once per control row for ordinary characters. Expect about 3,616
dispatches on the checked 113-character string. Only pursue a compiler
change if those calls are present. Try general tail calls with a dynamic
operator and the existing private dispatcher source. Aim for 10% on
`ordinary-string-113` and about 6% on the response if half the measured
captured-call gap closes. Keep live binding, alias, arity, compact input,
mutation and fallback behavior. Use matching `no-pgo` builds, five A/A
pairs and five A/B pairs on the original document. Avoid other local
builds or timings while the agent has the machine.

## December 12. Extend the plain suffix experiment to the handoff

The Studio [plain suffix probe](results/json-pipeline/suffix/trial.jsonl)
won five pairs on one character, with a 7.05% median gain above
[1.34% noise](results/json-pipeline/suffix/noise.jsonl). Ten focused
tests, five with compilation disabled, six compiler checks and 18 JSON
examples passed. Hold the standalone change below the 10% discovery
goal. The remaining two calls through the same evaluator procedure
still inspect the leading typed pattern in the interpreter.

Keep the same af8afc13 build on the first Studio. For a live, simple
leading typed pattern and no queued work, test calling the original
`destructure` and `typecheck` branches directly from the same compiled
entry. Keep the predicate and its continuation in Bel. Check malformed
and mutable patterns, variable markers, argument errors, effects and
rebinding. Use the original one-character decode, five A/A pairs and
five A/B pairs. Measure the handoff alone and together with the plain
suffix change. Aim for 10% together and 3% on the response. Check the
full response on a promising combination.

## December 12. Select a string optimization for reference checks

The combined parameter handoff and suffix binder gained 9.58% in
[five Studio pairs](results/json-pipeline/handoff/trial.jsonl) with
five wins and [0.35% variation](results/json-pipeline/handoff/noise.jsonl).
The 11 focused checks, five with compilation disabled, six compiler tests
and 18 JSON examples passed. Stop below the 10% discovery goal. Neither
the isolated handoff nor the full response was timed for this patch.

The [dispatcher counts](results/json-pipeline/dynamic/counts.json) on
af8afc13 confirmed 32 calls per ordinary character. The checked
113-character input made 3,616 calls in all three evaluations. The
complete response made 43,773 calls. Count the original private
closure by identity only while evaluating the checked expression.
Omit instrumented elapsed times from performance comparisons.

The `no-pgo` native M4 Max builds with counters removed passed six
compiler tests, 11 focused Rust tests, 35 command-line comparisons
and 23 checked examples. One additional rest-list test with all
compilation disabled ran for five minutes. It was stopped and excluded
from passing counts. On the 113-character example the dispatcher
change won all [five pairs](results/json-pipeline/dynamic/trial.jsonl)
with 16.82% median gain and 30.211 ms saved. The [A/A pairs](results/json-pipeline/dynamic/noise.jsonl)
had median absolute variation of 2.24%. Both builds checked all
eight lengths with identical inputs.

On the [checked response](results/json-pipeline/response/trial.jsonl)
the same `no-pgo` builds showed a 10.16% median paired
gain with 5 wins in five comparisons. The arm medians were
3,953.679 and 3,552.176 ms.
[A/A variation](results/json-pipeline/response/noise.jsonl) was
0.05%. Keep this secondary comparison separate
from the predeclared 113-character discovery gate.

## December 12. Verify compiled dynamic calls on the reference machine

Select the dispatcher alone for the first end-to-end run of the
[experiment runner](pipeline/README.md). Use af8afc13 on the M4 Max,
the pinned compiler and the default profile-guided builds. Compile
the current private Bel definition through the existing lowerer.
Extend its two-argument tail `apply` path to ordinary private closures
and primitives only. A macro expansion can read the dispatcher's
local scope. Leave macro and unfamiliar callable values to the
interpreter. Check live row changes, malformed arguments, captured
values, arity, identity, compact data, source edits, and loss of trust.
Keep public Bel, the private dispatcher and all checked inputs unchanged.

Primary is [ordinary-string-113](results/json-parallel/strings.rbel.md).
Expect a gain of about 10% on the string and 6% on the checked response.
Measure the original document with one alternating pair per group.
Use five fresh A/A pairs to set the floor at twice the median absolute
variation rounded up to 0.01 percentage point, with a 2% minimum.
Require four of five wins, then eight of ten fresh pairs with swapped
executable locations and both medians above the floor. Check all 61
other JSON cases, the complete five-run suite, CLI and terminal
results, Wasm parity, regressions and repository CI on the same commit.

## December 12. Start parallel decoding trials on 2128b04e

The five-merge review through #209 found no new blocker. The fresh
schema response took 2,445 ms. The flagged false-with-schema timing
differed by only 0.85% in ten new pairs. Use the verification changes
from #210 for a clean reference on the M4 Max and one full correctness
run per candidate with five samples per workload.

Start three isolated trials. Use one timing job per host, serial
`no-pgo` builds for discovery on the M2 Max, then the M4 Max for
reference checks. Check the same complete response with every
promising change. Record each outcome before integrating winners.

- Loop agent, high effort. Compile a closed typed list traversal with
  opaque elements. Target at least 10% on json-decode-string-1. Verify
  actual admission, live edits to first, dynamic binding, element identity
  and fresh output cells.
- Calls agent, medium effort. Reduce private argument binding and
  handoff overhead. Target 10% on json-decode-string-1. Retain the
  behavior of optional and typed parameters, errors and rest aliases.
- Traversal agent, medium effort. Reduce repeated callback dispatch
  in membership traversal. Target 10% on ordinary-string-113.
  Verify captured arguments, lookup order, mutable rows and escaping
  callbacks. Keep the interpreter available for unproved cases.

Estimate a 5–15% response gain per approach. Use five baseline pairs
and five alternating trial pairs for discovery. Aim for four wins and
the larger of 10% or twice the median absolute baseline variation.
Only the separate reference run can qualify a candidate for merge.

### December 12. Pass typed parameters directly to the evaluator

The calls trial combined the previous plain suffix and predicate
handoffs with direct entry into the first predicate. The reasoning
effort was medium. On the `no-pgo` M2 Max builds the one-character
input improved in all five discovery pairs by a median of 14.59%.
The full schema response gained 4.67% in three of three early pairs
(3,623.43 to 3,454.24 ms). These are discovery measurements only.

Ten of eleven focused tests passed. The original applyclo test
requires declining a one-parameter typed pattern with three arguments.
The revised entry checks the live argument spine against the bounded
parameter tail and leaves every mismatch with the evaluator. Keep
the original test unchanged. Predicate evaluation, argument edits
and scheduling must still see the original futures and live values.

Verify this independent change against 2128b04e on the M4 Max.
Expect 10% on json-decode-string-1 and 4% on the full response.
Use the original micro document and one pair per group. Require the
larger of 2% or twice A/A variation across five baseline pairs,
four of five screening wins and eight of ten fresh confirmation wins
with swapped locations. Run all reference, regression, parity and CI
checks before merging. Report the other two trials separately.

## December 12. Compare typed traversal and callback binding together

Use the M2 Max with `no-pgo` builds at 2128b04e to test the loop,
callback and compact scan patches separately and in combination.
The loop trial lost a test when replacing every cons also changed
the code constructed by the and macro. Replacing just the traversal
call isolated its dynamic behavior. All seven checks passed. It gained
44% on the one-character case in five pairs and 15.55% on the full
checked response in three. The callback trial gained 11.90% on
ordinary-string-113 and 7.18% on that response. After review reject
literal operators before lexical lookup and cover warm predicate edits.

The combined loop and callback build passed eleven focused tests and
the compiler, decoder and rebinding checks. It gained 45.44% on
json-decode-string-1 and 14.67% on ordinary-string-113 with five
wins each. Its full response took 3,006.30 ms against 3,852.58 ms,
a paired 21.98% gain in three of three comparisons. The separate
compact scan trial gained 3.96% on the long string alone. Adding it
to the batch gained 3.19% on the long string, with three full response
pairs at 2,980.83 ms versus 3,852.21 ms for the base. Drop the extra
scan change given the small marginal benefit.

Recheck the two remaining patches on top of the exact tree for #211
on the Studio, including five baseline and five trial pairs. Expect
30% on json-decode-string-1, 10% on ordinary-string-113 and 15% on
the schema response. Preserve opaque arguments, mutable row and list
identity, recursive predicates, live definitions and error delivery.
Only qualify a refreshed main comparison for acceptance.

## December 12. Establish the new reference after #211

[PR #211](https://github.com/getworkloop/coworker-protocol/pull/211)
merged as 371ce045 at 14:12 Eastern. [Saved evidence](results/json-handoff/README.md)
includes the pre-merge samples, rechecks, 130-workload suite and merged
measurements. The one-character input beat the 3.08% floor by gaining
11.60% over five wins and 14.09% over ten confirmation wins. The
paired reduction for the checked response was 4.32%, or 106.82 ms,
with five wins. All reference, Wasm and repository checks passed.

The verified and merged Git trees match at
`e8f61490ee24e113e00780d40f6e965031b5d0fb`. Reuse the validated
suite with SHA-256
`490956788bcff1e944753b9d647468690092deb77e0659af7094f57d2f40fff6`.
Rebuilding merged main brought the five-sample checked response
from 2,468.490 to 2,372.256 ms. The equivalent saving from the
clean snapshots is 96.234 ms. Start the five-merge review count
at one for this pass. The first elapsed half hour included initial
baseline collection, discovery, a corrected arity check, 15.2 minutes
of local acceptance and the refresh. This yields about 190 ms saved
per elapsed hour. Elapsed time includes overlapping agent work.
Separate engineering time was not metered in this first interval.

All 305 fresh samples passed their expectations. Two independent
scaling medians rose just over 10%. They did not repeat in ten pairs
of the exact pre-merge and clean merged binaries. See the [paired
recheck](results/json-handoff/main/recheck-scaling.jsonl).

## December 12. Verify typed traversals and captured callbacks on 371ce045

On the M2 Max, `no-pgo` builds of the merged tree and the combined
change passed focused tests, including the nine new tests. The
one-character decode gained 36.85% and ordinary-string-113 gained
14.74%, both with five wins against a 10% floor. The response gained
20.83% in three of three pairs. Studio wall times varied between
build cohorts. Use only within-pair estimates there. An independent
high-effort review of the combined code found no concrete blocker.

Use the refreshed 371ce045 reference for the full M4 Max verification.
Expect 30% on json-decode-string-1 and 15% on the checked response.
Use the original micro document and groups of one pair. Require
four wins in five screening pairs and eight in ten new confirmation
pairs after swapping locations. Each stage must reach the larger
of 2% and twice the median absolute A/A variation from five pairs.
Require the full correctness run, five samples of all workloads,
native, CLI, terminal, Wasm, regression and CI checks on this commit.

## December 12. Hold 24816827 after reference verification

The first #212 head 24816827 gained 34.29%
in five screening wins and 33.19% in ten confirmation wins against
371ce045. The original checked response gained 17.53% in all five
pairs, from 2,366.737 to 1,953.156 ms. All 130 targets kept their
status. Correctness took 91.71 s, and native, Wasm and CI passed.

Two submicrosecond comparisons failed the repeat regression gate.
The ten fresh pairs showed 21.62% slower public-get-last-id and
14.21% slower bel-catch-throw after first flags of 10.08% and
14.43%. Each was slower in eight pairs. Keep this revision unmerged.
Check path and timer sensitivity in both affected documents using
five groups of three identical-binary pairs, then ten groups of
three candidate pairs with the original paths. Preserve all data.
This is diagnosis only. Any revised head must pass complete fresh
verification, including regression rechecks on its own merits.

### Reuse guarded immediate calls for roots and arguments

Three-pair groups on the original paths gave 0.30% and 8.95%
A/A variation for bel-catch-throw and public-get-last-id respectively.
Across ten groups the median changes were a tie and a 2.34% slowdown.
This does not replace the failed check. Both cases repeatedly execute
already prepared static expansions. An independent high-effort review
found neither case enters a typed traversal.

Reuse the existing effect-free immediate expansion path before
opening a machine for a single root or scheduling a continuation
for an argument. Preserve the same expansion epoch, live operator
and primitive, depth limits and fallback. Target 10% on both short
cases. Require the same JSON primary, floors, five and ten pairs,
full reference, regression, Wasm and CI checks as before. Use the
M4 Max to verify this revised batch against 371ce045.

## December 12. Compile pure calls inside local loops

On the M2 Max at 2128b04e, two high-effort agents targeted cost
per character. One followed pure branches of closed public calls
with supplied optional parameters, with the real comparison and
callback selection still in private Bel. Fix an initial Rust binding
error before measuring. All three focused tests passed. This saved
28.09% on ordinary-string-113 in five of five Studio pairs.

The other agent compiled local set. This passed four tests and
won five pairs but saved only 6.26% on the same workload. Drop the
standalone version. Test an entire while iteration with bounded
destructuring and private local slots. Preserve the live helper,
dynamic bindings, pair identity, lexical updates, effects, errors,
worker scheduling and nonlocal exits. If the proof fails, replay the
original loop before any public write. An independent high-effort
review found no blocker on the guarded paths. Retain the closure
tag guards when extending this to other call sites.

Measure both approaches on the tree for #212. Expect 20% on
ordinary-string-113 from the supplied-argument proof, 50% in
combination with the loop and 20% or more on the checked response.
Use `no-pgo` builds with five A/A and five discovery pairs. Require
the larger of 10% and twice the median absolute variation, at least
four wins and unchanged results. Check each promising approach on
the complete 1,785-byte response. Qualify only the selected combined
change on a refreshed, clean merged main.

### Select the entire loop after comparing both versions

The expanded version passed seven focused tests at 2128b04e. It
gained 88.12% on the long string, 17.28% on a single character and
48.92% on the checked response. The supplied-argument proof alone
gained 14.98% on the full response. Both improved all three response
pairs. Save the separate trials for comparison.

After integrating on the #212 tree 718a89c1 the isolated call proof
improved ordinary-string-113 by 21.44% and the combined loop by
89.36%, with five wins each. The response gained 12.57% for the
call proof alone and 56.56% for the combined loop. Each had three
wins against the same baseline build. The combined candidate passed
16 focused checks. Its one-character gain was 28.48% with five
wins. Compare percentages within cohorts because Studio load varied.

Choose the combined loop for the M4 Max. Expect 70% on the original
ordinary-string-113 and 30% on the complete response. Use one pair
per group with five A/A pairs. Require the larger of 2% or twice
median absolute A/A variation, at least four wins in five pairs
and eight wins in ten fresh pairs after swapping executable paths.
Require correctness, five samples of every workload, all 61 other
JSON cases, CLI, terminal, Wasm, regression and repository checks.

### Recheck on the revised #212 tree

Repeat on the M2 Max with f81cfbe3 and the same loop changes.
Thirteen focused tests passed on the revised base and twenty on
the loop build. The latter gained 89.39% on ordinary-string-113
and 27.46% on json-decode-string-1 with five wins each. Three
response pairs improved by a median of 54.94%, from 3,008.02 to
1,355.36 ms by arm medians. Retain the predeclared reference
primary and thresholds. Studio comparisons remain discovery only.

### Throughput at the first hour, December 12

From 13:46 to 14:46 Eastern the first 15 paired discovery screens
included separate patches, combined builds, two primaries on one
batch, and rebased repeats. Eight distinct approaches reached a
Studio screen. Private parameter handoff, typed traversal, callback
binding, supplied arguments, whole loops and pending addition passed
their discovery floors. Compact candidate scanning and isolated
local assignment fell below 10%. These screens guide the next build.
The reference machine and CI still decide acceptance.

One merge at 371ce045 saved 96.234 ms of checked response time
over the hour. The first #212 revision failed two repeat checks.
The revised candidate was still in verification at the hour mark.
Workers used medium effort for the first binding and callback trials
and high effort for the traversal, compiler, loop, arithmetic and
review work. The coordinator used Max. Overlapping agent sessions
and builds make elapsed time different from active engineering time.
Only elapsed time was measured throughout this interval.

The first countdown prototype passed its two lowering and literal
tests. A new supplementary test that edited a private compiler helper
spent more than 150 s in the fully interpreted evaluator. Stop it
and the queued trial without taking timing credit. Keep the initial
warm guard checks, verify the invalidation directly, restore the
helper and reattach the compiler before checking the public result
with the typed path still disabled.

### December 12. Check edits through shared pairs before landing #212

At f81cfbe3 the native, Wasm, paired and full-suite checks and CI
passed. The one-character result gained 36.42% in ten fresh pairs.
The full response took 1913.576 ms, down 18.16% in five pairs.
The two previous regression signals cleared. The suite tied on
bel-append-eight but a supplementary ten-pair micro check showed
13.28% slower in seven losses. Keep that observation for the
replacement batch.

An independent review then raised a shared predicate issue. Warm
(first 1 '(a b)) in a loaded evaluator. In another evaluator, use
xar to replace the body in the same whole closure with nil. The
original optimized call reused the edited predicate. The test
at f81cfbe3 failed the assertion that the typed path had declined.
Keep this revision unmerged and keep the failing evidence.

The loop trial already observes protected writes through shared
pairs. Check the write generation at entry to the library so a
second evaluator also invalidates the traversal and predicate.
Combine the two trials that depend on this check. Verify both a
warm successful result and mistype after the edit. Check the
public result on the pinned 371ce045 baseline as well.

Use ordinary-string-1 and ordinary-string-113 in the same original
string document as co-primaries for this batch. Require the noise
floor, four of five wins and eight of ten new wins for each,
with one pair per group, and all the usual gates. Expect gains of
40% and 75% respectively and 40% on the full response. Retain all
nine original decode cases, all focused documents, the two
earlier short cases and the full suite in the comparison.

The pinned 371ce045 baseline also fails the public mistype assertion,
even though its traversal check declines. The predicate itself can
still replay. The shared write check at library entry addresses
both calls. All 17 targeted checks on the combined M4 Max test
build passed, including the original public input after the edit.
Measure that fix alone on 371ce045 with matched `no-pgo` builds
and five micro pairs before accepting the combined experiment.

### December 12. Retain compiler reattachment after a local restoration

The isolated #211 fix passed the public case and two related checks.
Against matched `no-pgo` builds on the M4 Max it cost 2.95% for
one character in five slower pairs, with all nine micro deltas
between 0.34% and 4.12% slower. These are discovery measurements.

The combined 3ec9be3e build passed 33 selected Studio tests. Against
the #211 build, the one-character and 113-character strings gained
54.61% and 90.99% respectively in five of five pairs. The full
response improved by 63.59% in three of three. Reference verification
stopped with three failures in 79 Rust tests. Restoring local edits
to list, the private dispatcher and the primitive registry followed
by a valid compiler reattachment should permit ordinary library calls.
The initial check declined those too. Discard this head.

Acknowledging all local writes failed the edited whole case after
reattachment. Instead remember the original value of one protected
field. Only allow library reattachment if the same evaluator wrote
the identical value back into the identical field and pair with
no intervening protected writes, and compiler attachment succeeded.
Keep the trusted image seal expired. Test both original failures and
edits via another evaluator, lookalike copies and intervening edits.

Keep both string length primaries, thresholds and reference checks.

The extra public test after reattaching with an unreverted edit
also caught a stale image assumption after a second evaluator
changed the predicate. It failed with invalid bootstrap argument
list. Expire the trusted image on that reattachment, matching the
local syntax revision behavior. All 11 targeted tests passed on
the M4 Max, including the three original failures. Keep the new
mistype assertion for both evaluators.

### December 12. Hold ab53d8b3 after a late identity lookup signal

The combined trial won all ten confirmation pairs for both primaries.
The short string gained 51.57% and the long one gained 91.08%.
The response improved from 2346.977 ms to 892.610 ms in five wins.
All 501 native tests, correctness, parity and CI passed. The initial
four slowdowns cleared in rechecks. Another case in the repeated
micro document blocked acceptance. Public-get-last-id tied at
0.833 microseconds in the suite but was 12.87% slower in eight
of ten repeat pairs. The default comparison ran 8.47% slower
in nine repeat pairs. Do not merge this head.

The private compiler currently clones both nested pair fields for
identity tests on rows. Borrow those fields during a comparison
of already evaluated slots. Keep the live value, first hit, failed
lookups, nil and type errors. Avoid copying unselected rows in the
existing bounded association walk as well. The coordinator targets
a 15% improvement in late identity lookup with the same two string
primaries, one pair per group and all original gates. Use the M4
Max against 371ce045 with the same benchmark and source boundaries.

### Throughput at the second hour, December 12

Between 14:46 and 15:46 Eastern, 14 of 16 additional paired
Studio screens cleared their discovery floors. This includes
combinations and rebases. Five wins at 10.00% on the lookup repair
fell short of its standalone 18.75% noise floor. The implicit
default trial gained nothing in five pairs. A predicate trial
failed one stack test. After a correction for a pending symbol
expression, all 49 selected tests passed. It improved true by
21.77% in five wins and the complete response by 7.49% in three.

The prepared changes still needed acceptance. Only #211 had landed.
Across two hours, one merge saved 96.234 ms on the complete
schema-checked response, or 48.1 ms per elapsed hour. High effort
went to loop reuse, predicate handling, omitted defaults, compiler
review, private Bel walks, nested operands and scan bounds. The
coordinator remained at Max. The work used one Studio for discovery
and one reference laptop for acceptance. Effort here describes
reasoning settings, not measured model cost.

### December 12. Clean main after [#212](https://github.com/getworkloop/coworker-protocol/pull/212)

[Verified comparison and fresh measurements](results/json-typed-traversal/README.md)
cover 345 checked samples after rebuilding 1c0f33b3 on
the reference M4 Max. The root tree matched 3168d1da. The
full correctness run passed in 92.37 s. The exact
verified suite supplied the comparison for the other workloads.
No project target was lost. All 65 parity cases and CI passed.

The five-sample median of the full 1,785-byte response with schema
went from 2372.256 to 892.735 ms, a reduction of 1479.521 ms.
The plain response took 887.959 ms and the notification
took 23.561 ms. The original nine target count is 0 of 9.
Clean merged main reached the 1,000 ms checkpoint.

From 13:46:08 through 15:55:35 Eastern, 2.16 hours elapsed.
The total reduction from 2128b04e is 1575.755 ms, or
730.3 ms saved per elapsed hour. Individual gains do not add
linearly. Only clean main measurements count toward this rate.

## December 12. Test list length costs during number reading
Use the M2 Max and `no-pgo` builds at 371ce045 for the numeric
traversal agent at high effort. The prepared ten-digit number took
about 14 ms without a tail and 73 ms with 1,140 unread characters in
a preliminary M4 Max probe. The complete response contains three
large numbers. Test whether the unary arithmetic or list walk in
the compiled path is repeating work on those tails. Preserve the
authoritative Bel definitions, public zero and fresh nonzero
representation, shared cells, live helpers and dynamic bindings.
Avoid any host implementation of a particular public function.
Use number-1140 in numeric-suffix.rbel.md with the reader call,
prepared input and checked output intact. Expect a 40% gain there
and 5% for the original checked response. Use five A/A pairs then
five A/B pairs. Require four wins and the larger of 10% or twice
the median absolute variation. The full response, small inputs and
identity checks remain guardrails.

## December 12. Remove repeated proof and arithmetic inside counted walks
On the #212 candidate 24816827 the M4 Max median for control-prefix
is 1.578 ms. The complete decode still takes 1,953 ms and prepares
89 control prefixes. Test whether general compilation of a bounded
countdown in an already admitted pure region can retain the checked
count in a cheaper form for the duration of the walk. No access to
public function names or reader-specific shortcuts in the host.
Keep the checked-in Bel source, fresh output cells and nil behavior,
all dynamic and live edits, dependency guards, predicate failure and
fallback on noncanonical numbers. Only optimize the work proved pure.
The compiler agent uses high effort. Use the M2 Max and reference
tree for #212 for discovery with the original string-costs.rbel.md
and control-prefix as primary. Target 70% in five alternating pairs
after five A/A pairs. Require four wins and the larger of 10% or
twice the median absolute variation. Expect 5% on the full response
and 20% on one character. Rebase and repeat before acceptance.

### December 12. Compare private counts and pending addition

On the M2 Max the initial pending-add trial at 371ce045 passed
15 checks and improved number-1140 by 51.79%. The full checked
response gained 4.60%. The small inputs were nearly unchanged.
Keep it for testing alongside the loop and counted walk.

On the code for f81cfbe3 with the loop experiment, compare private
counts and pending addition singly, then together. Respect the
limits of discovery with `no-pgo` builds. Counted walks and
addition passed 24 targeted tests separately and 27 together.
Each complete comparison used three pairs with three wins.

| Trial | Control prefix gain | Number with 1,140 remaining gain | Response gain |
| --- | ---: | ---: | ---: |
| Countdown | 94.04% | — | 16.71% |
| Addition | — | 50.80% | 10.26% |
| Both | 94.07% | 51.22% | 26.89% |

The first shared-edit guard prevented the restored private helper
test from finishing its public evaluation in 131 s. Stop that
trial. The reattachment correction in #212 resolved the wait.
The first version of the recovery logic still failed a shared
predicate test after reattachment. No timing credit for either.

On ab53d8b3 the combination passed all 54 selected checks including
two new tests of private arithmetic edits by a second evaluator.
The primary json-decode-string-1 improved 48.46% in five wins.
The full response gained 24.83% in three wins, 1353.255 ms to
1017.235 ms. The [suffix test](results/json-pending/numeric-suffix.rbel.md)
preserves the public number reader call and checks its whole result.

## December 12. Trial of the two integer paths on the revised compiler

The coordinator will rebase the pending addition and countdown
experiments onto 3168d1da. The M2 Max will test them together in
a separate checkout, with raw pairs in the arithmetic6 directory.
Target 35% on json-decode-string-1 in the original micro document
and 15% on the complete schema-checked response. Use one pair per
group. Keep the earlier isolated suffix and countdown probes.
If the revised compiler lands, use the same code on refreshed
main and run full M4 Max acceptance before merging this change.
Require the adjusted floor, four of five wins, eight of ten fresh
confirmations and every correctness, parity, regression and CI
check. Retain public data, dispatch, mutations and error behavior.

On the revised compiler at 3168d1da, the two arithmetic changes
passed the Studio compiler, decode and rebinding tests plus 52
targeted Rust checks. The one-character primary gained 48.70% in
five pairs. The complete checked response went from 1,359.521 to
1,006.917 ms, a 25.98% paired gain in three wins. A separate
review found no observable change to operand order, source and
continuation handling, callable identity, edits or count escape.

The full [discovery readings](results/json-pending/discovery/README.md)
keep the control, paired and complete comparisons separate.
Extra public calls to first with a count of 600 preserve the result
(a b) for a two-element list and the expected-pair error on the dotted
input on both compiled builds. With native compilation disabled,
the two additional command-line calls did not finish within 24 or
120 seconds. Do not count the interrupted checks. Compare the
prepared count through the evaluator without command-line reading
and keep those results with the next verification.

### December 12. Clean main after [#213](https://github.com/getworkloop/coworker-protocol/pull/213)

[Verified comparison and fresh measurements](results/json-pending/README.md)
cover 305 checked samples after rebuilding 31fdaf43 on
the reference M4 Max. The root tree matched 8d4993c5. The
full correctness run passed in 96.58 s. The exact
verified suite supplied the comparison for the other workloads.
No project target was lost. All 65 parity cases and CI passed.

The five-sample median of the full 1,785-byte response with schema
went from 892.735 to 620.194 ms, a reduction of 272.541 ms.
The plain response took 624.160 ms and the notification
took 15.518 ms. The original nine target count is 0 of 9.

From 13:46:08 through 16:14:28 Eastern, 2.47 hours elapsed.
The total reduction from 2128b04e is 1848.296 ms, or
747.6 ms saved per elapsed hour. Individual gains do not add
linearly. Only clean main measurements count toward this rate.

## December 12. Reduce repeated local binding and destructuring

On the M2 Max at f81cfbe3, the high-effort VM agent will investigate
a direct handoff for common lexical scopes. Public reader forms
repeatedly expand let, withs and do, bind one value or a two-element
result and continue the original body. A fresh checked replay on the
loop prototype took 1,372 ms for the response versus 518 ms for the
89 isolated string calls and 270 ms for three separate number calls.
Each replay has its own setup and call costs. Test reducing general
evaluator overhead outside the character loop. Retain all live
guards, the exact body environment and late operator resolution,
source provenance, scheduling, aliasing and nonlocal behavior. Use
json-decode-one-field as primary. Expect 15% there and 10% on the
schema response. Screen in five A/A and five A/B pairs with identical
flags, a 10% floor or twice observed variation and four wins. Recheck
on the refreshed tree before accepting any changes.

## December 12. Compile the repeated pure callback of a cursor

Use the high-effort VM agent on the code for #212, ab53d8b3.
Measure the work remaining per iteration once the loop and
its supplied branch have been proved read-only. The 113-character
string took 14.786 ms on the Studio and a one-character string
4.699 ms. Preserve the authoritative Bel callback and its first
matching list tail, key checks, live edits, effects and fallback.
Keep memoization within one verified iteration sequence. Expect
30% on ordinary-string-113 in the unchanged strings document
and 5% on the complete response. Check on the M2 Max, with
five A/A pairs then five A/B pairs against the same build settings,
requiring four wins and at least 10% or twice variation.

## December 12. Avoid repeated work on empty lookup tables

The post-loop arithmetic discovery still takes 9 ms on a one-field
object and 2 ms on true. An ordinary node conversion repeatedly
looks for an entry with a key even when its record is empty or
a default parameter is absent. A high-effort worker tests compiling
generic closed calls with a missing optional argument, a pure
lookup on an empty list and a conditional on its result. Never
skip argument evaluation or live bindings. Preserve default
evaluation, location and side effects. Use the M2 Max, the draft
at ab53d8b3 and the original json-decode-true-boolean-schema. Target
15% there and 5% on the full checked response. Take five A/A and
five alternating discovery pairs. Require at least four wins and
the larger of twice variation and 10%. Rebase before acceptance.

## December 12. Recognize closure-shaped data before scanning its spine

A two-second profile of the post-loop Studio code found 454 of
1,476 main-thread samples under region_avoids_lookup, including
252 under fields. The coordinator will test reading a data row
as a closure only when its leading symbol permits that shape.
Resolve the watched definitions once per immutable scan. Preserve
all lookup identity checks, exact arity, cycles, current bindings,
malformed rows, traversal limits and error paths. Use the existing
1,785-byte checked response as primary on the M2 Max. Expect 15%
with the later arithmetic and scope work and check small cases in
parallel with the other trials. Use serial timing, five A/A pairs
then five alternating pairs and require at least four wins above
the 10% or noise threshold. Do not count profiling measurements.

### December 12. Trial results for scope, iteration and guards

The [discovery record](results/json-scope-guards/discovery/README.md)
keeps the paired readings from each version. On f81cfbe3, reducing
binding work gained 21.27% on one field and 11.13% on the original
response. With the newer compiler and arithmetic at ab53d8b3,
the gains were 30.88% and 15.08%. A new test for edits in a second
evaluator passed with 35 other focused checks, plus five tests
with native compilation disabled. The repeated trial gained 31.80%
and 14.54% respectively.

Reuse within a read-only loop cut 75.66% from the repeated string
and 23.29% from a separate checked replay of the 89 actual suffixes.
The latter used five pairs and the same public string reader with
the unread tail included. The response improved 6.26% in three wins.
The separate implicit default trial lost four pairs on true with a
Boolean schema. Drop it. It is absent from subsequent comparisons.

The updated character guard reduced the response by 23.38% with
four of five wins. There was little change to the small values.
The three changes together gained 32.50% on one field and 40.13%
on the full response over the two arithmetic changes on 3168d1da.
All 50 targeted tests passed on the combination. An independent
review checked initializer replay, pending futures, lexical and
dynamic scope, aliases, captured answers and malformed literals.
No semantic issue was identified. Keep the original CLI and Wasm
coverage and look at the suspended initializer separately.

## December 12. Combine scope handoff, callback reuse and cheaper guard walks

The latest M2 Max trial over both arithmetic changes reduced a
one-field decode by 32.50% in five wins and the complete checked
response by 40.13% in three. Integrate the same three improvements
on 8d4993c5, then recheck on the refreshed arithmetic merge.
Keep macro construction, dynamic scope, body locations, callback
semantics, edited definitions and observable cells unchanged.
The coordinator uses a separate checkout. The one-field case is
the reference primary in the original micro document, one pair per
group. Expect 25% there and 25% on the full response. Require
the A/A floor, four screening wins and eight confirmation wins
with the complete acceptance protocol. Save the measured cohort
and inputs with each decision. Only use the M4 Max for acceptance.

### December 12. Restore the size of the private lexical scope

Hold cce17368. The one-field primary gained 35.07% in ten
confirmation wins and the checked response 39.96% in five pairs.
The runner rejected the changes after repeated slowdowns of
12.98% on the 16-cell traversal, 25.29% on the first identity
lookup and 14.63% on a prepared global read past three captures.

Use groups of three pairs on the original documents, with five
controls and ten per path assignment. The first lookup slowed
6.12% overall. The global read slowed 11.90% in all 20 groups.
No initializer runs in this case. The new future flag enlarged
every private scope. Restore its size with a 32-bit length
filter. A collision only permits a lookup by full name. Test
names separated by 32 and 64 bytes, rebinding and misses.

On the M4 Max repeat full verification from 31fdaf43. Keep all
thresholds and the 25% targets on one field and the full response.
Aim to recover 8% on the prepared read from the failed candidate
and check all three signals against main again.

### December 12. Avoid constructing a caller scope for a closed leaf

Hold 496ed88d. All required checks passed except the prepared
global read. The five-sample suite went from 42 to 46 ns. The
paired recheck found an 11.90% slowdown in all ten pairs. The
same workload lost all 20 groups in the separate comparison
with both executable locations, by 12.05% overall. Restoring
the size of the private scope alone was insufficient. Keep the
smaller representation and its exact-lookup collision test.

The caller of a parameterless bootstrap closure currently copies
the calling scope into a new machine. That scope is replaced by
the captured scope before the body runs. For an atomic body
with no private dispatch plan, perform the same live read in
the captured scope directly. Preserve observers, depth and
arity errors, global edits, captured identity and shadowing.
The coordinator expects at least 20% improvement on the global
read. Use the M4 Max, repeat all three earlier signals, retain
the original 25% goals for one field and the response, and run
the complete checks on a fresh head against 31fdaf43.

The new test in 0155d8ce borrowed a temporary string through
a parser closure. The Rust test build stopped with E0716 before
any timing. Use literal source for both rebinding forms. Keep
the runtime code, baseline, hypothesis and checks unchanged.

### December 12. Transfer a callable value directly to operand preparation

Revision 7e3b00c9 passed the primary, suite correctness and CI,
and reduced the prepared scope read from 42 to 7 ns. Do not
merge it. The runner found public-get-first-id 15.80% slower
in its paired recheck, with seven slower pairs. The independent
20 groups of three pairs split across the two path assignments
measured 1.80% faster overall, with nine slower groups and 17.80%
A/A variation. Keep both results.

A public plan can already contain a ready callable. Omit the
temporary operator frame for closure or primitive values while
keeping the depth check, operand parsing and actual application.
The coordinator expects about 10% on the first lookup without
changing the earlier one-field or response predictions. Keep
the same full M4 Max verification design and recheck all three
previous signals with both path assignments before merging.

### December 12. Share argument preparation within a public call

Revision ea0027d6 failed the regression gate. Its one-field
gain was 34.15% in ten wins. On public-get-first-id, the paired
runner reported 14.58% slower and the separate 60 pairs measured
19.53% slower in 18 of 20 groups. On bel-append-eight the runner
reported 19.55% slower and the grouped check showed 7.32% slower
in 15 groups. Retain those decisions and all samples.

Replace the broad operator change with a narrower way to
enter a prepared call. Where the operator is a closure and
every argument has an immediate static expansion, prepare
the values together and call the same VM. Reuse an operator
lookup only within the immutable sequence. Keep live revisions,
all call guards and the full fallback. The coordinator expects
at least 15% on the public first-row hit and smaller savings on
short append. Keep the same primary and checked response
targets, verification on the M4 Max and grouped comparisons.

### Throughput at the third hour, December 12

Use the same hourly boundaries starting at 13:46:08 Eastern.
From 15:46 to 16:46 the Studio completed 17 more paired screens
and 11 cleared their floors. The total is 38 of 48, including
combinations and checks after rebasing. That is 16 screens and
one verified merge per elapsed hour. The three refreshed merges
through 31fdaf43 cut the response from 2,468.490 to 620.194 ms.
The first three hours saved 616.1 ms per elapsed hour. Merged
main still needs to save 520.194 ms to reach the next checkpoint.

The scope, branch and scan comparisons advanced. A pure suffix
walk missed on the repeated character but passed on the actual
strings. Five other trials missed their primary thresholds.
Three more failed checks before timing. The stack fixture put
a back edge in a head, the location test passed a single frame
as the whole stack, and the register experiment used a dynamic
name that produced the same error on the baseline. Independent
review of that last trial also found that retaining a closure
changed a later decimal alias result. Reproduced on the Studio
with the same three expressions, this ruled out strong cache
references. No timed gains are claimed for those versions.

The first scope candidate passed the primary and failed the
regression gate. The smaller scope revision is in verification.
The coordinator used Max and high-effort workers covered compiler
and VM design, implementation, diagnostic tracing and review.
These describe reasoning settings. The rate uses elapsed time
with the two hosts working in parallel.

### Throughput at the fourth hour, December 12

From 16:46:08 to 17:46:08 Eastern, fifteen new M2 Max screens
finished and eight cleared the discovery floor. Across four
hours 46 of 63 screens advanced. These totals include rebases
and comparisons of combinations. Four runtime changes merged,
one per elapsed hour. The fourth merged at 17:43:48. Its clean
main rebuild was still running at the hourly boundary. At that
time three refreshed changes had saved 1,848.296 ms, or 462.1
ms per elapsed hour. The next measurement updates this rate.

Seven Studio screens missed their thresholds. Earlier wrapper
repairs and a branch source expectation needed correction before
timing. Independent review exposed two stale expansion cache
cases in the numeric fold. The fourth version passed. The
reference candidate retained all unsuccessful reports, including
four earlier percentage-based decisions and a Rust lifetime
error in a test. The final percentage-only decision still flagged
the short public lookup. A separate material-v1 reassessment
of the exact revision and a direct seven-caller replay supported
acceptance. Keep the smaller traversal slowdown under review.

The coordinator used Max. High-effort workers investigated live
calls, operator and argument handling, stack traversal, guards,
and continuation and cache correctness. These are reasoning
settings. Throughput counts elapsed time across both hosts.

### December 12. Clean main after [#214](https://github.com/getworkloop/coworker-protocol/pull/214)

[Verified comparison and fresh measurements](results/json-scope-guards/README.md)
cover 305 checked samples after rebuilding a3f7b9a9 on
the reference M4 Max. The root tree matched 6680cb8d. The
full correctness run passed in 91.02 s. The exact
verified suite supplied the comparison for the other workloads.
No project target was lost. All 65 parity cases and CI passed.

The five-sample median of the full 1,785-byte response with schema
went from 620.194 to 370.399 ms, a reduction of 249.795 ms.
The plain response took 371.558 ms and the notification
took 10.626 ms. The original nine target count is 3 of 9.

From 13:46:08 through 17:46:59 Eastern, 4.01 hours elapsed.
The total reduction from 2128b04e is 2098.091 ms, or
522.7 ms saved per elapsed hour. Individual gains do not add
linearly. Only clean main measurements count toward this rate.

The original ten paired lookup checks added 103.5 ns per call,
a 13.36% increase. The previous percentage-only gate blocked
the same revision. The [separate material-v1 reassessment and
seven caller checks](results/json-scope-guards/callers/README.md)
also used 31fdaf43 as the frozen reference. The loaded two-write
caller improved 14.21%. Repeating the public lookup 8,000 times
improved 19.79%. Keep tracking 16-item traversal, which added
339.5 ns per call across the repeated 1,000-call batches.

### December 12. Apply the material regression rule and review five merges

[The verification runner](https://github.com/getworkloop/coworker-protocol/pull/215)
merged as 07ff4846. All 46 runner tests and all three required
repository checks passed on 975647a1. Only the tool, its tests and
the corresponding project instructions changed. Credit no runtime
gain. The different Git tree requires a fresh reference run. Keep
31fdaf43 fixed for cumulative review. Use the new precheck option
on a same-base retry after a failed run.

Independent review of the five merges found no blocker. It
confirmed the 6.66-fold gain through a3f7b9a9, the earlier lookup
result and the 1,000-call traversal signal. The reviewer flagged
the small margin on string-1, with a maximum of 1.018 ms. Use
the median for the decision and keep the whole range. It also
recommended reducing VM handoffs and repeated suffix traversal.
The earlier instrumented build needed 25,777 handoffs for one
response. At that count the entire 1 ms budget would allow
only 39 ns per handoff, including the work between calls.
Repeat the count after the pending compiler and traversal trials.

## December 12. Evaluate simple predicates in a public branch

After loops and counted walks the Studio still spends about 2 ms
on true with no schema. Try removing machine frames for pure
predicate work in the general public branch compiler. Preserve
the actual public expansion, lexical and dynamic lookup, locations,
thread boundaries, edits, observer behavior and errors. No names
from the application may enter the host. The high-effort worker
uses the #212 draft at ab53d8b3 as a staging point pending clean
main. Check json-decode-true on the original micro document on
the M2 Max. Expect 20% and at least 5% on the checked response.
Use five A/A pairs and then five alternating discovery pairs.
Require four wins and the larger of 10% or twice variation.

## December 12. Extend leaf argument compilation to nested pure calls

The latest whole-response profile shows 104 samples under ev,
79 under apply_operator, 73 under try_symbol_call_prefix and 81
under next_argument out of 1476, with overlap. Test a bounded
expression walk before scheduling fresh argument frames. Limit
this to pure primitive operands that cannot change live state.
Preserve operator lookup, bindings, handlers, observers, scheduling,
locations, edited primitives, error replay and pair identity.
The high-effort VM worker starts at 3168d1da with the arithmetic,
scope, iteration and guard changes staged. Test against this code
on the M2 Max and save raw comparisons in the trial directory.
Target 15% on json-decode-one-field and 10% on the checked
response. Require four of five wins above 10% or the higher
noise-based threshold from five matching control pairs. Run
the full reference procedure if retained.

## December 12. Combine nested operands and branch evaluation

On the version with scope handoff and the two guard improvements,
branch evaluation cut true by 39.64% and the full response by
16.91%. Nested operands gained 11.85% on one field and 9.81% on
the response separately. The coordinator will compare both
against the same M2 Max base on true and one field. Target 30%
and 20% respectively and expect 20% on the response. Require
four wins above the noise-adjusted 10% discovery floor with five
A/A and five real pairs. Check against the individual branch
trial on the full response as well. Keep guards for both form
registries, stack, compiler, effects, identity and alias updates.
Use full M4 Max verification from clean main for retained code.

Repeat the integrated test with both primaries from clean
merged main on the M4 Max after scope and guard verification.
Both must clear the 2% or noise-adjusted floor in screening
and fresh confirmation. Preserve both public expansions and
all fallback behavior. The coordinator will carry only the
measured compiler diff onto the reviewed scope changes.

The earlier draft scope checks flagged a prepared lookup. Carry
the branch and operand changes onto 6680cb8d, including the
smaller scope and captured reads. Repeat both primaries on
clean main. Check all earlier signals in the full suite.

### December 12. Select both compiler changes

[Separate and combined comparisons](results/json-branch-operands/discovery/README.md)
on the M2 Max show 40.38% on true and 35.56% on one field in
five wins each. With the same input and schema the complete
response went from 603.019 to 479.622 ms. Adding nested
arguments after predicates saved a further 3.63% in three
pairs. Review of both compiler paths found no blocking issue.
Include separate parity checks for a live alias edited after
one evaluation and for an effect in an unselected arm.

The three changed compiler files match the combination on the
Studio byte for byte. Earlier staging points 7e3b00c9 and
ea0027d6 were superseded before verification. Include the full
scope and captured read repairs from 6680cb8d on merged main.
Use both primaries with one pair per group for the M4 Max
decision.

## December 12. Compare public primitive expansions after shared edits

Review raised a concrete question about cold primitive dispatch
inside a pure conditional and a nested operand. A second evaluator
can modify the host conditional after a successful branch, without
changing the first evaluator's local expansion revision. Compare
the unmodified main and proposed code, starting with one unrelated
pair edit and then overwriting the earlier expansion's selected
arm in a second evaluator. Test both success sites. Check the same
public entry again after another unrelated local mutation. Check
primitive resolution before and after editing the private table.

The coordinator will use isolated test-only builds on the M2 Max.
Retain cold-main and cold-branch records. This is a correctness
check with no timing credit. Keep any failing run intact. If the
two trees disagree, block the draft until the original expansion,
cache and shared-edit outcomes agree. Repeat the full M4 Max
verification for any revised compiler.

### Reject the first branch and operand revision

The full suite passed on 83bc3b64 against 07ff4846. True
improved 39.62% and one field improved 35.31% in ten wins
each. The checked response measured 294.690 ms. No target
was lost. The launch-apply-or repeat added 25 ns against
moving main. First-row lookup added 229 ns against 31fdaf43.
At 8,000 calls these changed by -0.30% and -17.55%
respectively. Loaded writes improved against both references.

Four additional checks of cross-evaluator edits all passed
on main and failed on that draft. Skipping a cold applyprim
left the two successful conditional expansions absent. Trying
an unsupported primitive populated the unrelated literal
resolution cache. The first change exposed a shared edit too
early. The second hid a shared edit. These checks use internal
evaluator access to the same pairs. The unmodified local run
is in tmp/rapid/verify216. The isolated snapshots and logs
are in tmp/rapid/studio-cold1. Reject the draft despite its
timings. Do not carry over measurements or certify that run.

### Preserve cold expansion and literal resolution behavior

Let Bel fill the original two conditional expansions. Read
the live registry without changing the private cache, including
on declines. This fix passed all 13 focused cases on the M2
Max, including the four new ones. Require them again in the
reference suite. Retain the original primaries, expected savings,
controls, win counts, rechecks and full procedure. Run the
previous flagged documents before the full suite. Check against
the same moving main and frozen 31fdaf43. Use verify216b for
the new reference run.

### December 12. Compare other cold handler sites

After the primitive regression, independent review identified
three more cases to test on 07ff4846 and 37ae742a. Start with
an empty and, a quoted condition, and a pending symbol before a
nonleaf argument. Compare the selected value after a shared
handler edit. Inventory warm sites after these and other ordinary
calls to identify any further reproducible differences. Test
only, with no performance measurements. Keep both Studio logs
and add permanent tests for observable changes.

## December 12. Check cold public handlers before branch evaluation

The additional comparison on the second draft (37ae742a)
found that a quoted condition or an empty conjunction can
also make an edit visible too early. A pending symbol led to
different warm sites but returned the same value in that
case. The census compared 17 expressions after a local write
and included procedure entry and multi-operand conjunction.
Do not merge the second draft. Preserve verify216b and the
separate Studio logs in studio-cold2. The measured 301.636 ms
median describes only the discarded revision.

Require the original handler expansions, including both
continuation sites of a longer conjunction. Leave private
resolution to the VM until the ordinary procedure path is
warm. Keep the original pending-symbol behavior in vref.
Compare all the original probes against the pinned control.
Add coverage for each new guard, shared writes, including
after a successful hot call, and a redefined procedure.
Use the same discovery criteria as before. Keep both main
primaries and the original reference verification procedure.

### December 12. Compare cache histories before another full run

The handler prototype passed all 18 checks on the Studio. True
improved 34.19% and one field improved 17.52%, both in five wins.
The full response improved 10.18% in three wins. The discarded
37ae742a also had one blocking timing. The repeat on the request
ID printer was 10.68% slower than frozen 31fdaf43 and added 7,875
ns per operation. Preserve the failure and require its precheck
on the next head. Test the same guard plus permanent cases in
formsafe2. Extend the earlier 17 observations to 49 calls in five
initial cache states including partly warm dispatch with nested
quoted operands. Start each path from a new evaluator and compare
both the root expansion sites and the private literal cache. Use
the same primary and secondary comparisons for any revision.

### December 12. Keep the pending argument frames when needed

The second version passed all 21 selected tests but 33 of 245
paired cache inventories differed. All differences involved
a nested argument with a quote or an atomic expression pending
after another argument. Calls that previously took the full
argument path can expand a quote, vref or applylit in its own
frame after a primitive-only warmup. Retain that path for such
calls until the relevant quote is warm. Decline mixed calls
with a following atom. Keep the original leaf path unchanged.
Run all the paired inventories and direct cross-evaluator
edits against the control. Require four of five wins on true
and one field at 10% or twice noise on the M2 Max. Check the
full response in three pairs. Keep formsafe3 and any failures.

### December 12. Set aside the branch and operand changes

All 245 cache comparisons agreed with main in formsafe3. All 22
selected tests passed. The five-pair gain on true was 11.11%.
One field improved 4.77% and missed the 10% discovery floor.
The checked response improved 3.77% in three pairs. Set this
batch aside. No runtime code from [#216](https://github.com/getworkloop/coworker-protocol/pull/216)
is included. The [evidence](results/json-branch-operands/README.md)
retains both failed reference runs. A separate 60-pair
diagnostic of the frozen printer signal showed a slowdown of
1.88% with 1,437 ns added. Keep the runner's original verdict.

### Throughput at the fifth hour, December 12

From 17:46:08 through 18:46:08 Eastern, 17 Studio screens finished
and nine passed their numerical threshold. Two reference revisions
failed additional behavior checks. The second also failed a
regression repeat. There was one tooling merge and no new runtime
merge in this hour. Since 13:46:08, 55 of 80 Studio screens met
their numerical criteria. Four runtime merges and one runner
merge took the measured median from 2,468.490 to 366.950 ms.
This is 2,101.540 ms saved over five hours or 420.31 ms per
hour including time spent on discarded work. Attribute no speedup
to tooling. The coordinator used up to three high-effort workers
for compiler trials, focused coverage and independent review.

## December 12. Reduce per-pair cost of data scans

In a separate untimed run of the full benchmark document, the
compact checks visited 8,046,620 pairs and the public region
lookup check inspected 3,438,279 terms. These counts include setup,
warmup and checking. The timed profile also identified both scans.
An earlier bounded preliminary tree walk improved strings by just
3.96%. Try a different approach to reduce the cost of checking
large values, including when the checked bound rejects the call.
Do not assume the absence of compact values or lookup aliases.
The high-effort worker uses 3168d1da plus the staged arithmetic,
scope, iteration and guard changes. Compare with the same base
on the M2 Max using the complete checked response, five controls
and five alternating pairs. Target 12% and require four wins
above the higher of 10% and the noise floor. Keep the original
scan semantics, exact limits, per-call liveness, Wasm and Rust
safety. Save raw results for each trial and rebase and repeat
the full reference procedure for any retained change.

## December 12. Reduce the cost of each read-only callback

A profile after the scope and iteration changes has 104 of 1476
samples in the callback. Test a private Bel implementation that
uses the compiler's existing recursion and identity operations to
work with the actual live table and preserve the original suffix.
Keep host code free of special cases for particular public functions.
The high-effort callback worker starts at 3168d1da plus the staged
arithmetic, scope, iteration and guard work. Use the same staged
base and an isolated M2 Max build for discovery. Expect 25% on the
checked replay of 89 original string suffixes, 15% on the 113-byte
case and 5% on the full response. Use five A/A and five measured
pairs on the 113-byte case with four wins above the adjusted 10%
floor. Require a benefit on the actual strings. Save raw pairs in
the trial directory. Full M4 Max acceptance follows on rebased code.

### December 12. Confirm the scan and callback results on new code

The isolated scan work gained 13.06% in five wins on the complete
checked response. On the M2 Max add it to the combined branch and
nested operands code as a separate trial. Use the same 10% or
noise-adjusted threshold, four wins and the original response.
The private Bel suffix changes gained only 2.23% on the repeated
character, but 19.88% in five pairs on the 89 actual strings.
Check that result with five independent controls and five fresh
pairs, then check the original complete response. Aim for 15%
on the string replay and keep the real case separate from the
original string-length trial. The synthetic result stays below
the discovery floor.

## December 12. Test pure short arms with large unexamined tails

Early counts from the warm response suggest 262 calls to skip
whitespace. Many reject speculative execution only after a bounded
scan of the input. Test whether a general closed call with fixed
parameters can fold an effect-free portion without inspecting
unread data. Use Bel or existing guarded primitives for membership.
Preserve edited predicates, nil, identity, effect order, macros,
aliases and malformed arguments. The high-effort worker starts with
8d4993c5 plus both operand and branch changes. On the Studio use
json-decode-true from the unchanged micro document for discovery.
Target 15% on true and 10% on the checked response. Require at
least four wins and the greater of 10% or twice the A/A variation.
All data stays in the trial directory for acceptance on the M4.

## December 12. Limit pure closure scans to proven dependencies

The warmed trace on branch3 shows 637 repeated admitted calls of
a unary callback with a captured comparison and key. Its lexical
environment retains an unused large table, accounting for nearly
all of the 1,616,975 term visits in the lookup guard. The second
high-effort worker will try a separate, generic proof on a pure
closure. Keep all live reads on the callable, key and argument.
Do not skip a guard for reachable data or a code alias, including
via quoted syntax. No mutation or ambient state may be hidden.
Compare `no-pgo` M2 Max builds on the branch and operand preview
of 8d4993c5. Use the complete response with schema. Expect 15%
there. Require four of five wins and a floor of 10% or twice
A/A variation. Use focused controls and reset to full verification
against refreshed merged main for any accepted work.

## December 12. Keep unused values opaque in admitted comparisons

A separate untimed trace of a warmed response on branch3 shows
703 calls to some declining compact checks, and 637 visits to the
public unary callback shaped like (f (car item) key) inspecting
1,574,960 terms in the lookup guard. The high-effort worker will
test whether the existing trusted Bel library bridge can inspect
just the applicable arguments for a pure comparison. Preserve
all ordinary dispatch, table materialization, edited helpers,
callbacks, equality, numeric and compact behavior, identity and
errors. Do not introduce host shortcuts for public names. Test
on the M2 Max with the branch and operand code on 8d4993c5, using
the original complete response with its schema. Expect 20% there
and little on one field. Require four wins and the 10% or higher
noise floor from five control and five measured pairs. Keep all
data and rebase for full reference verification if retained.

The first trial (keys1) gained 24.13% on the complete checked response
on the M2 Max. Static review found that a repeated alias to a long
string key could force a full validation at every row, even for an
atomic query. For keys2, decline mixed atomic queries and pair keys
before inspecting the pair, and bound the work on mismatching strings.
Aim to retain the 24.13% gain on the same baseline and workload with
the same noise floor and win requirements. Add focused checks for
repeated aliases and a cyclic outer list with a compact payload.

## December 12. Measure the interaction of the two payload scans

On the M2 Max from the measured branch and nested operands version
of 8d4993c5, the spine trial cut the response 16.61%. The private
binary helper cut it 24.13%. A repeated fixed-branch test gained
under 1% on true and the response so drop it. The coordinator
will add only the first two patches to the same base and compare
this combination on the original checked response. Expect at
least 25% in total. Use five A/A and five A/B pairs at the higher
of twice variation or 10%, with at least four wins. Compare the
combination directly with keys alone to check for overlap. Keep
the ordinary fallback on invalid or edited inputs. Inspect alias
identity, callbacks, compact data, sharing and cycles before full
acceptance. Trial directory payload1 on the Studio.

## December 12. Walk live dynamic frames without copying unused values

In the latest isolated CPU profile on the Studio, after branch,
operand and list scan changes, 120 of 1,477 main-thread samples
went to live_stack_cell, 30 under pair_field and 17 under
identity. Also inspect adjacent stack checks. Try reducing
temporary copies while retaining per-call live traversal and
late malformed-frame checks. The high-effort VM worker starts
from the same staged branch and operand version on 8d4993c5.
Use the complete response with schema and the mixed nested
notification, targeting 10% on each. Compare the original
lane at five A/A and five A/B pairs. Require four wins and
the higher of 10% or twice the A/A variation on the response.
Keep sample records on the M2 Max and qualify on the M4 Max.

Stack1 passed 80 of 81 Studio checks. The new lookup test expected
a cyclic stack to decline, but put the back edge in a frame head
on a finite spine. No timings were taken. For stack2, check both
the finite spine and a true tail cycle, and exercise a three-link
prefix into a five-link cycle in the unbounded library guard.
Repeat the Studio checks before timing with the same criteria.

## December 12. Finish pure initializers before building a future

After compiling operands and branches, the Studio profile of the
list-scan build still saw 118 next_argument and 125 apply_operator
samples in 1,477. Try extending the same bounded compiler to
lexical initializers or the result of a selected arm. Keep effects,
locations, pending work, source, observation and mutation visible.
The high-effort worker starts from the staged branch and operand
version on 8d4993c5. Expect 15% on one-field with a property
schema and 10% on the full checked response. Use the original
micro document with five control and five discovery pairs, at
least four wins above 10% or twice measured variation. Compare
the response separately on the M2 Max, retaining the raw
results in finish1. Require full verification on the M4 Max.

## December 12. Bound repeated pair-key work before integrating

On the Studio the combined key and scan trial cut the checked
response by 32.37% in five wins. Static review of the key helper
identified repeated long aliases as a scaling risk. Repeat keys
alone and in combination with a per-key bound, early decline on
pair candidates for atom keys and a cyclic table that exercises
the spine check directly. Use the same staged branch and operand
base, inputs, thresholds and tests for keys2 and payload2. Expect
20% alone and 30% in combination. Save the Studio results under
both trial names and compare the combined changes directly to
each individual improvement before M4 Max acceptance.

## December 12. Reduce repeated live form and lexical association work

In a 1,477-sample Studio profile after branch and operand fusion
and the list scan experiment, 95 samples went through identical,
219 through form, 91 through try_start_public_branch and 103
through try_symbol_call_prefix. These counts overlap. Explore
faster general lookup on the hot path, without widening the set of
admitted forms or weakening live edit checks. The high-effort
worker starts from the branch and operand preview on 8d4993c5.
Expect 12% on json-decode-true-boolean-schema and 8% on the
checked response. Use the original micro document with five A/A
then five A/B pairs for a minimum of four wins and the greater of
10% or twice variation. Preserve lookup order, cycles, arbitrary
identity, mutations and observers. Save trials under forms1 on the
M2 Max. Qualify any winner on fresh M4 Max builds.

## December 12. Compile repeated pure operations into register instructions

The profile after the two payload scans found the local loop in
269 of 1,465 samples. It accounts for about 18% of the remaining
time. Speeding up only this loop cannot solve the full decode.
Test the first reusable building block for compiling whole
procedures and recursive groups from live Bel definitions.
A high-effort VM worker will lower repeated pure expressions to
a small register program in the existing isolated loop before
considering broader entry. Decline before commit on unsupported
selected branches. Preserve edits, the exact identity of results,
live source and handler behavior. Keep all application logic in Bel.
Start on 8d4993c5 with the branch and operand changes staged.
Aim for 50% on the checked replay of 89 reader suffixes, 12% on
the response and measure the impact of the preexisting callback
separately. Require at least four wins at 10% or twice variation
in the five-pair replay after five controls. Save program1 on the
Studio, then use full M4 Max acceptance for any measured winner.

### Revise program1 to compile closed public procedures

Of the 269 samples in the local loop, 221 already fall inside the
callback being measured independently. Keep the loop intact.
Instead test register instructions across a whole public closure
and closed calls after argument evaluation. Start with lexical
bindings, multiple expressions, branches and selected pure paths.
Keep the existing guarded library bridges and original public
fallback. Measure actual coverage in focused checks. Use the
original complete schema-checked response as primary on the Studio.
Expect 20% and require at least four wins at 10% or twice variation
in five discovery pairs after five controls. Compare the original
micro cases and notification secondarily, without a suffix replay.

### Program2. Release mutable program data after the last public reference

Keep program1's scope and evaluated-argument entry. Its bounded
cache could still retain mutable code and later attachments after
the caller releases them. Test weak plan dependencies and constants,
recheck dispatch and exclude immediately declining plans. Require
a weak-payload regression test in addition to the procedure checks.
Use the original schema-checked response as primary on the same
Studio. Expect 20% and require at least four wins over the greater
of 10% or twice variation in five discovery pairs after five A/A
controls. Compare micro cases and the notification secondarily.

## December 12. Carry resolved arguments into the called body

The M2 Max profile of the combined scan trial has 158 samples at
apply_operator, 133 at next_argument and 531 via literal dispatch
out of 1,465. The high-effort compiler worker will try a general
call handoff after the operand compiler. Reduce the intermediate
private steps and temporary values built just to dispatch the same
call. Require the live guard and original behavior for the stack,
operator, forms, source, observation, scheduling and continuations.
On the staged branch and nested operand code on 8d4993c5, target
25% on the notification and 20% on the original checked response.
Require four wins in five pairs above 10% or twice A/A variation
on the notification. Compare the full response on the Studio and
save results under call1 before fresh reference verification.

Call1 stopped after 80 of 81 focused checks passed. The new guard
test supplied a location frame where the evaluator expects a stack
of frames. No timing samples were collected.

## December 12. Verify the call handoff with a live location stack

For call2, correct the stack fixture, check the identity of the
returned globe and exercise a primitive descriptor edited while
its operand runs. Keep the same VM implementation and comparison
on the M2 Max against the staged branch and nested operand compiler
on 8d4993c5. Target 25% on json-decode-notification and 20% on the
original checked response. Require four notification wins in five
pairs above the larger of 10% and twice the A/A variation. Save
the Studio comparison under call2 before fresh reference verification.

## December 12. Compile the remaining private callback loop

The combined payload profile still spends 221 of 1,465 samples
under callback. The prior pure Bel suffix helpers improved the
actual strings 19.88% but the repeated character only 2.23%.
Starting with the branch and operand changes on 8d4993c5 plus
those helpers, try reducing the remaining private dispatch costs.
Only general compiler transformations are in scope. Preserve
the same Bel body, first matching suffix, nominally missing value,
live writes, source and errors. The high-effort VM worker expects
20% on the replay of 89 actual checked suffixes, 10% on the
complete response. First repeat the helpers alone under this
compiler. Use five controls then five real pairs on the replay
for each trial. Require four wins at 10% or twice the noise
floor on the M2 Max. Keep the full checked response separate.
Directories memwalk2 and callback1 precede M4 Max acceptance.

## December 12. Combine bounded lookups and repeated membership scans

Both the new key handling and suffix helpers address the cost
of checking list entries. On the same branch and operand build,
the Studio found 33.43% on the entire checked response for the
scan and key work and 9.76% for the suffix helpers alone. The
helpers gained 22.27% on 89 string suffixes. The additional
unary forwarder only gave 0.22% on its primary, so exclude it.

The coordinator will test the two successful changes together
using the same M2 Max base on 8d4993c5. Keep all table identity,
alias, mutation, input and error rules. Expect 35% on the complete
response. Require four wins above 10% or twice variation in five
pairs after five controls. Compare against each change alone and
omit any redundant change. Keep separate raw inputs and outputs
under collection1. Rebase on clean main for M4 Max acceptance.

### December 12. Keep the scan and suffix improvements

[Studio comparisons](results/json-payload-scans/discovery/README.md)
on the same compiler with branch and operand fusion show that
the revised key handling alone improved the response by 24.29%.
With the compact and character guard changes, it improved 33.43%
in five wins. The additional gain over each change on its own
was at least 12% in direct comparisons. Keep the bounded version
and both independent improvements. Leave out lexical projection
at 9.90%, the closed branch at 0.31% on true, the initializer
at 2.48% and the borrowed stack walk at 8.78% on the response.

On the same base the private Bel suffix helpers gained
22.27% on 89 strings and 9.76% on the checked response.
The complete combination gained 40.83% on the response
in five wins. Its direct comparisons gained 15.91% after
the other two improvements and 36.91% after the suffix
helpers. Keep the combination. Drop the additional unary
forwarder change, which gained only 0.22% on the strings.

The coordinator will repeat full verification on merged main
after the scope size repair and branch changes. Use the full
response with its schema, one pair per group and the original
runner floors. Expect a gain of 25% on the M4 Max. Check the
notification, small workloads, plain response, full suite, live
aliases, native and Wasm. Keep document boundaries unchanged.

## December 12. Verify data, key and suffix traversal together

The coordinator will rebase the seven measured files onto
clean 07ff4846 without the branch and operand experiment. The Studio measured
the three together, against the scan pair and against the suffix
helpers. Each comparison won all five pairs. Recheck the same
complete 1,785-byte response with schema on clean M4 Max main.
Expect 25% on the checked response and a smaller benefit on
a short string. Use one pair per group and the standard runner
thresholds, five controls, five screening pairs, ten confirmation
pairs and the full suite. Include dynamic defaults, table
identity and redefinition with native and Wasm checks.

The two drafts tested in #216 are ineligible. The first failed
four additional shared edit tests. The second failed two more
and a frozen timing. The last isolated prototype passed all
245 site comparisons and 22 selected tests. It retained only
4.77% of improvement on one field, below the 10% discovery
threshold. Set those changes aside. Preserve both failed
reports and require the same printer precheck on this base.

### December 12. Carry the traversal checks into the standalone change

The Studio's first directbase, directjoin and directproof builds
all failed before testing. The seven-file change called a helper
that the branch preview defined. The standalone checkout did not
contain that helper. The first reference candidate was 94c7a40c.
Keep the failed logs and give the run no timing credit.

For the next attempt, inline the same conditions in the private
binary lookup before the virtual table check. Require the live
global and library identities, the embedded spelling, current
definitions, an unobserved evaluation, an ordinary stack without
a location, and presence of the expected form registry. Keep the
normal dispatch fallback. Include no predicate compiler or change
to the pending symbol rules. Use the same complete checked response
primary, controls, regression precheck and parity gates.

## December 12. Isolate reference precheck failures before retrying

At 1df59692 the full checked M2 Max response gained 37.63%
in five wins against the current main runtime. The M4 Max
recorded 10.40% and 916 ns extra on the short string append
against 31fdaf43. The previous branch trial also failed against
that anchor, on request ID printing. Preserve both blocks.
Compare 07ff4846 and 1df59692 against the anchor and each
other for ten groups of three reversed pairs of the entire
original micro suite. On the M4 Max split the changes into
graph scanning alone and the complementary Bel library plus
guard changes. Use the pinned optimized build on both.
Collect separate control and paired samples on the same micro
document. Check for an added 500 ns and over 10% on repeat.
Remeasure the remainder before beginning any new acceptance
run. Check first-hit cost on public tables up to 100,000 rows
separately. The coordinator owns these trials. Retain results
in isolate217b, isolate217parts and size217 under the run root.

## December 12. Keep first-row admission work bounded

Studio public first-hit checks up to 1,000 rows improved by
8% to 87% on 1df59692. A separate 100,000-row check also
benefited. Those public calls may take different paths. The
private eligibility test still used two whole-spine checks,
so measure a limited version which declines beyond 128 rows
even for a first-row hit. Use one proper-list check with Bel
fuel and keep the same public fallback on exhaustion. Test
128, 129, cycles, improper tails and live helper edits.
Use prior grouped reference isolation and a fresh check of
the remaining patch on the M4 Max before any more full runs.
Retain the original frozen precheck block. Compare the same
checked response against clean main and monitor all siblings.

The initial standalone extraction at 94c7a40c failed to compile
on the Studio. Stop the reference build before sampling.
The corrected 1df59692 gained 37.63% in five Studio pairs,
but the reference precheck recorded +10.40% and +916 ns for
five-character concatenation against frozen #213. Keep that
failure. In ten groups of three pairs the scanner portion
added 103.5 ns and the other five files added 208 ns in
isolation. Together they added 291.5 ns. No material signal
repeated in those grouped diagnostics. The version with the
128-row guard added 291.5 ns in this case and gained
35.30% on the checked response against current main.
Require full verification using the previous failed precheck.
[Isolation and raw pairs](results/json-payload-isolation/README.md).

### December 12. Clean main after [#217](https://github.com/getworkloop/coworker-protocol/pull/217)

[Verified comparison and fresh measurements](results/json-payload-scans/README.md)
cover 305 checked samples after rebuilding d04264b5 on
the reference M4 Max. The root tree matched fe7fd51e. The
full correctness run passed in 89.10 s. The exact
verified suite supplied the comparison for the other workloads.
No project target was lost. All 65 parity cases and CI passed.

The five-sample median of the full 1,785-byte response with schema
went from 366.950 to 242.042 ms, a reduction of 124.908 ms.
The plain response took 244.192 ms and the notification
took 8.435 ms. The original nine target count is 4 of 9.

From 13:46:08 through 19:25:45 Eastern, 5.66 hours elapsed.
The total reduction from 2128b04e is 2226.447 ms, or
393.3 ms saved per elapsed hour. Individual gains do not add
linearly. Only clean main measurements count toward this rate.

A ten-pair recheck cleared the initial two scaling signals
but a sibling took 13.42% longer. In 60 grouped pairs using
both path assignments, all 44 cases were within 3.63%. Keep
the original timing records and use the fresh main sample.

## December 12. Count residual live procedure dispatch

After the bounded keys and list scans improved the checked
response by 33.43% in discovery, profile the remaining public
calls on that same build. The high-effort diagnostics worker
will instrument a throwaway copy of the compiler on 8d4993c5,
with branch fusion, operands and both scan changes staged.
Count calls, fast library outcomes and repeated interpreter
work on one full checked response with the schema. Expect a
few procedure families to account for at least half of all
declined closure entries. Check this against an actual replay
on the M2 Max. Keep any timings out of acceptance. Do not
activate observers or change the evaluator's decisions. Keep
the serial records in trace3, separate from all timed jobs.

## December 12. Compile repeated pending arithmetic across a recursive walk

The two independent procedure traces agree on 47 calls to the
admitted length closure. A separate instrumented replay on the
payload2 build found about 65 ms inside these library calls.
Earlier pending additions cut the cost of counting unread tails
in number conversion, but some overhead remains. The high-effort
compiler worker will try to remove materialization or expression
dispatch for generic pure recurrence patterns. Preserve fresh
number cells, shared aliases, ordinary pair and dotted errors,
active bindings and fallback on edits. No named host behavior.

Use the M2 Max with the payload2 code on 8d4993c5. Target 50% on
number-1140 in numeric-suffix.rbel.md and 12% on the full response.
Test five control and five alternating discovery pairs. Require
four wins and the greater of 10% or twice variation. Measure
the original response with its schema separately and qualify
any winner on clean main with full M4 Max verification. Retain
the raw records under wide1.

### December 12. Guard previously expanded application folds

The wide1 trial passed 128 checks and improved number-1140 by
50.58% in five wins and the full response by 15.68% in three wins.
Review found a discrepancy when another evaluator edits unprotected
syntax after a macro expansion has been cached. Hold wide1. Test
a guard that leaves uncertain expansions in the ordinary VM and
add cross-evaluator regressions. Keep the same baseline, machine,
checks and thresholds. Target 50% on number-1140 and 12% on the
full response. Keep the new discovery results under wide2.

### December 12. Preserve cache misses on restored functions

Review of wide2 found that skipping a cache miss on protected
syntax can change a later result after another evaluator edits
that syntax. Require both function expansions to be current
cache hits. Test ordinary warmup, reuse and fallback after edits.
Keep the wide2 plan and thresholds, with 50% on number-1140 and
12% on the full response as targets. Record results under wide3.

### December 12. Check the expansions used to apply each wrapper

Building a function without invoking it can warm both function
expansions while leaving the application helpers cold. In wide4
also check the existing conditional and template expansions in
the private helpers. Exercise an escaped wrapper, an immediate
call and a shared helper edit. Keep the wide3 plan and thresholds,
targeting 50% on number-1140 and 12% on the full response.
Record results under wide4.

### December 12. Keep every expansion that a later edit can expose

The first guarded revision gained 50.41% on number-1140 and
16.13% on the response. It passed 135 checks. Do not advance
it. In separate source review, a second evaluator could edit
a previously cold function body after an unrelated data write.
The next proposal required two matching function expansions.
Review before timing found a second way to leave a site cold.
Saving the result of composition is enough to warm the two
wrappers without warming the helper that applies them.

Check the conditional and quotation sites as well. The added
tests warm the two halves separately and change the shared
syntax. The independent reviewer found the identified cases
addressed. Require the same paired thresholds on the guarded
code and retain the diagnostic results for earlier versions.

## December 12. Lower simple live wrappers in the existing compiler

On the scan build, 387 of 3,137 closure entries that the library
declined came from std/field. It has two normal arguments, an
optional default, a local and a branch. The earlier general
register program trial saved only 0.12% on the full response,
so drop it. Try a different, cheaper and more general route
using the existing guarded compiler for short calls. All named
operations remain ordinary calls to their current definitions.
Preserve fresh values, edited dispatch, defaults, effects,
failure order, identity, forms, location, scheduling and source.

The high-effort VM worker starts on the same payload2 staged
code on 8d4993c5 as the trace. Expect 15% on the mixed notification
and 12% on the full checked response. Use five A/A and five A/B
pairs on the notification and require four wins above 10% or twice
variation. Keep raw outputs as read1 on the M2 Max and qualify
any winner on clean merged main on the M4 Max.

## December 12. Recheck wrapper admission with sealed forms

On the M2 Max read1 compiled and 124 selected checks passed.
All three new wrapper checks declined their first valid call,
including the empty table case. No timing credit. Keep wave10.log
and the original comparisons. For read2 on the same staged base,
check which live form handlers the VM actually calls before testing
the public form registry. Retain the original assertions and guards
for replacements, edits, effects and dynamic scope. Repeat the
same checks before measuring against the same targets, A/A and
A/B protocol and acceptance floors as read1.

## December 12. Give registered calls priority over wrapper binding

Read2 compiled, but all four focused checks failed on the M2 Max.
The first isolated decline in wave11a.log was a lookup on nil.
The installed lookup has a leading let and dotted parameters.
The wrapper binder rejected that pattern before consulting the
existing guarded binary bridge. No timing credit.

For read3 keep registered callables on their existing routes by
live identity, including aliases. Keep all assertions and require
the same original comparisons and thresholds on the same staged
base. Retain both failed trials. Drop this route if it still fails.

## December 12. Reduce the cost of scalar assignment expansion

On payload2 the warmed response executed 370 macro calls to set
and many related binding and nested expansion steps. Explore
cheaper preparation or handoff of simple lexical assignments
in the general compiler. Require the existing sealed expansion.
Keep the visible value and timing of writes, extended places,
threads, locations, nested rebindings, error order, continuations
and source. Decline before effects when an assumption fails.
Use no application or named procedure shortcut.

The high-effort worker uses the payload2 trial based on 8d4993c5.
Target 15% on the original full response and 10% on the mixed
notification. Require four of five alternating wins over the
larger of 10% and twice control variation on the full response
following five A/A pairs. Save the raw Studio tests under assign1.
Any retained trial requires full M4 Max acceptance.

## December 12. Share guarded work across live stack inspections

After the three list and key changes, the 15-call Studio replay
has 126 of 1,478 samples under live_stack_cell and 82 under
region_stack, with additional work in ordinary_stack. The earlier
borrowed traversal alone saved 8.78% on a different base. Try to
remove more of this work by sharing or simplifying checks of the
same public frames. Keep all required malformed-tail, cycle and
limit checks. Preserve live mutation, aliases and cross-evaluator
writes, observer modes, source, scheduling, location and binding
precedence. Avoid retaining stack contents.

The high-effort VM worker uses 8d4993c5 plus the staged combined
key, scan and suffix experiments. Target 15% on the complete
checked response and 10% on a notification. Require four wins
above the greater of 10% or twice variation in five pairs after
five A/A controls on the full response. Retain checks and data
under frames1 on the M2 Max and verify on fresh M4 Max main.

### December 12. Recheck the guarded fold after the suffix changes

The correction requiring all relevant cache entries passed
157 focused checks. It gained 46.13% on number-1140 in five
wins and 18.37% on the full response in three pairs on the
Studio. The coordinator will repeat this on the combined scan,
key and suffix base. Target 40% and 12% respectively. Keep
five controls and five alternating pairs on number-1140 with
four wins at 10% or twice the observed variation. Compare
the original checked response separately. Rebase any winner
and repeat full verification on the M4 Max.

## December 12. Lower a common short-circuit expansion

On the warmed scan build, or accounted for 385 of 1,457 macro
entries, with related calls contributing to 25,777 handoffs.
Test a general improvement to handling the original expansion
of a disjunction with ordinary effect-free operands. Preserve
exact first truthy value, fresh identities, short circuiting,
errors, alias and dependency writes, scheduling, locations,
arbitrary captured variables and source. Keep all public policy
in Bel. Allow fallback before effects only.

The high-effort compiler worker starts from 8d4993c5 plus the
measured combined scan and suffix sources. Target 15% on the
mixed notification and 10% on the full schema-checked response.
Use five A/A and five discovery pairs on the notification
with four wins and the higher of 10% or twice noise on the M2
Max. Save checks and timings under either1 before any fresh
M4 Max acceptance.

## December 12. Check both source paths for the short-circuit expansion

In either1, 134 of 135 focused checks passed. The new assertion
expected the surrounding frame for a reader-created call. Reader
pairs have source metadata even without a file, so rbel/source-call
chooses the call itself. For either2 keep the VM unchanged and
compare both reader and generated calls against rbel/source-call.
Repeat the same tests, workloads and thresholds under either2.

## December 12. Avoid repeated classification of ordinary calls

In the 15-call replay after all three data traversal changes,
ev accounts for 165 of 1,478 samples. Inside it, 70 include
literal and 46 include proper. The next symbol call also needs
a live operator and form lookup. Try lowering the repeated
classification of a nonliteral symbol-headed expression
without materializing intermediate data or rechecking the
same properties at each step. Preserve live handling of lit,
uvars, form registries, globals, malformed data, source,
effects, scheduling, observer behavior and deoptimization.

The high-effort compiler worker starts on 8d4993c5 plus the
combined scan and suffix code. Aim for 12% on the mixed
notification and 10% on the original checked response. Compare
five alternating pairs on the notification after five controls.
Require four wins and the greater of 10% or twice control
variation. Retain results under classify1 on the Studio and
verify any accepted changes afresh on the reference Mac.

## December 12. Combine two reductions in VM call overhead

On the Studio the shared stack check improved the original
schema-checked response by 15.80% in five pairs. The guarded
application fold gained 46.13% on number-1140 and 18.37% on
the full response before the suffix change. Compare each
component with the same base containing all three data
traversal changes. Check both together and measure directly
against each component. Drop a redundant change.

The coordinator expects 25% on the complete checked response.
Require four wins in five pairs at the higher of 10% and
twice A/A variation. Use five control pairs, the same M2 Max
and separate Studio builds starting on 8d4993c5 plus the
combined traversal work. Verify the added cache invalidation
case and binding length collisions. Keep exact identity, live
operators, alias edits, source, observer and scheduler behavior.
Record under joined1. Repeat full M4 Max acceptance on clean
main for the retained changes.

## December 12. Compile an early return before a loop

Of the 3,137 closures declined in the instrumented decoder,
262 were skip-whitespace. Its common case returns the input
after a failed predicate. Try compiling that path, including
simple predicate calls in the test, without running or
looking through the other arm. Preserve the original live
Bel expansion, dispatch, edits, source and effects. Avoid any
dependence on the names or definitions of application code.

Use a high-effort compiler worker on 8d4993c5 with the staged
collection1 experiment. Aim for 15% on the mixed notification
and 10% on the checked response. Keep records as guarded1 on
the M2 Max. Require four wins in five alternating pairs after
five identical controls on the original mixed notification.
Use 10% or twice variation, whichever is higher. Any winner
receives full M4 Max verification against refreshed main.

## December 12. Reduce operator and argument handoff work

On the prepared combined data scans, apply_operator appears in
118 of 1,478 samples and try_call_setup in 71. On the earlier
trace, 25,777 steps transferred control. Explore eliminating
unnecessary copies, repeated list validation and handoffs in
this part of the private interpreter. Keep observable macro
behavior, mutation, scheduling and source. An earlier attempt
to skip the operator frame outright slowed a public lookup.
Check it explicitly. Expect 12% on the full response and 10%
on the small notification.

Use a high-effort VM worker on 8d4993c5 with the staged
collection1 trial. Keep data under operator1 on the M2 Max.
After five A/A pairs, require four wins in five alternating
pairs on the original checked response with a floor of 10%
or twice the variation, whichever is higher. Any winner
receives full M4 Max verification against refreshed main.

## December 12. Evaluate more of the current call in one dispatch

The sample of 15 checked decodes includes 136 of 1,478 samples
in try_symbol_call_prefix. The earlier trace contained 25,777
VM handoffs. The small classification trial gained 7.43% on
the notification and 5.29% on the checked response, below the
discovery floor. Try a larger reduction in repeated work from
symbol lookup to entering a resolved call with simple inputs.
Keep the same live Bel operators, arguments, lookups, effects,
identity, edits, error behavior, stack and public source.

Use a high-effort VM worker on 8d4993c5 with staged collection1.
Target 15% on the checked response and 10% on the mixed
notification. Measure five identical controls and five pairs on
the full checked response. Require four wins and the greater of
10% or twice the observed variation. Retain under pipeline1 on
the Studio. Qualify any winner on fresh main on the M4 Max.

## December 12. Reduce the cost of plain pair storage

A CPU sample of fifteen checked calls on a3f7b9a9 included
306 memory management samples out of 1,421. Release and
allocation of short-lived pairs are particularly common. Try
shrinking plain cells by separating cold metadata and lowering
the cost of freeing their unique spines. Keep exact Rc identity,
weak references, atom and pair contents, mutation, syntax cache
fills, source metadata, image restoration and deep drop behavior.
Keep all code safe on native and Wasm.

The high-effort storage worker starts with 8d4993c5 and the
combined joined1 Studio changes. Target 15% on the checked
response and 10% on the notification. On the M2 Max, use
five control pairs and then five alternating pairs on the
full checked response. Require four wins at 10% or twice A/A
variation. Keep the samples as cells1. Confirm any survivor
on refreshed main with the full reference procedure.

## December 12. Avoid intermediates in the library return path

The clean a3f7b9a9 profile shows 605 of 1,421 samples reached
try_dispatch_applylit and 614 reached fast_library. Both counts
are inclusive. Memory management accounted for 306 samples.
Try a different private return representation for the frequent
handoff between evaluator and library. Keep public primitive
results, aliases, errors, effects, edits, scheduler and all
source and continuation details. The existing live definition
and guards must still decide the full result.

Use a high-effort VM worker starting with the joined1 Studio
changes on 8d4993c5. Expect 12% on the complete checked response
and 10% on one field. Use five controls then five alternating
pairs on the original checked response. Require four wins and
the larger of 10% or twice A/A variation. Keep samples as
transfer1. Verify any survivor on refreshed reference main.

## December 12. Avoid sets in the bounded argument walker

For the next independent change to the joined1 code on
8d4993c5, check bounded argument lists without allocating a
set of visited cells. Use a bounded cycle test. Require exactly
the previous decline for cycles, malformed tails and over-limit
inputs, even across a back edge at the limit. Retain mutation
and identity. The high-effort VM worker expects 10% on the
full checked response and 10% on one field. The coordinator
will measure spines1 on the Studio with five controls and five
pairs. Require four wins and a gain of 10% or twice variation,
then repeat full verification on refreshed reference main.

### December 12. Combine resolved calls and shared stack validation

The resolved symbol pipeline won all five pairs with an 11.71%
gain on the full checked response. The shared stack trial now
on joined1 avoids some of the same work. Retain that exact
stack traversal and remove duplicate operand work without
adding independent caches. Recheck the original behavior for
malformed stacks, marks, effects, locations, aliases and partial
evaluation before claiming a gain. The high-effort VM worker
will port the compiler change onto joined1. Use pipeline2 on
the M2 Max and repeat the original screening and threshold.
Target a further 10% on the checked response over joined1.
Confirm any retained trial on refreshed main on the M4 Max.

## December 12. Share pure suffix work across calls

Independent review identified a repeated pure path where two
length calls count the same long tail. The instrumented replay
before the application fold attributed 64.7 ms to the length
bridge. Test eliminating duplicate work on a common traversal
suffix. Only compile an established law of the live Bel program.
Do not replace the Bel procedures or introduce a native length
or prefix operation. Guard against altered inputs, redefinition,
alias edits, errors, cycles and changes in evaluation order.

Use a high-effort compiler worker with the staged joined1 code.
Expect 20% on number-1140 and 10% on the checked response.
Keep the pairs as shared1 on the M2 Max. Compare five control
pairs and five candidate pairs on number-1140, requiring four
wins and the larger of 10% or twice variation. Check the complete
response separately. Requalify any winner on fresh main.

## December 12. Retest stack, fold and proof on the updated VM

On the earlier joined1 base, sharing the guarded application
fold checks across VM steps improved number-1140 by 11.51%
in five wins. It saved 3.46% on the checked response in three
pairs. No arithmetic or call may be skipped. A successful
proof applies to one operator in one machine until the next
edit or expansion cache fill. Dependencies, observer state and
arguments must still be checked. Independent review recommended
a reentrant test that overwrites a shared macro expansion. Add
it before integration and preserve the earlier timings.

The coordinator will use the M2 Max to measure the updated
branch and traversal bases with the final scope and operand
work. Compare joined1 with the same changes plus the proof.
Target 25% over the traversal base on the checked response,
and a further 10% on number-1140 over the fold and stack
changes. Require four wins above the greater of 10% or twice
variation in each applicable comparison, after five controls.
Use separate directories for nextbase, nextjoin and nextproof.
Qualify any survivor on the M4 Max after a fresh main build.

The earlier rebased trials included the second branch and
operand draft. Omit it after its correctness failure. The
Studio will rebuild directbase, directjoin and directproof
from 07ff4846 with the seven-file traversal change. Check
directbase against clean 07ff4846 on the original full
response as well. Apply the same controls, thresholds and
direct comparisons. Keep raw timings and focused checks.

## December 12. Enter a sequence of calls without repeated dispatch

A full checked response still used 25,777 VM transfers on an
earlier build. On clean a3f7b9a9 the interpreter loop accounted
directly for 316 of 1,421 samples. The first register trial was
too narrow and retained a value across calls. Test a more general
route for chains of evaluated arguments, intermediate results
or continuations. Use only current definitions and preserve
proper recovery at the exact instruction that can fail, yield,
mutate, escape or resume. Avoid retaining user data and keep
all checked public identities, stack boundaries and source.

Use a high-effort compiler worker with 8d4993c5 plus joined1.
Target 25% on the checked response and 15% on one field.
Measure five controls then five alternating pairs on the full
checked response on the M2 Max as slots1. Require four wins with
at least 10% or twice control variation. Recheck any winner
on refreshed reference main.

## December 12. Keep intermediate expression tests borrowed

In a new Studio profile on the joined1 combination 212 of
1,481 samples landed directly in Value drop glue. Of those
69 were in ev, 38 in literal and 31 in proper. A narrower
classification trial on the older scan base improved the
notification 7.43%. Try a broader compiler approach to reduce
reference count traffic across expression inspection. Avoid
changing the lifetime of live cells at calls with effects.
Preserve source, exact identity, edits, observation, recovery
and continuations. Do not special-case an application.

Use a high-effort compiler worker on 8d4993c5 plus joined1.
Expect 15% on the checked response and 10% on one field.
Use five controls and five alternating pairs on the full
checked response. Require four wins over 10% or twice variation,
whichever is greater. Keep samples under inspect1 on the M2 Max.
Verify any winner independently on refreshed reference main.

## December 12. Reduce hashing on repeated live bindings

A Studio sample covering 24 checked calls after joined1 places
90 of 1,481 observations in SipHash writes and a further 17 in
the hash builder. The common paths include library admission,
dispatch and preparation of public calls. Explore removing
repeated hashes of the same current symbolic binding. Preserve
all actual name comparisons, collision handling, current
definitions, shared edits, lexical and dynamic shadowing, weak
reachability, source, effects, errors and continuations. Do
not weaken protection against untrusted inputs.

Use a high-effort binding worker on 8d4993c5 plus joined1.
Aim for 12% on the checked response and 10% on the notification.
Keep the experiment as bindings1 on the M2 Max. Use five A/A
pairs, then five alternating pairs on the complete response,
requiring four wins over the larger of 10% and twice control
variation. Requalify any winner on fresh reference main.

### December 12. Recount VM work after the two call changes

Use a pinned, separately instrumented build of joined1 on the
M2 Max. Trace a single warmed, complete, checked response.
Record all remaining literal declines, VM handoffs and library
entries. Compare a counts-only run with a second run adding
inclusive timing inside each call. Discard timing results
outside this diagnostic. Keep the same replay as the earlier
count on the shorter data scan. Use the remaining handoffs
and their counts to choose larger compiler changes. Keep the
instrumentation and trace inputs separate from release code.

## December 12. Combine classification with the tail loop

Reducing handoffs at private frame boundaries saved 13.23% on
the checked response in the original preview. A separate
lowering of predicate tests with borrowed operands saved 12.81%.
Both changed how ev executes. Determine which parts are
complementary. Retain the original slots1b and inspect1 records.
An earlier Studio export of slots1 conflicted with another
export while handling the shared Git index. Serialize those
steps. No timings came from the incomplete export.

Repeat slots2 with two additional checks from review. The 65th
frame must see exactly the fresh results from the first 64. The
quote path must use its current handler after another evaluator
edits the shared form entry. For inspect3 keep the live literal
and symbol handling from inspect2, which did not have a separate
timing. Require the actual resolved sources of the predicates,
their helpers and their callers. A build with an alternate no
or atom must retain the owned path. Verify both source changes.

Try each on the original joined1 discovery base. Require a fresh
comparison at the same limit before advancing either. Test the
combined changes as fused1, aiming for 20% on the checked
response and 20% on one field, with five direct pairs against
each individual part. Keep both only if each adds meaningful
time savings. All comparisons are independent of acceptance.

Use a high-effort compiler worker on 8d4993c5 plus the measured
joined1 combination. Use the checked 1,785-byte response on
the M2 Max, with five control pairs then five alternating pairs.
Require at least four wins and the larger of 10% or twice the
control variation. Retain raw values and checks as fused1.
Start any acceptance run fresh on merged main on the M4 Max.

## December 12. Compare the guarded fold and predicate paths together

On the current compiler without the rejected branch change,
the fold, stack and proof improved the response by 23.09%.
Within this build the frame changes alone yielded 14.66%,
borrowed predicates 15.87% and both 17.12%. Compared directly
to the predicate change the added frames gave another 2.13%.
Include the corrections for cold template targets and primitive
registry writes. Compare each combination against the bounded
traversal baseline. Check all 245 cache histories and the
cross-evaluator edits in separate test builds. The coordinator
and an independent reviewer will check the simpler path before
integration. Record the pinned Studio results under basec,
foldc, inspectc and fusedc. Aim for at least 30% on the full
checked response and 10% on one field. Require four wins in
five pairs and at least 10% gain or twice variation after five
control pairs. Use separate current and frozen comparisons on
the reference machine after refreshing main.

## December 12. Verify a shared transformer after compiler reattachment

The independent review of the combined candidates found another
potential difference. Another evaluator can install a fresh plan
on a shared closure without writing its source. Preserve the
interpreted expansion cache and guard each use of a folded
transformer after reattachment. Test this on the bounded baseline
and before and after the new checks. Compare edits to a private
literal body on the baseline and the proposed changes. Keep all
diagnostics separate from uninstrumented detection and timing.

The coordinator and reviewer will use the M2 Max with the
bounded lookup version of 07ff4846. Test the combined method
as reattach1 and compare it directly with borrowc without any
application change. Screen the full schema response after five
controls, with four of five at 10% or twice control variation
and compare one field as a secondary. Require the same cache
state and error behavior across evaluator edits.

## December 12. Test inspection without call folding

On the directproof2 comparison, borrowed fields were 15.87%
faster on the complete response, and adding the continuation
chain contributed 2.13%. Compare borrowed fields and the chain
individually on top of the bounded traversal revision without
the application fold. Compare the results on the same machine
with the same bounded build. Keep the five control and five
trial pairs for each. Require at least four wins and at least
10% or twice control variation. Expect 12% on the response and
10% on one field. Repeat the 245 inventories and a shared
source mutation probe on both sides. Keep the results as
borrowc and chainc on the Studio. The coordinator will open
a standalone verification on whichever change is ready if
the application fold needs further work.

## December 12. Select the guarded application and inspection changes

The updated comparison used d04264b5's runtime. On a separate
M4 Max profile of the complete checked response, 343 of 1,390
main-thread samples landed directly in the step loop and 117
in live stack lookup. Literal application appeared in 452.
These counts overlap. The Studio gained 24.01% on the checked
response with the fold and shared stack. Borrowing predicate
operands brought the gain to 35.05%. Adding the continuation
loop raised that to 36.57%. Drop the extra continuation loop.

Review found a shared macro plan could be replaced without a
local syntax edit. The original candidate then reported a
callable error on the next shared edit. The control returned
nil until the next local revision. Reject the candidate and
require the reattachment checks. Preserve the separate finding
about shared edits to the private literal source. Current main
and both alternatives agree on that case.

On the same bounded base, borrowing alone gained 10.35%. The
updated combination won five of five at 32.83%, including 18.00%
on the one-field case. Keep the [controls, trials and failed
version](results/json-call-processing/discovery/README.md).
Use the complete schema-checked response at 1,785 bytes as
primary. Expect 30% on the response and 12% on one field.
Use one pair per group, five controls, at least four wins of
five, then eight wins of ten fresh pairs after swapping paths.
Require the larger of 2% or twice control variation. Check
the full suite, native, Wasm, original targets, caller harm
and repository CI under material-v1 against d04264b5 and
31fdaf43. Verify the tree and refresh after a successful merge.

### December 12. Clean main after [#218](https://github.com/getworkloop/coworker-protocol/pull/218)

[Verified comparison and fresh measurements](results/json-call-processing/README.md)
cover 305 checked samples after rebuilding ca404a11 on
the reference M4 Max. The root tree matched 6dfd2e5b. The
full correctness run passed in 88.92 s. The exact
verified suite supplied the comparison for the other workloads.
No project target was lost. All 65 parity cases and CI passed.

The five-sample median of the full 1,785-byte response with schema
went from 242.042 to 170.744 ms, a reduction of 71.298 ms.
The plain response took 169.697 ms and the notification
took 7.377 ms. The original nine target count is 5 of 9.

From 13:46:08 through 19:47:02 Eastern, 6.02 hours elapsed.
The total reduction from 2128b04e is 2297.745 ms, or
382.0 ms saved per elapsed hour. Individual gains do not add
linearly. Only clean main measurements count toward this rate.


The empty array took 10.4% longer in the first fresh sample.
Four other scaling cases were more than 10% faster. All
44 scaling cases stayed within 7.67% in ten matched pairs.
The one-argument captured closure cost 7 ns more per call in
the suite recheck against #217 and 6.5 ns more against #213.
Keep watching it as later changes affect call handling.

## December 12. Enter known targets with less repeated inspection

On directproof2 the full replay entered dispatch of literal
operators in 300 of 1,474 samples. The entry points into
applications, their first action, the run loop and the
preparation of the next operand remain visible on the stack.
Try a general reduction of repeated dispatch by predecoding
safe straight-line runs at live call sites or combining
adjacent dispatch decisions. Preserve mutations, observable
calls, errors, continuations, edits and cache contents.
Use a VM compiler worker. Start on 07ff4846 plus directproof2
and the fused1 preview. Expect 20% improvement on one field
and the full response on the Studio. Use five A/A pairs and
five A/B pairs on the complete checked response, four wins
and the larger of twice variation or 10%. Record diagnostics
under monomorphic1. Apply full acceptance on merged main.

## December 12. Reduce work to tear down discarded values

In the directproof2 trace 215 of 1,474 samples were spent
directly in Value drop glue. Borrowed expression inspection
and continuation chain changes already target part of it.
Look beyond those at ephemeral frames, ordinary list and
argument recycling, and transient call operands. Test a
narrow general change retaining exact identity and drop
semantics at any possible observation boundary. Do not use
unsafe code or hold user data across arbitrary invocations.
Start on 07ff4846 plus directproof2 and fused1. Target a
further 12% on one field and the complete response. Measure
the full checked response on the Studio with five A/A pairs
and five A/B pairs. Require at least four wins with 10% or
twice variation, whichever is greater. The data worker owns
this patch. Retain results as allocfuture1 and verify any
winner independently from merged main.

## December 12. Measure lighter compiled future scopes

Profile samples on joined1 placed 90 of 1,481 samples in
hashing and 79 in insertions, across the VM. Inspect scope
construction for argument, typed, operator and branch futures.
Use fresh state and share only immutable names and empty
layouts. Compare to fused1 on the M2 Max on top of directproof2
from 07ff4846. If fused1 does not advance, compare separately
on directproof2. Aim for 15% on the complete checked response
and 10% on the one-field case. Use five control pairs, then
five alternating pairs on the checked response. Require four
wins and the greater of 10% or twice the control variation.
The compiler worker owns the patch. The coordinator will
collect actual counts before screening and retain results as
layout1. Rerun on clean main with full acceptance if selected.

## December 12. Compile a prefix of a public closure

The older whole-call register experiment gained only 0.12%.
It discarded a plan on the first unsupported operation. Trace4
recorded 3,137 declined library calls, 2,854 direct scope
entries and 25,777 handoffs. Measure the coverage of a
smaller resumable block on hot ordinary closure entries.
End the block at a transfer with the real Bel continuation.
Do not retain mutable data or skip cold dispatch. Preserve
stack observations, edits and exact effects on fallback.
Begin with the common 07ff4846, directproof2 and fused1 preview.
Use a high-effort compiler worker. Target a 20% reduction on
one field and at least 20% on the complete checked response.
Require five control pairs, then five alternating pairs and
four wins exceeding the greater of 10% and twice variation on
the complete checked response. Store M2 Max results under
resumable1 and independently verify on current main.

Use the updated bounded traversal and apply cell guards in
fusedc. Before compiling blocks, count eligible transitions
at actual entries on the checked workload. Drop the idea if
runs of eight steps could eliminate less than one quarter of
transitions. Use an instrumented build only for this screen.

## December 12. Reduce macro call setup for repeated expansions

The checked trace on joined1 still makes 1,457 public macro
calls and 2,854 fast scope entries. The direct scope route
accounts for some of the latter. Look for a more general way
to execute common macro applications or their first instruction
with less allocation and dispatch. Preserve each invocation,
fresh symbols and pairs, captured and global reads, effects,
live source and edits. Keep fallback before any observable
work. Aim for 20% on the response and 12% on one field.

Use a high-effort compiler worker on 8d4993c5 plus the measured
joined1 combination. Use the checked 1,785-byte response on
the M2 Max, with five control pairs then five alternating pairs.
Require at least four wins and the larger of 10% or twice the
control variation. Retain raw values and checks as expand1.
Start any acceptance run fresh on merged main on the M4 Max.

## December 12. Compile short private call sequences

On the joined1 replay, 119 of 1,481 samples reach apply_operator,
115 reach next_argument and 62 reach prepare_argument. Earlier
reductions to argument handoff alone missed the threshold.
Test a substantially broader change to the private compiler
or machine that executes those instructions with less copying,
dispatch and intermediate storage. Preserve live operands,
binding, exact recovery, source, reentrancy and effects.
Aim for 15% on the checked response and 10% on one field.

Use a high-effort compiler worker on 8d4993c5 plus the measured
joined1 combination. Use the checked 1,785-byte response on
the M2 Max, with five control pairs then five alternating pairs.
Require at least four wins and the larger of 10% or twice the
control variation. Retain raw values and checks as eager1.
Start any acceptance run fresh on merged main on the M4 Max.

## December 12. Observe private closure body writes across evaluators

Editing the body of the original private literal closure
in another evaluator can leave the reader using the old
compiled behavior. The same edit in the reading evaluator
takes effect. The reproducer predates #218. Address the root
cause independently of any speed improvement. Use the shared
body write test and nearby mutation tests. Ensure shared
syntax and ordinary data remain distinct.

The compiler correctness worker starts with the exact #218
preview 6dfd2e5b on d04264b5. Expect updated behavior in both
cases, with less than 5% change on the checked response and
one field. Run focused tests separately on the Studio and
five control and five alternating checked pairs there.
Keep evidence under editor1. Recheck on current main before
integrating. No gain claimed for a corrective change.

### December 12. Narrow the shared source guard

Editor1 disposition is pending the unrelated template control.
A shared revision covering every VM program could expire a
cached primitive target after a third evaluator edits its own
closure. Keep the original evidence under editor1.

The compiler correctness worker starts editor2 on the same
#218 preview 6dfd2e5b on d04264b5. Track writes to private
native source and check the VM fallback where it compiles
the same body. Preserve ordinary program and expansion cache
behavior. Check literal edits, a shared bootstrap conditional
and the unrelated template control. Expect less than 5% change
on the checked response and one field. Run focused checks,
five controls and five alternating pairs separately on the
Studio. Keep results under editor2 and recheck on current main
before integrating. No gain claimed for this correction.

### December 12. Invalidate only evaluators using the edited source

Editor2 passed 192 focused checks on the Studio. A separate
review found that an edit in an unrelated evaluator can
disable compiled reduce, warming a conditional that changes
the result of a later shared edit. Keep editor2 evidence and
test that sequence before considering the change.

The compiler correctness worker starts editor3 from the same
#218 preview 6dfd2e5b on d04264b5. Track each evaluator's
attached private source cells by weak identity. Expect shared
writes to retire plans in their owners while an unrelated
evaluator retains compiled reduce. Check escaped closures,
a shared source with multiple owners, the existing controls
and startup image round trips after a private body edit.
Expect less than 5% change on the checked response and one
field. Run focused checks, five controls and five alternating
pairs separately on the Studio. Keep results under editor3
and recheck on current main before integrating. No gain
claimed for this correction.

## December 12. Specialize the busiest private instructions

One replay on fusedc entered private closures 439,684 times.
That dwarfs the approximately 6,000 public closure entries
and 26,000 handoffs counted by the earlier observer. Locate
the busiest edges by instruction and closure on the exact
6dfd2e5b preview of d04264b5. Use a separate build and
discard its timing. Cover all nested machines during one
original call. Judge if combining VM instructions could cut
more than 20% of the private transitions. Keep real scopes,
continuations, source, live mutation and cache fills. Use a
high-effort VM worker. Aim for 25% on the full response and
12% on one field. Use the Studio for five controls and then
five alternating pairs, four wins at the larger of twice
variation or 10% on the complete response. Retain data as
traffic1 and repeat any winner on merged main.

### traffic1 counter result and proposed machine change

The 6dfd2e5b replay counted 1,538,394 steps, including 406,011
nested steps. The preview omitted the continuation chain on the
earlier build. Here 523,931 calls reached private closures and
361,056 took native plans. The one-field example took 24,303 steps.
There were 310,797 adjacent evaluations, 218,013 closure-to-closure
edges and 152,159 closure-to-return edges on the full input.
The raw counters are in trafficcounter1/thread-start.tsv and
trafficcounter1/one-field.tsv. Discard instrumented timings.

Try a tight dispatch loop for consecutive evaluations, current
compiled closure plans, descriptor calls and returns. Preserve
the guards for earlier actions, live resolution and depth on
every transfer. Keep the original slow paths on declines and
verify that a plan never runs twice. Reuse the traffic1 Studio
controls, threshold, primary and estimated savings above.

## December 12. Avoid repeated private expansion after unrelated work

The private VM on fusedc misses the expansion cache 37,692
times and the immediate cache 9,536 times in one checked
response. Measure what causes these misses, then try reducing
them for general private forms. Keep the original expansion
objects live, preserve all reads, edits and effects and stay
out of the way of public macros. Check cross-evaluator edits.
Try to save 25% on the response and 15% on one field. The
compiler worker starts at 6dfd2e5b on d04264b5. Measure five
control then five alternating pairs on the Studio. Require
four wins and at least the higher of 10% or twice control
variation on the complete response. Keep results under
expirations1 and use full M4 verification on merged main.

## December 12. Compile private case with projected keys

On 6dfd2e5b, 546 xdr writes accompanied 14,335 expired quote
sites, 8,222 expired conditionals and 664 expired fn sites.
Of 10,929 fresh fn forms the repeated private case path constructs
six for each of 1,166 calls. Its thunk builder and two recursive
helpers each ran 5,830 times. Extend the private case compiler to
pure field projections and arms whose computed operators cannot
mark source. Require warmed shared caches, original dependencies,
live argument selection, effects, scope and caller errors.

The compiler worker starts independently at 6dfd2e5b. Aim for
25% on the checked response and 15% on one field. Keep results
under expirations2. Use five Studio controls and five alternating
pairs on the checked response. Require four wins and the higher
of 10% or twice control variation. Measure the incremental gain
against expirations1 too. Verify any winner on refreshed main.

## December 12. Compare earlier call dispatch on clean #218

After merging ca404a11 the M4 Max sampled 371 of 1,387 ticks
in the machine loop directly. Another 116 involved symbolic
call prefixes. The Studio counted 218,013 direct compiled
or ordinary closure-to-closure transitions. Two related
versions attack this cost. The first threads VM transitions
and shortens literal dispatch. The second resolves an
eligible symbol operator before materializing its future.

No new candidate has passed the Studio screen since #218.
Use the idle M4 Max for an independent screen with identical
`no-pgo` builds on the merged revision. Use separate builds
for the original, traffic2 and expandc. The coordinator owns
the reference host. Require the focused checks first, then
five control pairs and five alternating pairs on the checked
response with four wins and the higher of 10% and twice the
measured variation. Target 20% for each and 12% on one field.
Rebuild for full optimized verification if either advances.
Never reuse discovery measurements for acceptance.

## December 12. Split execution by public operation on #218

In 1,387 samples, 371 landed in the machine loop itself, 332
included fast library dispatch and 324 reached the literal
dispatcher. The profile includes nested frames. Use a separate
observer replay and a diagnostic split of the public reader
to see which stages explain the remaining 170.7445 ms. Keep
the original full call as a control and confirm matching
results. The coordinator owns these M4 Max measurements
on ca404a11. No observed timings count for acceptance.

### December 12. Time object field processing

The public parser alone took 150.991 ms on the refreshed VM.
In a separate call, converting the already parsed value with
the original schema cost 17.896 ms. Check whether the two
passes over 61 fields explain a substantial part of the parser
time. Prepare the original seven field tables from actual nodes
and measure first and last field processing directly. Both
calls must produce all 61 keys in input order with the original
rows. Include mapping overhead separately. Retain the full
checked control. No diagnostic replaces an acceptance sample.

## December 12. Reuse a location in a repeated identity search

On the merged #218 VM the Studio observed 7,113 compiled
three-argument lookup calls. The first binding in applyprim
accounts for 6,743. Compare a weak location hint for repeated
identity searches on the same list. The nearest matching pair
wins even when keys repeat. Keep table mutations, shared writes,
cycles, dynamic scope, malformed tails, closure updates and
the separate primitive registry cache fully live. Never root
arbitrary data.

The data worker starts with ca404a11. Aim to remove 12% of
the complete response and 8% of one field. Use the original
checked response on the Studio for five A/A pairs followed
by five alternating A/B pairs. Require four wins and at least
10% or twice variation. Keep data as hint1. Recheck on the
reference machine after refresh if selected.

## December 12. Eliminate rest arguments consumed by a bounded fold

In the checked response on the 6dfd2e5b Studio preview the
private VM built 17,414 variadic argument lists that went
straight to a two-argument right fold. Of these, 15,187 had
two elements. Earlier prepared folds cost 462 ns for two
elements in isolation, excluding wrapper overhead. Try
compiling a single rest formal used only in a direct
reduction with a primitive pair constructor. Require the
same live proof as the bounded fold. Keep the existing
arity bound and reuse the actual last element as the tail.
Test rebinding, shared syntax edits, fresh identities, deep
values and incomplete lists. No public function lookup or
host shortcut.

The coordinator will start with the 6dfd2e5b preview of
d04264b5. On the Studio use five control pairs and five
alternating pairs on the original checked response. Require
four wins and 10% or twice variation, whichever is greater.
Expect 12% on the full case and 8% on one field. Keep the
results as splicefold1. Repeat on the reference machine
after a fresh main build if selected.

A source check of splicefold1 found that the fallback build
without a compiler has no generated fold to compare against.
Generate this new lowering together with its dependency in
splicefold2. Keep the same trial design. No timing of the
first version.

The second trial passed 190 checks. One new test supplied two
arguments to a unary primitive and incorrectly expected nil.
Retain the error check and add a live binary replacement in
splicefold3. The foreign edit and identity assertions passed.
Keep the original limits and run a fresh test on the M4 Max
when it is free of acceptance work.

### December 12. Check the receiver of an escaped private call

Both native builds return nil after replacing the pair
constructor with identity, including the untouched ca404a11.
The constructor is also used in the expander. Replacing the
fold itself with a closure returning the first operand gives
that operand on both builds. Test both cases.

Review of the plan found that a changed wrapper can escape
to a newly created evaluator. Its local compiler revision can
coincide with that of the old plan. Require the original
receiving binding in addition to ordinary live checks. Rerun
the earlier arity and edit cases as well as the fresh peer
case in splicefold4. Keep the same five controls, five pairs,
threshold and primary on the M4 Max. No prior failed version
is eligible to advance.

## December 12. Recheck the lookup and rest fold

On the new main the two earlier call-dispatch attempts
improved the checked response by only 0.62% and 0.36%.
The Studio is checking a change to private case selection.
Use the free M4 Max for a fresh `no-pgo` discovery cohort
of hint1 and splicefold3 at ca404a11, with their previously
declared checks, controls, targets and thresholds. Use a
new baseline built alongside each candidate in this cohort.
Keep all local sample sets separate from Studio timing.

## December 12. Measure the cost of private expansion as a group

On the ca404a11 runtime, faster cold preparation saved 3.25%
and projecting a private case key saved 5.67% in separate
comparisons. Each won five pairs and missed its floor. Do
the two affect distinct work? Compare the two changes on
the Studio as both27. Include a third reduction in argument
materialization in group27 only if the corrected rest fold
passes focused checks. The coordinator will measure both
on the unchanged #218 preview reattach1. Compare both27
directly to each part and group27 to both27 and to the
standalone fold. Do not count a winner unless the whole
improves the full response by the greater of 10% and twice
variation, with four of five wins after five controls.
Inspect the individual contributions and the smaller
cases before selecting a candidate. Aim for 12% on the
response and 10% on one field. Retain the originals.

## December 12. Check a primitive rebind on both call paths

In splicefold2 the final assertion expected a unary primitive
to accept two arguments. The actual error was correct. The
next edit kept that error and tried the binary identity
predicate. A second failure now shows the return differs from
the predicted truth symbol. It is a rebinding of the private
pair constructor, also used inside the expander of the
conditional in the original reduce. Run a direct diagnostic
on ca404a11, then verify each output on the same code with
the new fold plan installed. Also test substituting the fold
itself without editing the private primitive. No timings
of a failed arm can qualify. Keep the original test logs.

## December 12. Compile the guarded case and rest reduction

The two cold expansion changes together saved 6.99% on the
response, only another 1.82% over the projected case form
alone. Drop the unrelated cold descriptor change. Compare
the guarded projections and bounded rest fold separately and
together after fixing receiver validation. Use the same M4
Max `no-pgo` builds on ca404a11. Require at least 10% or
twice variation and four wins on the complete response in
five alternating pairs after five controls. Aim for 14% on
the original response and 10% on one field. The coordinator
will record this as fold218, including direct comparisons to
each part before integration. Repeat the survivors with
independent clean acceptance.

## December 12. Compile a repeated local update in a public traversal

On ca404a11 the seven object field tables consumed 32.553 ms
out of 168.230 ms for a full checked control. That includes
14.497 ms for the first-field pass. There are 122 callbacks
and up to 244 scalar writes in the two passes. Processing
them by compiling individual assignments was ineffective.
Try compiling the traversal of a proper list with a guarded
conditional and one or more local updates. Support ordinary
programs. Keep original pairs and preserve each result,
observability, errors, callbacks, dynamic scope, live writes,
continuations and dependencies. Decline before visible work
when any assumption fails. Do not move field handling into
the host.

Use a high-effort compiler worker on the merged ca404a11 tree.
Aim to save 15% of the checked response and 10% on one field.
On the Studio take five control pairs, then five alternating
pairs on the checked response. Require four wins and 10% or
twice variation. Check unrelated list programs, errors and
shared edits. Store the results as each1. Recheck on the M4
Max on current main before acceptance.

## December 12. Delay a public argument frame until it can escape

The merged equivalent Studio tree executes 9,831 compiled
argument continuations and 19,389 marker instructions in
the full replay. The M4 Max sampled 371 of 1,387 ticks in
the step loop with 260 samples directly in pair release and
the allocator. Earlier short instruction threading had little
effect. Instead, avoid constructing an argument future at
all when execution can finish the operand in the same VM
activation. Use general lowering for nested, value-producing
calls. If execution can expose the frame, retain the original
scope, stack, already-resolved callable, completed operands
and live source, exactly once. Never replay an effect.

Start with ca404a11 and a high-effort VM worker. Try to save
25% on the full replay and 15% on one field. Use the full
checked response on the M2 Max for five A/A and five A/B
pairs. Require four wins above the greater of twice measured
variation and 10%. Retain samples under delay1. Use the usual
fresh main and M4 Max verification before acceptance.

### December 12. Check effects of a repeated lexical write

The initial map change won five pairs with 15.53% on the
Studio. A reviewer observed that a different evaluator could
warm a shared closure while retaining another definition of
a primitive. A coalesced write can change the revision checked
on the next call. On the M4 Max compare ca404a11 to the trial
directly with a shared warmed closure. Vary the number of
visited and skipped rows. Check the control first. Retain
the results and reject any change in behavior. Repeat the
full discovery screen after any correction to the candidate.
The coordinator owns the check under order218.

### December 12. Measure the cost of the numeric suffix again

At ca404a11 the prepared parser accounts for about 151 ms out
of 171 ms for the complete checked response. Use five checks per
size in the earlier numeric suffix document with the merged
native binary. This varies the trailer behind the same ten
digits, including all three suffix lengths from the full
response. Use this diagnostic for attribution only. Expect
three such numbers to account for at least 20 ms if this is
still a major bottleneck. Keep the original target unchanged.

### December 12. Split out the cost of a ten-digit integer

The three suffix lengths from the full call took about 10.5 ms
each on ca404a11. Removing each suffix saved only about 1.1 ms.
Time the public number-end scan, digit selection, exponent split,
integer construction and full value separately on the same ten
digits. Keep the original result checks and take five samples
on the reference machine. These calls overlap and are only
diagnostics. Use them to select a reusable optimization if
one part explains more than a quarter of the total.

### December 12. Preserve each successful assignment

A warmed literal returned a different result in three cases
when two writes became one. Reject each1 and the same runtime
with expanded tests (each2). Keep each update in order during
proof, then perform exactly those writes on success. Check
both peer revisions. Run each3 on the M4 Max against a fresh
ca404a11 `no-pgo` build. Require the same four wins at the
greater of 10% and twice variation after five controls on the
complete checked response. Use a separate verification for
any acceptance. Compare full and smaller examples. Retain
the failed probe for both earlier builds.

## December 12. Verify ordered local updates in a traversal

[Measurements, controls and rejected approaches](results/json-local-traversal/discovery/README.md)
cover a new set of trials after #218. The caller trace led
to a focused change for ordinary list traversal. The original
trial changed the number of observable writes. Discard it
and keep the corrected traversal separate from the other
VM changes. Neither cold expansion, dispatch nor private
closure tracking passed its own speed screen. In particular
the private source consistency fix remains a separate issue.

Use ca404a11 as the moving baseline and 31fdaf4 as the
cumulative comparison. Keep the 1,785-byte response with
its schema as primary. The exact candidate needs optimized
builds, four wins in five screening pairs and eight wins in
ten new pairs after swapping locations. Require the greater
of 2% and twice variation, all existing correctness checks,
parity, caller checks and repository CI. Rebuild main after
merging before counting any saving toward a checkpoint.

## December 12. Compile through the calls made by a complete decode

The coordinator pinned merged #220, 88ef48746a49c5f5963466d7daa7fadf50b230a0,
on the M2 Max Studio with Rust 1.100.0. This revision changes build
preparation. Start a new PGO baseline and retain the Studio's clean #213
as the second regression reference. Use the 1,785-byte fixture with LF
(SHA-256 5f4227f0aecfd49e4834aaf98369b1d715f4d0d57e03122c110052c384b0374c)
and the full public schema call, codex-thread-start-decode. Check the
schema-free call and all nine original decode cases separately.

In a fresh Studio diagnostic on #219, the public call took 148.483 ms
and the plain control 148.551 ms. Parsing alone took 129.144 ms, the
prepared conversion 18.801 ms, and the last-fields rule 7.998 ms across
all seven tables. These measurements overlap. The prior 153.571 ms Studio
series and 141.649 ms M4 series remain separate. On #220 two focused tests
reproduced the ordered while discrepancy and stale private literal behavior
after a peer edit. Correct these cases and measure corrections separately.
Keep the original probes, compare the ordered control at all exit points
and never trade observable behavior for a lower dispatch count.

The coordinator owns the experiment log, serial Studio queue, acceptance
and merge decisions. The following workers use isolated branches from #220.
Store discovery evidence by name and attempt. Keep a focused regression
test for each fix and keep controls separate from each candidate.

- **Compiler, procedures.** Port the guarded closed-procedure experiment,
  preserving each ordered cursor write with a separate correction and test.
  Cross tail calls while preserving real continuations at non-tail calls.
  Check 455 expansion histories and 100 public exits, warm peer edits, late
  errors and final primitive resolution. Expect the ordered correction
  alone within 5% either way. Aim for 15–25% on the full response and
  5–15% on one field. Keep the unsafe outer procedure out.
- **Traversal, predicates.** Measure scoped recursive predicate scans
  separately. Compile the prefix of a single-write loop only where the
  last assignment and exit remain in Bel. Compare that addition separately
  and with the procedure change. Expect 8–15% on the full response and
  little change on a single field. Check the three ten-digit numbers,
  proper and improper suffixes, early and late exits, rebinding,
  callbacks, mutation and result identity.
- **Dispatch, source ownership.** Isolate the private body edit fix. Retire
  affected compiled and fallback programs while preserving unrelated owners,
  escaped calls and startup images. Expect less than 5% change either way
  on the complete call and one field. Then pursue independent reductions
  in repeated dispatch with a new hypothesis before editing.

All speed trials use five A/A controls, then five alternating pairs on
the Studio, aiming at the greater of 10% and twice control variation with
at least four wins for discovery. Measure compatible parts, their union
and marginal effects on one base. For acceptance use fresh native PGO
builds, a group size of one for the full call, the runner's noise-adjusted
floor of at least 2%, four of five wins and eight of ten fresh wins after
swapping paths. Require full correctness, all workload and caller checks,
native and Wasm parity and CI against the exact revision before merging.
Refresh merged main before choosing the next experiment. Four merges
have landed since the review at #215, including the build tools in #220.

### December 12. Lower a guarded loop body once per call

A checked #220 counter build recorded 1,223,476 VM steps, 907,448
pair constructions and 62,613 form visits in the fold. The 89 matched
cursor loops made 1,348 scope copies. The compact-number guard visited
the original input 631,867 times and cursor disjointness visited it
79,809 times. Counts describe executed work, not elapsed time.

The compiler worker will isolate indexed loop slots on the guarded
procedure patch on #220. Lower the test, subject and sequential updates
once, including the selected helper calls. Preserve public fallback,
callback checks, argument order, alias identity, the expansion histories
and terminal resolution. Compare to the identical procedure control and
the full base on the Studio. Aim for 10–15% on the complete response
and 2–5% on one field, and count remaining dispatch and pair creation.
Apply the same five-control, five-pair discovery and full acceptance
requirements. Do not hold a verified procedure improvement for this trial.

### December 12. Host handoff and controls at #220

The M4 Max returned to AC power. Its clean #220 checkout passed the
runner's compatibility checks against its own frozen #213 suite, native
binary, inputs and pinned Rust 1.100.0 environment. Refresh the M4 from
scratch after the last local tests finish. Reserve it for acceptance.
Keep the Studio for independent discovery. Its own #220 reference finished
at 151.408 ms (150.977–152.687) with schema and 150.645 ms
(150.447–151.642) plain. Do not pool the two machines.

With compilation disabled, all four ordered-write controls and four
private-owner controls agreed with direct evaluation. The first guarded
procedure draft passed the historical inventories but missed lookup sites
after a write, first in a cold helper and then in mixed nested operands.
Reject those drafts. Make either condition force ordinary dispatch until
a subsequent write. The revised procedure matched the original
455 histories, 100 exits, 64 additional terminal records and 91
supplemental post-write checks. Retain regressions for both misses.
The independent scan and prefix combination also matched those controls
and 90 additional split checks. The first private source guard missed the
branch handler. Include the handler in the revised dependency check and
test reattachment after an edit.

Two follow-ups use the same clean #220 Studio baseline, screening rule,
complete checked call and one-field control as above.

- **Traversal.** Carry a conservative proof for character spines that
  exceed the bounded compact search. Invalidate across peers on any
  covered write and fall back for uncertainty. Test shared tails, cycles,
  limits and ordinary compact arithmetic. Aim to remove 70% of compact
  input visits, save 3% on the response and keep the one-field control
  within 2%. A narrow win would need a demonstrated enabling use.
- **Dispatch.** Compile an already-warm sequence across ordinary primitive
  operand evaluation, binding, dispatch and return. Use existing certified
  dependencies and preserve cold expansion, stack and continuation
  behavior. Decline before effects. Aim to remove 100,000 VM steps and
  save 10% on the response, 3–10% on a single field. Keep this separate
  from the private-source correction. Do not add host implementations of
  specific Bel procedures.

### December 12. First discovery decisions at #220

The clean M4 Max reference completed all 130 cases. Correctness took
84.59 seconds. The full call was 135.784 ms (133.209–137.021), plain
138.080 ms (134.359–141.978), one field 2.453 ms and notification
6.021 ms. No new target misses versus #213 or #219. Repeat the lookup
and sort signals on their original documents.

On the Studio the ordered correction alone changed the full call
by −0.17% in paired gain (−0.355 ms, two wins). The initial procedure
with that correction gained 9.11% (19.130 ms), and adding both
traversals to the procedure gained 17.42% (33.239 ms) against it.
The combination gained 24.32% (51.036 ms) against #220. Each of those
three trials won five pairs. **Reject that procedure and combination.**
A later control showed three differences among 121 post-write histories
when a peer changed a warmed helper from car to cdr. Results and write
counts alone missed all three. Bypassing ordinary preparation can both
skip a pending invalidation and fail to mark a newly reached body.
Keep this out until both behaviors match, then restart measurement.

The independent predicate scan with the ordered correction gained
10.45% and the single-update prefix with the same correction gained
6.63%, both five wins. The prefix leaves the terminal write, its
continuation and the exit test on the ordinary path. Test the combination
separately. The Studio changed absolute speed between cohorts. Use
within-pair changes and each cohort's own noise controls.

The private edit tests also exposed a parameter alias in a restored
image. A separate escaped closure returned nil in a receiver where id
had been rebound to join or was absent. The reference returned a pair
or an unbound error respectively. Equal numeric revisions did not
identify the owning evaluator. Test attachment identity, shared writes,
unrelated evaluators, reattachment and the whole primitive group.
The broader warm dispatch trial changed 32 of 64 terminal outcomes
when combined with group invalidation. Reject that version and isolate
the extra dependency.

Prioritize the live-edit corrections and independently verified traversal
work. On the Studio measure the corrected attachment alone, both
corrections, and the two traversals with both corrections. Use the same
five-control rule, then fresh M4 verification of the exact candidate.
Expect at least 10% on the full call and within 5% on one field. Keep
the caller, live-source and terminal histories as checks.

### December 12. Separate owners from revision numbers

The three baseline slowdowns did not persist. On the M4, ten fresh
reversed-path pairs put sort by length at −2.317% (−41.5 ns) and first
lookup by id at +2.655% (+21 ns) versus #213. Last lookup with the
default predicate was +2.192% (+21 ns) versus #219. No sibling exceeded
10% on repeat. The [raw comparisons](results/json-architecture-220/m4-main-220)
include every case in those documents.

The traversals together gained 15.52% (32.363 ms) on #220, 5.28%
(9.834 ms) over predicate scan and 9.48% (18.598 ms) over the prefix.
All three comparisons won five pairs. A plan tied to a single attachment
group fixed foreign calls but also excluded a still-valid image handler
after clean reattachment. Stop that version before timing. Keep a stable
owner identity across reattachment and check both the retained source
revision and receiving evaluator's dependencies. On the combined source
tree `04f161cb`, a separate diagnostic export matched the 455 site,
100 exit, 64 terminal, 91 post-write and 121 cold records, including
results and write counts where recorded. All 17 supplemental observations
passed, with both engines checked on the 12 short histories. The
interpreted order and literal controls were also exercised separately.

### December 12. Follow-ups against the corrected traversal sources

Use Studio `no-pgo` builds against the same #220 base, then repeat
eligible comparisons on the refreshed main after a merge. Keep the
earlier full and small estimates, five A/A controls and five alternating
pairs. Treat each subsequent step as an independent delta.

- The compiler worker moved the guarded activation to the ordinary miss
  paths. Require existing source watches on nested non-library helpers.
  Repeat the procedure and indexed slot comparisons separately. Then
  permit a guarded prefix to tail-call a selected helper only if a real
  later assignment expires the skipped dispatch. At most 61 observed
  callers look eligible. Aim for another 2–6% on the full response,
  1–4% on one field, and within 1% on the short string.
- The traversal worker cut compact input visits from 631,867 to 193,019
  in an untimed check. Measure this near miss in isolation. A second
  suffix proof saved just 21 more visits and missed its 85% goal.
  Retire it. Instead lower live lookup and projection after normal
  binding using the existing guarded key-only helper. Aim for 18% on
  prepared conversion, 2–4% overall and no one-field regression. Check
  nil defaults, typed calls, error timing, original row identity and
  virtual tables.
- The dispatch worker will measure the repaired independent primitive
  continuation. The first version saved 70,775 steps before it failed
  combined history checks. A broader compiler-emitted transfer across
  ordinary evaluator calls, argument frames and binding returns could
  remove 85,000–110,000 steps and 45,000–65,000 pairs. Aim for 12%
  overall and 10% on one field. Retain the actual machine wherever a
  continuation, source frame, scheduler or observable effect needs it.

### December 12. Select the traversal and ownership batch

The earlier owner check passed the short tests but failed the existing
alternate-image test for a list constructor whose source aliases the globe.
A compiler-generated caller can inline list construction. Decline the
group when the list or append body lacks protection. Keep the existing
assertion about excluded data. The corrected build passed 11 compiler
tests and reported 573 Rust tests passing. Interleaved byte output in
that broader run prevented the runner from reading it as UTF-8. Keep the
raw run as diagnostic only. A separate runner invocation accepted all
471 evaluator tests. The final scratch export repeated the historical
and 17 supplemental checks successfully.

Advance runtime tree `081240e47a420dbd304c3a5584004f4c1cdff533`.
The private owner fix gained 0.24% (0.493 ms, three wins) and both
corrections together gained 0.63% (1.324 ms, five wins). The full
batch gained 15.87% (33.117 ms, five wins) against main and 15.25%
(31.623 ms, five wins) against the two corrections. Adding the owner
fix to the two traversals measured +0.25% (0.447 ms, three wins).
See the [builds and pairs](results/json-architecture-220/README.md).
Verify the complete commit with both M4 references and repository CI.
Do not count these Studio probes toward a checkpoint.

For follow-ups the compiler worker will try indexed calls and returns
across mutually recursive groups. Aim for at least 100 internal transfers,
8–20% on the full response, and no loss on one field. Preserve actual
futures and lexical cells at observable boundaries. The traversal worker
will investigate repeated conversion callbacks and child projections.
The isolated initializer trial reached 263 sites but saved only 2,766
of 1,057,165 machine steps. Target 75–85% fewer steps in conversion,
11–13% on the complete response and 3–6% on one field. Match histories
before timing. Rebase survivors and remeasure on refreshed main.

### December 12. First M4 run and quote handler investigation

On #220 the first M4 draft f8ff8378 used one pair per group for the
full response. It cleared the 10.87% floor in screening (13.19%,
18.068 ms, 5/5) and confirmation (14.10%, 19.518 ms, 10/10). The
plain control gained 15.55%. All 130 workloads retained their
attained targets. Correctness took 86.32 seconds. CI and 14 extra
three-way comparisons passed. Ten fresh pairs of each triggered
document brought the five scaling signals below 10%.

Three small lookup signals needed caller review under material-v1.
Against #220, the last row lookup added 83 ns (+12.86%) and the
prepared scope miss 2 ns (+28.57%). Against #213 the first row added
146 ns (+20.13%). In the 8,000-call stress loop, the last row added
0.5 ns per call and the first row saved 53.5 ns against their respective
references. The scope miss added 2 ns again, +29.17% or 16 µs over the
loop with nine slower pairs. A caller testing that result added 5.39%
and the loaded sequential write caller added 2.26%. The project owner
accepted the small synthetic lookup cost given the complete workload
gain. Keep the signal and the separate caller checks. Do not assume
8,000 extra lookups per decode. Keep both 21-case repeats and the first
report under arch220-verify1.

Hold the draft for an independently reproduced correctness failure.
On both #220 and f8ff8378 a peer changed the quote registry entry,
an earlier link or the handler body. The public call (car '(x)) and
two lower entry points still returned x in all nine cases. The
interpreter, local edit and ordinary operand path observed each edit.
The dispatch worker will protect the first matching quote handler and
its lookup dependencies across evaluators. Check the same 48 outcomes
with and without compilation, including unrelated writes. Check
reattachment and preserve the non-native path for uncertain plans.
Measure the isolated correction and the complete batch on the Studio.
Expect neutral cost on short inputs and at least 10% on the full
response from the complete batch. Repeat M4 acceptance and CI on the
corrected commit, including prior regression prechecks.

### December 12. Refuse stale public plans on reattachment

A bounded form proof passed 48 checks and all retained histories on
an untimed export. Reattaching after a peer replaced the quote handler
still let an old public plan run. Two Studio builds passed their first
checks. Stop before timing them. Require both handlers at attachment,
validate the shape before walking syntax, and record each link and key
through the first match. The corrected patch passed all 48 probes and
eight focused tests including both attachment orders. See the
[raw comparisons](results/json-architecture-220/README.md).
Keep the original full primary and group size. Recheck the previously
flagged measurements against both M4 references. Do not carry forward
the first draft's CI or acceptance.

Separately the procedure, indexing and cross-call prefix experiment
gained 13.91% against the earlier draft on the Studio. The primitive
and evaluator transfers together gained only 2.28%. Defer that pair
and pursue fewer allocations across nested calls. Repeat the larger
experiments against the next clean merged tree before selection.

### December 12. Verify the live cursor and form changes in #221

The [final M4 candidate](results/json-procedures-221/verified-221/summary.json)
fd6f7c5e won 5/5 screening pairs and 10/10 fresh confirmation pairs
against 88ef4874. The 6.93% floor, group size one, alternating order
and path swap gave a confirmed 14.04% improvement, 19.594 ms on
the schema response. Plain gained 12.58%. The notification took
1.55% longer. All 130 cases retained their target status against
current main. The correctness run took 85.65 s. Native, Wasm and
[CI](https://github.com/getworkloop/coworker-protocol/pull/221) passed.

The material-v1 repeat found an extra 3 ns on the prepared scope miss
against #220 (+50%) and 208.5 ns on the first id row against #213
(+27.08%). The direct 8,000-miss stress added 24 µs against #220.
Keep its aggregate flag and the owner's acceptance of this synthetic
tradeoff. The populated closure comparing the result added 8 µs
(+0.65%) across 8,000 calls, 32 µs (+2.71%) against #213. The public
first id replay saved 60.5 ns per call against #213. No new target
misses or material caller regressions. Retain the
[21-case replays](results/json-procedures-221/verified-221/callers)
for both references, including all prior flags and slower controls.

The clean merged revision 9dbe072e has the same tree as the verified
head, aaf1ffd9fd4e540e1c3bf84ee99989112d7c64ec. Reuse the full
suite with SHA-256
`13b66cdda8932e977ff99580deb1300af1176a18eebcfc75ccf8a2ac68ee98b1`.
Request independent review of #217 through #221 at this boundary.
A separate long character scan lost all five Studio pairs and added
3.35% on the response despite removing visits. Drop it. The procedure
experiment on the guarded draft gained 15.60% on the response but
added 4.86% on prepared node conversion. Recheck both on clean main.

### December 12. Compile across a guarded writing call

Start all three tracks at 9dbe072e. Use the Studio's separate clean
`no-pgo` build for serial discovery. The coordinator owns acceptance
on the M4 Max with #213 still frozen. The complete public schema
response with its LF and checked result decides each trial. Include
the plain control, all nine original cases and the phase probes.
Expect 10–15% from replacing repeated evaluator transitions across
a closed procedure, 5% on one field and little change on true.
Measure the procedure alone, inline helpers with indexed slots,
then cross a caller ending in a writing child. Compare the parts
with one another as well as against clean main.

The compiler owner will also check whether recursive procedures can
suspend and resume an ordinary continuation. The traversal owner
will test immediate projections across children. Expect at least 10%
overall if the new plan removes most conversion visits. The dispatch
owner will count which admitted templates can use registers without
materializing intermediate frames. Measure eligibility before timing.
Require live shadowing, observed expansion and write order, fresh
storage, private source changes, foreign evaluator edits, dynamic
conditions, continuation returns and rollback of declined plans.
Repeat the exact affected histories with a control under identical
conditions. Keep unsupported calls on the original evaluator.

### December 12. Separate projection from recursive continuation work

The independent review confirmed the #221 evidence and recommended
measuring the writing procedure steps separately, reducing allocation
across nested calls and holding off on isolated stack lookups. Its
request for the #219 record is covered by the earlier certified
artifacts under [prior-219](results/json-procedures-221/prior-219).

On the exact compiler stack, a register trial for already admitted
templates removed only 1,492 of 968,925 evaluator steps and no pairs.
Drop this route and study the remaining recursive call and return
work. Test two independent extensions on the Studio. Use through as
the direct control and #221 for the combined projection comparison.
A callback projecting a fresh row can stay in slots while its
caller retains the traversal. With 92,170 fewer evaluator steps in a
diagnostic run, expect roughly 10% on the full response, most from
node conversion. Require live captures and source changes between
children. Keep the last callback on the ordinary path on any failed
proof. The other trial defers allocation of suspended frames in a
recursive group. Expect less than 10% from the current coverage.
Only advance it if it saves substantial time over the through control
or demonstrates an important enabling capability. Preserve executed
fallback and distinguish timeouts from matching results.

### December 12. Advance the writing procedure alone

On the Studio the procedure gained 10.51%, procedure with indexed
cursor 13.89%, and the three steps together 14.60% or 25.708 ms.
All five pairs improved in each comparison. Direct incremental gains
were 3.98% and 1.32%. A terminal child must actually write before its
caller can elide dispatch. Retain this capability in the batch.
See [all measurements](results/json-procedures-221/README.md).
Retain the smaller conversion and Boolean regressions for M4 checks.
The projection extension passed 17 histories and the ordered probes
but missed three lookup sites in nine new callback cases. A peer edit
then changed the next result to an error. Exclude it. The procedure
batch matched all 18 controls. Keep recursive frame work separate
until the group is useful on real inputs.

Run fresh native PGO and Wasm verification against #221 and fixed
#213, with an A/A floor of at least 2%, one pair per group,
alternating order and swapped executable locations at confirmation.
Expect 10% or more on the full checked response. Keep the original
fixture and controls unchanged. Check aliases, private definitions,
late decline, terminal writes, dynamic state and expansion effects.

### December 12. Do not speculate on a very short input

Reject 5f2e7d1b for material regressions against #221. Confirmation
on the M4 gained 15.57%, 18.125 ms and ten of ten pairs, with medians
of 116.395 and 98.428 ms. All 115 prior targets, 87.20 s correctness
and required CI passed. The ten-pair repeats for empty strings added
90.354 µs on decode (+13.51%), 105.229 µs with schema (+10.37%) and
77.109 µs on the reader (+32.64%). Frozen #213 flagged four small
lookups or VM calls below 500 ns added. Keep the
[failed measurements](results/json-procedures-221/first-through/report.md)
as recorded. No checkpoint claim.

A cursor that executes no turns must decline if the ordinary exit
could leave live dispatch state. The fresh procedure can spend more
on constructing this plan than on the short call, and then still
retry in the evaluator. Before preparing a unary procedure, leave a
short character list of at most two elements to the ordinary path.
Read a bounded prefix only. Test short, longer, improper and cyclic
arguments, unrelated calls and the exact cold resolution case. The
coordinator will recheck all flagged documents on the M4 before
confirmation, still against #221 and frozen #213. Expect the original
full-response gain of at least 10% and no repeatable empty-input loss.
Keep dynamic scope, source watches, the exit test and write order.

### December 12. Preserve first use of a public helper

The short-input patch passed all 46 focused Studio tests. Stop
before timing it alone. A new M4 cold call experiment exposed another
problem in the first procedure revision. In five histories an ordinary
first call prepared a helper, then a caller assigned a local and a
later call used the existing template. Skipping the first preparation
left three extra primitive resolutions on the later call. Results
agreed but a subsequent edit can make this difference visible.

The compiler worker will require an existing public template with
the same live syntax, revision and dependencies before crossing into
a user helper. Preserve a cold decline and a warm hit, suffix identity
and the original resolution history. Check repeated calls, edits and
aliases on the M4. Compare the repaired batch on the Studio against
#221 in isolation. Expect at least 10% on the full response. Rerun M4
verification including the earlier failure cases, with the same
screen, confirmation, full suite, frozen reference and CI checks.

### December 12. Merge the guarded procedures and measure again

[PR #222](https://github.com/getworkloop/coworker-protocol/pull/222)
merged as 305a843f with tree 5def5186, identical to the approved
a20927c7. The new helper check matched the control in 94 histories.
All three short cases cleared ten-pair repeats on the M4. The full
response passed the 5.30% floor with 16.70% in screening and 16.16%
in confirmation, ten of ten wins and 18.850 ms saved per decode.
The public notification gained 12.87%. All 115 targets were retained.
The full correctness run took 88.52 s (+3.35%). A 104.5 ns first-row
lookup loss against #213 did not persist over 8,000 public calls.
All 21 caller replays cleared both references. CI, native and Wasm
passed including the complete checked Wasm response.

Reuse the matching suite and rebuild clean merged main. The new
five-sample M4 median is 100.706167 ms (98.554084–101.388667) with
the schema and 97.344 ms plain. The 100 ms checkpoint remains open.
A separate checked profile of 41 calls gave the dispatch loop 361
of 1,419 exclusive samples. Three allocation and release functions
had 253 more. These include the whole call, without counting child
time again. [Measurements and probes](results/json-callbacks-222/README.md).

### December 12. Keep callback projections and reversal in compiled code

The traversal worker will test the repaired expression-only callback
and a separately removable linear compilation of recursive right
insertion. Keep identity of input elements and output tails, fresh
containers, dynamic state, observer entry and the original cold
branch. Verify pending work, aliases, cross-evaluator edits and errors.
Remove 52,280 temporary pairs on the full input in an untimed check.
The callback should chiefly help the traversal of a prepared value.
A previous Studio trial showed a strong conversion change but missed
its noise-adjusted floor on the full response. Repeat both individual
changes and their combination against clean #222. Expect ≥10% from
the combination on the full response, with little change on one field.

The compiler worker will test a stack of shared slots across nested
operands with suspended calls. The dispatch worker will check general
unary projections and private conditional expansion. Use the original
schema-checked public full response as primary, normal-build Studio
discovery only, and one coordinator-owned M4 PGO acceptance queue.
Retain all controls, the frozen #213 baseline and the previous rules
for preflight, noise, confirmation, rechecks, parity and CI.

The combined runtime saved 19.6665 ms (13.14%) on the Studio,
five wins in five pairs. Callbacks alone gained 11.73% and reversal
alone 2.35%. Reversal also gained 2.45% on top of callbacks.
Both were positive in all five direct pairs. The 601 matched
records, 48 examples and 180 additional histories passed. Retain
both changes. Add the last three direct tests. Require ≥10% expected
gain on the full checked response. Screen against a calibrated floor
of at least 2%, four of five wins and eight of ten fresh pairs with
swapped paths, group size one. Recheck all 130 cases and prior targets
against current and frozen references. Compare real callers, effects,
errors, suffix identity and rebound readers in native and Wasm.

### December 13. Match live expansion contents across evaluators

Reject the initial callback and reversal revision 1dc812a despite an
11.26% confirmation gain and green CI. A new two-evaluator test in
activation.rs shares the private conditional and replaces its expansion
at the same revision through a different transformer registry. The
projected result was a pair and the ordinary result was `bad-clo`.
[Retain the samples and caller replays](results/json-callbacks-222/pre-guard-223/review.md).
Do not count this run toward acceptance.

Require the generated branch and closure shapes and the original
operand identities. The new test must see `bad-clo` on both paths.
Keep the full primary, all existing gates and the original expected
10% improvement. Recheck affected documents on #222 and #213 first,
then use a fresh M4 PGO build comparison with the same 2% minimum,
four of five screening wins and eight of ten confirmation wins.
Include the independent public sort and closure replays.

The compiler worker will measure reuse of dependency proofs, the
traversal worker will check repeated exhausted searches over unchanged
syntax and the dispatch worker will measure unary projections across
the interpreter. Compare on the Studio, keeping all results separate
from M4 acceptance. Test both successful calls and declines, including
peer edits with matching local revisions and different registries.

### December 13. Track shared private expansions by owner

Reject 37ab7d1 despite ten confirmation wins and a 13.65% gain.
A quote inside the private case transformer allowed a callback to
return a pair instead of reporting `expected a callable value`.
[Preserve the run](results/json-callbacks-222/pre-case-223/review.md).
On #222 the ordinary case shortcut also skipped errors in 20 of 23
comparisons. Preserve the exact inputs in the private case and
projection tests. Retire the partial three-site correction.

Measure the shared source check separately on #222, then with
projection and reversal. In isolation on the Studio all original
examples now pass with a 1.49% full response gain. Retaining 33,110
weak identities warrants a check on cold startup. Verify the combined
tree with the same M4 thresholds, prechecks, caller replays and CI.
Expect a 10% full response gain. Include all 34 comparisons and
independent evaluator and reattachment tests.

### December 13. Isolate an owner and return bound atoms directly

Reject 5135e1a. M4 Max PGO against #222 saved 12.684 ms per full
response across ten wins. The paired repeat of the micro document
cost 11.28% and 583 ns per character deduplication. A separate replay
of 1,000 calls cost 2.15% against #222 and gained 16.95% against #213.
[Keep both comparisons](results/json-callbacks-222/owner-223/review.md).
The run fails even though the repeated workload is cheaper than the
fixed reference. Two closure replays also warrant attention. The
dispatch worker found additional private expansion bypasses in older
direct handlers. Compare the results with ordinary execution and
repair any mismatch before advancing.

Keep the full response with LF, schema and checked result as primary.
I will defer indexing the protected source identities until another
evaluator could use them. Avoid allocating a machine when a private
closure only reads one of its arguments or a capture. Test live reads,
edited and dotted parameter lists, errors, observation and remaining
depth. The dispatch worker owns peer expansion tests and the shared
guard, the compiler worker owns cross-call profiles and continuation
tests, and the list worker measures mapping and dependency walks.
Compare each on the Studio with separate discovery builds. Expect a
10% primary gain over #222 from the complete runtime. Precheck
flagged documents first against #222 and frozen #213 on M4 AC.
Retain the same A/A floor, win counts, full suite, caller, parity
and CI requirements.

### December 13. Keep assigned values and branch operands live

Reject 9e791c8. The primary gained 11.918% with ten wins. All
canonical repeats, 34 supplemental parity cases, the checked Wasm
response and repository CI passed. A separate check against the
ordinary assignment path exposed 12 wrong results across 648
shared-expansion contexts. A guard on the callback entry left the
uncaptured #222 writer exposed. Check displacements at the current
revision and one and two writes later, including errors and complete
lookup inventories. [Keep the failed run](results/json-callbacks-222/activation-223/review.md).

On #213 the true private branch added 20 ns per call. Two captured
loops added 176 and 192 µs over 8,000 calls on the repeat, crossing
the replay thresholds. Their five-pair screens ranged from a 2.34%
gain to a 1.81% loss. Keep both results. Repeat at both executable
path lengths with A/A controls. The captured public map and its
rest-argument variant improved, and no suite target was missed.

Keep #222 as the moving reference and #213 fixed. The compiler worker
will make the same owner check on selected assignments. The dispatch
worker will test eliminating redundant private branch work. The list
worker will check other skipped calls and live map continuations. I
will compare the parts on the Studio and validate the exact proposal
on M4 AC. Expect at least 10% on the original checked full response,
with no material caller regression. Use the original thresholds,
fresh prechecks, additional branch replays, native and Wasm checks
and new repository CI. Keep the failed head out of main.

The writer and supplied argument repairs now match all 648 histories
each. Checking the list paths revealed a related defect in two older
generated shortcuts on 9e791c8. Compare direct calls to the same
helper with and without attached code after a second evaluator fills
its conditional. Both `(some no '(nil))` and `(reduce join '(a b c))`
gave a value instead of nil at the current revision and after advancing
directly to the next occupied revision. Calling before that advance
replaced the pending expansion. Require current private controls at
these two exits only. All eight comparisons pass. Include them, the
predicate and cursor tests and a real call around the previously
observed branch in the reference run. Check the incremental cost of
the two generated guards on the Studio.

The next discovery work remains separate. On a preliminary linked
build, recursive helper calls beneath 116 typed traversals account
for 126,079 of 409,808 steps. The compiler worker will check general
countdown recursion. The dispatch worker will test direct nested
unary operands with precise live checks. The traversal worker will
test map continuations. Estimate a 10–20% full gain for the largest
of these changes and test the small field case and notification for
fixed overhead. Pin the next acceptance decision to refreshed main.

### Reject 5657b32 and preserve private return scopes

The M4 run passed timing, correctness and CI. A subsequent callback
test found a missing private binding. A macro in the following future
must still see the final primitive's name and arguments. A separate
comparison verified that #222 also lost this binding in writing, plain
and optional-argument closures. [Retain the results](results/json-callbacks-222/scope-223/review.md),
including the 11.505 ms paired full gain and all 34 caller replays
per reference. The two branch replays now save 208–256 µs per 8,000
calls against #213. The 188.5 ns lookup signal did not recur in the
caller, which saved 380 µs over 8,000 calls.

Guard the existing stack walk for scopes observable through a raw
future. Keep lookup permitted without reusing its index as evidence
for a return that would lose the final callee's scope. Check both
direct and generated private list construction after the original
conditional has been filled by another evaluator. Test reader results,
unrelated changes and present and pending revisions. A separate #222
run found the displaced conditional could change all four tested
helper calls, including the two fixed in 5657b32.

Retain #222 and frozen #213 on M4 AC. Repeat the previous signals,
whole response, plain, nine original cases, scaling and string
controls with fresh builds, native and Wasm checks and CI. Predict
at least a 10% gain on the complete response. The dispatch worker
owns caller-scope observations. The traversal worker checks generated
list constructors. The compiler worker checks writer and optional
histories on identical inputs. Compare the fixes independently on
the Studio. Hold all new speed experiments for separate trials.

### Preserve the live constructor on the last dispatcher return

Reject 6f8373a. The normal return uses the public machine's actual
list constructor to push a library result. With the private reduction
conditional displaced by a peer, the earlier dispatcher optimization
returned t instead of nil. This was reproducible at both the present
and a pending revision. [Retain all twelve histories and evidence](results/json-callbacks-222/box-223/review.md).
The earlier M4 acceptance passed with a paired 10.288 ms gain on the
full response, all repository checks, 48 extra expressions matching
across three binaries and 34 caller replays per reference. This
additional semantic failure takes precedence.

Preserve the ordinary call if a required constructor is no longer
current. Decline before entering the library to avoid repeating any
effects. The traversal worker checks real results and effect order.
The compiler worker replays 648 writer and 648 optional histories.
The dispatch worker checks downstream consumers of the guarded entry
points. The coordinator compares the repaired runtime on the Studio
and validates its exact committed head on the M4 Max on AC. Pin
#222 and frozen #213, precheck flagged documents and retain all
correctness, performance, caller and CI checks. Expect about 10%
on the full schema input with a flat single field case.

### December 13. Verify the callback compiler and constructor repairs

[PR #223](https://github.com/getworkloop/coworker-protocol/pull/223)
merged as fe5ba05dced1c7e3d9faa74497c41e31658a145a. Its tree
2440223f0f047af1094eb147d985b5a8cbf204bf is identical to 2b787beb47c74bdf1a4fa7542a66aa239fffadcc.
Keep the [full verified results](results/json-linked-223/verified-223/)
and carry forward the suite with SHA-256
`abe35cdb2e5ba77177a9d07531e688140981a4d2ca64fd3047f39169670b4280`.

The M4 Max on AC measured 105.388 ms on #222 and 93.428 ms on the candidate during ten fresh alternating pairs. All ten favored the candidate. The paired saving was 11.780 ms (11.58%), above the predeclared 3.92% floor. Screening had five wins and a paired 13.95% gain. Plain decoding gained 10.48% and the notification lost 1.13%. The one-field case went from 2.348 to 2.300 ms. Correctness took 89.40 s compared with 88.52 s for #222 and 96.58 s for #213.

The candidate retained every existing target. All 130 workloads were
measured five times. An additional 48 values matched across baseline
native, candidate native and Wasm. The full response also matched on
Wasm. The 1,296 ordinary histories, 18 controls, 64 owner checks and
nine effect-order tests passed. The generated constructor observes
the displaced reduction without entering a library call twice.

A continuation abort added 42 ns per operation versus #222. The
8,000-call replay saved 32 µs. The first-row lookup added 104 ns on
the frozen comparison, but the replay saved 364 µs. Against #222 the
same replay added 88 µs (+4.30%). Keep the 8 µs synthetic miss flag
(+11.11% for 8,000 misses, accepted by the owner). The populated
caller added 36 µs (+2.91%) on #222 and 80 µs (+6.85%) on #213.
The other 33 replays per reference produced no material flag.
Retain the [caller review](results/json-linked-223/README.md).
All three CI checks passed. This is the second merge since the
independent review at #221.

### Single traversal validation trial from 5657b32

The coordinator will remove the repeated structural and number walk
between a checked traversal and entry to the same prepared library
call. The linked diagnostic observed 116 traversals per checked full
response. This is a component of compiling the validated recursion.
Estimate 0.3–1.0 ms on the complete response and <0.1 ms on the single
field case. Never save a proof across calls, writes or live binding
changes. Test count and target edits on the same caller, including
abandoned pending writes. Use one-at-a-time Studio discovery after
the #223 comparison. Only include this work if justified by the
combined results and the direct comparison.

### December 13. Cross the 100 ms checkpoint on clean main

Five fresh checked M4 Max samples on AC gave a median of 88.078334 ms
(range 85.944875–90.304125) for the full response with schema. Plain
was 86.704541 ms. Notification took 5.264375 ms. Five of the nine
original cases are now below 1 ms. The one-field case took 2.435708 ms.
The [fresh profile](results/json-linked-223/m4-main-223/profile.txt)
attributes 398 of 1,428 exclusive samples to evaluator dispatch,
187 to two allocator routines and 66 to live stack lookup.
Keep the original document and exact checks. The next checkpoint is
10 ms, with a final target of 1 ms.

### December 13. Follow the original calls through bounded recursion

Pin fe5ba05dced1c7e3d9faa74497c41e31658a145a. Use the same
host-specific toolchains and inputs as #223. The coordinator owns
acceptance and CI on a clean M4 build, using #213 as the fixed second
reference. Keep paired discovery serialized on the Studio. No rebuild
or profiling during measurements. Use the three existing worker
checkouts and the integration checkout. Keep logs of both wins and
failures. Apply all existing gates to the exact combined commit.

- The compiler worker links local bindings and bounded calls, limits
  retries of rejected dependency walks, and follows additions and
  typed countdown recursion. A previous combined diagnostic removed
  106,216 evaluator steps with the countdown active. Expect 20–35%
  on the full response from the compiler changes and 10% on one field.
  Check caller aliases, live targets, observation and interrupted writes.
- The dispatch worker lowers projected cases and unary expressions
  and transfers between guarded evaluator routines. Require the same
  actual active definitions and a real future whenever the stack may
  escape. Estimate 10% on both workloads. Compare linked and unlinked
  operation with displaced private list controls.
- The traversal worker measures list callbacks after a real continuation,
  including mutation of a returned shared suffix and ordered early exit.
  Keep the predicate and map trials separate until the nested predicate
  coverage check passes. Estimate 3–10% on the full response and up to
  5% on the small case.

Compare each family, their union and the recursive arithmetic on the
same clean reference. A preliminary linked trial on the accepted #223
runtime yielded 46.96% on five Studio pairs. Countdown added 7.86%
against a direct control. The single validation trial added only
0.54% in four of five pairs. Set the validation change aside.
Recheck full and one-field, notification, plain, scaling and string
controls. Keep all target, caller and live semantics checks.

### December 13. Verify linked calls and recursive returns together

On clean #223 the Studio `no-pgo` build took 132.053 ms with schema
and 132.038 ms plain. All four arms passed their focused tests.
The bounded compiler won five pairs at 33.14%. Dispatch alone won
five at 9.63%. Joining them gained 39.97%. With recursive returns
the response improved 46.56% from 133.797 to 71.613 ms, winning
all five pairs. The notification gained 46.98%, one field 27.23%
and the separate parse phase 50.65%. Keep the
[paired samples](results/json-linked-223/discovery/arc44-pairs.tsv).
Run finer component comparisons separately on the Studio.

The combined trial uses the same production code as the earlier
linked run. It also checks the scheduler with a shared list control
displaced at the current or following revision. It passed 196
targeted tests on the Studio. In a separate run the observed call
counts, return values and private state matched the main comparison.
The first expectation in the new shared-tail printer test used an
unshared representation. Correct it to require the actual printed
references to both tails. All 14 new caller expectations now match
the baseline. Check those and the previous 48 across native builds
and Wasm, and check the complete response on Wasm.

Select the full set for M4 acceptance. The primary remains the exact
schema response. Expect at least 25% on it and 10% on one field.
Keep group size one, a minimum 2% gain raised above measured noise,
the full suite, frozen reference, caller repeats, CI and all
other protocol checks. Defer the separate map, membership and
selector experiments. Their coverage measurements are promising,
but no speed decision has been made.

### December 13. Reject the first linked build and repair stale macro bodies

[First measurements](results/json-linked-223/first-224/review.md)
of 2814b0b6 on M4 Max AC improved full decoding by 47.21% and plain
by 47.24%. Ten of ten confirmation pairs won. Correctness and CI
passed, but the repeat after sorting by length flagged a sibling
case. Formatting a prepared multiline narration added 4.375 µs
(+15.60%). This blocks the candidate. Replays of the same document
at matched directory lengths 8 and 40 showed +9.62% and −8.16%
against #223 and +4.13% and −3.73% against #213. Retain the initial
block. The sensitivity to placement warrants rechecking the entire
document with fresh binaries.

An additional test confirmed a stale expansion on both the first
linked head and unchanged #223. After another evaluator changed
a live transformer body, all 14 compiled templates could return the
old expansion. The helper test also failed on spa. Check the existing
shared compiled-source write count before admitting a binding
template. Retain the actual source, untouched data writes, quote
identity and reattachment checks. All five targeted comparisons
passed with the repair, including the spa and uvar helper changes.
An earlier scratch probe missed its requested filters. Discard that probe and use only the rerun that
verified every patch and filter.

The dispatch worker owns the template repair. The compiler worker
checks closure lowering and the traversal worker checks live aliases
on separate future candidates. The coordinator repeats the exact
linked build with the guard and tests under the original M4 policy,
including #223, frozen #213, early repeats, 62 extra expressions,
all previous caller runs, CI and the complete checked Wasm response.
Keep the 25% full and 10% one-field estimates. Measure the incremental
guard on the Studio. The separate [component comparisons](results/json-linked-223/discovery/arc45-summary.tsv)
won all five pairs for each individual change against main.

### December 13. Measure the guarded links and their remaining callers

Keep #223 and the host-specific tools and gates. On the Studio,
the body edit guard alone changed the original full call by −0.067%
and on the linked build by −0.070% (both within ordinary variation).
The newly guarded links took 71.586 ms versus 132.713 ms, winning
all five pairs (+46.33%). Compare the linked and ordinary binding
templates with a displaced private expander, an active function
observer and a later evaluator using the same syntax. The dispatch
worker owns these checks. Preserve a real expansion and profile
whenever the distinction is observable. Confirm preexisting issues
on #223 itself and keep performance claims separate from fixes.

The traversal worker will compare shared callback scans in the
one-list map and the combined membership, selector and map loop.
In the earlier diagnostic 80 of 119 callback walks were identical
within the original write epoch. Estimate 1–3% on the full response
and no benefit on one field. The compiler worker will check repeated
lowering at the same lexical base and actual call links including the
ordinary return frame. Estimate up to 10% on the full input and
3–5% on a single field, including the cold constructor path. Dispatch
will separately check cold macro calls that retain the original
expansion continuation and registry lookup. Estimate 3–6% on both.
Compare single changes against one reference, then the combination
and the marginal contributions. No discovery binary counts as a
reference acceptance build. Refresh the pin and rerank after a merge.

### December 13. Isolate narration and preserve actual private calls

The optimized M4 build at be468d71 passed the standard pipeline,
including its prior regression recheck. Additional probes still
reject this build. Keep [its full record](results/json-linked-223/second-224/review.md).
All three CI jobs, 201 targeted checks, 92 focused tests and 4
disabled controls passed. The complete Wasm answer and 62 additional
three-way cases matched. All 34 public or repeated caller checks
per reference passed. On the full response this trial saved 42.291 ms
(47.24%, ten wins, 5.77% floor). The separate eight-character path
control still found slower narration and prefix append on #223.

The dispatch worker found that displacing the private conditional
can change the expansion without changing any shared source pair.
The observer also lost the underlying constructor events. Even before
any displacement, a first use can publish a conditional visible later
through a shared transformer. All three failures reproduce on #223.
Use the live path under observation, when a peer has taken over a
control, or before the current revision has a matching published
branch. Preserve both evaluator histories and the return graph. Test
cold, warm and post-write publication on all 14 templates. Keep
the first two builds unconfirmed.

The coordinator will isolate the location effect with the previous
build, the new controls in the entire linked group, and the same
controls plus each of bounded calls or dispatch alone. Use fresh
optimised M4 binaries, five A/A pairs, five screening pairs and ten
swapped repeats per document at both locations. Keep #223 as the
reference. If needed, test whether consuming the Bel text spine
directly can remove the temporary vector in general REPL text
conversion. Preserve the order of malformed spine, unpaired surrogate
and non-character errors. Estimate a few microseconds per long
formatted string, no direct JSON decoding effect. Check separately
from the full trial. Continue serialized discovery on the Studio.
Only a fresh run of the full policy can certify a new candidate.

### December 13. Compile the private expansion at its original sites

Reject the ordinary first call in runtime 097dda72. It cleared
narration, but the eight-item push workload rose 180.46% at the
shorter location and 182.86% at the longer one. The corresponding
set control gained 7.90% and 10.92%. Repeating the earlier binary
still showed a 15.38% narration loss at the shorter location.
Separating bounded calls and dispatch confirmed the large push
cost was common to the fallback. A direct call to the actual private
transformer passed 15 checks alone and 27 with cold dispatch,
but push remained 20–23% slower. Adding the cold path still left
11.65% and 12.59% losses. Do not advance any of those builds.

The dispatch worker identified the shared expansion and immediate
targets in the sealed backquote pattern compiler. Retain the original
operands, owner and revision, recheck attached definitions and primitive
targets and use the VM's expansion continuation with the original
rollback. Include the singleton alias of the repeated pattern quote,
but leave the unused case branch untouched. Keep new peer, cold and
warm admission, profiler and rollback tests. This leaves the full
decoder and all schema handling in Bel.

The early M4 PGO comparison for 160bd0b5 versus #223 kept the
full micro document unchanged. Push took +2.60% and +0.04% on the
swapped repeats at matched path lengths 8 and 40. Narration improved
0.73% and 10.56%. Prefix append took +0.47% and −1.10%. Keep
[all pairs and decisions](results/json-linked-223/second-224/review.md).
Repeat the previous failed build's two early documents, including
these siblings. The normal acceptance target stays at 25% on full
and 10% on one field. Apply the full existing checks against #223
and frozen #213, then repeat both locations.

Keep the traversal and later cold dispatch experiments independent
until the next refresh. The first joint Studio result gained 12.78%
on top of the ordinary first-call trial. A further linked return
experiment removed 21,939 outer VM transitions, but lost 0.50%
in all five direct pairs against the same candidate without it.
Drop the return experiment. The [raw controls](results/json-linked-223/discovery/arc96-pairs.tsv)
remain exploratory.

### December 13. Preserve primitive dispatch across shared helpers

The 160bd0b5 build still allowed a later evaluator to see a different
private branch in applyprim. On clean #223, be468d71, the sites arm
alone and the separate larger batch, the compiled owner failed the
shared primitive example. The ordinary owner and both frame controls
passed. The full control repair checks the source at attachment,
retains the real dispatcher branches and frame targets, and leaves
the final unquoted case to ordinary execution. All 19 checks including
the diagnostic and 25 with the experimental cold path passed. The
three atomic macro inventories now match through the second warm
call. The wider diagnostic still records internal dispatcher work
that the compiled templates avoid. Do not assume identical traces.

Pin runtime 7e4e5c1c for M4 acceptance with all prior requirements.
The second revision passed the runner but failed extra probes. Use
the first failed run for early repeats because its documents include
all the second revision's repeat flags and the micro cases above.
The separate larger build also flagged 32-item list traversal at
one of the two lengths. Leave those extensions out and re-rank
after a verified merge. See the [test record](results/json-linked-223/second-224/live.txt).

### December 13. Linked calls merged in #224

[Merged #224](https://github.com/getworkloop/coworker-protocol/pull/224)
at `def60fb2` with tree `bc5be15b685cb5268eb814b75bdd2e906502e8fb`.
This is the third merge since the independent review at #221. The
verified M4 Max build `7a44ef06` improved the schema-checked response
from 88.984 to 49.378 ms in confirmation. The median within-pair
saving was 40.233 ms (44.85%, 10/10) against a 3.16% floor.
Screening passed 5/5, plain improved 45.13% and notification 47.18%.
All 130 workloads had five samples. Correctness took 95.55 s (+6.88%).
Reader paste was 0.445 ms and bootstrap closure calls 150 ns.
The 34 replay results against each reference met the material-v1
policy. Eight thousand first-row lookups changed by +4 µs against
#223 and −360 µs against #213. The 208 ns single lookup cost
against #213 overstates the cost for that caller. Keep watching
25-part string concatenation (+5.90% and +8.23% in repeated calls).

The extra branch probes and all 65 micro cases passed at both
executable path lengths. The native, terminal and Wasm checks include
74 additional three-way comparisons and a full checked Wasm response.
The [verified measurements](results/json-continuations-224/verified-224/summary.json)
and the [review](https://github.com/getworkloop/coworker-protocol/pull/224)
include the prior regression checks and deltas. Refresh clean main on
both machines and re-rank from the new M4 profile before selecting
the next performance trial.

The pending Studio checks are diagnostics for the same hypotheses
recorded on #223. Recheck the lost cold transformer build with a
refutable pattern corrected, and measure actual generated-list dispatch
counts on the new clean baseline and on the literal selector arm.
Retain observed callbacks, same-input live edits and exact remaining
list identities, including displaced, malformed and deep expressions.

### December 13. Follow list callbacks and private calls on #224

The clean M4 Max [refresh](results/json-continuations-224/m4-main-224/source.json)
on AC used the identical tree, a fresh PGO build and 305 checked samples.
Full schema decode took 47.066666 ms (46.346625–47.320167), plain
46.850625 ms, notification 2.607000 ms and one field 1.686621 ms.
Five of the nine original small cases are below 1 ms. A separate
[profile](results/json-continuations-224/m4-main-224/profile.txt)
of 79 checked calls has 274 exclusive run_step samples among 1,422.
Free and tiny allocation account for 182 more. Inclusive stacks
include 422 in fast_library, 402 in symbol_call_prefix and 367
in try_dispatch_applylit. They overlap. Target the repeated crossings.
The [Studio](results/json-continuations-224/studio-224.tsv) `no-pgo`
build on the same tree measured 72.384583 ms full, 70.859084 ms plain.
Keep each machine independent.

Use three isolated patch series against def60fb2. The traversal
worker owns direct one-list map continuation, predicate membership,
selector calls and the single-spine witness. The dispatch worker owns
cold function and conditional expanders, generated rest pairs and
shared constructor continuations. Include the compiler's local
lowering reuse in that trial. Compare these series alone and together
on the Studio with full, one field, notification and the original
micro document including list traversal and integer addition. Expect
8–13% full for traversal with little one-field effect, 2–5% full for
dispatch with 3–6% on one field. Check marginal results and remove
unproductive work. On the M4 inspect the two previously flagged
path lengths on fresh PGO builds, with the host free of competing
jobs. Keep the original micro cases intact.

The compiler worker also owns direct selection and guarded private
table lookup. In the checked trace, the latter can remove 291,552
individual visits per full response, 9,218 on one field. Estimate
3–8% full and 2–5% on a field, subject to the replacement guard cost.
Measure independently and in combination if either enables the
larger call plan. Characterize intervening writes, shared edited
bodies, aliases, cold and displaced controls, observers and errors.
Do not change the standard library, the host boundary or the input.
A standalone candidate can advance if no compatible peer is ready.

### December 13. Test the generated list loop on #224

The first literal operator change passed its isolated tests but the
public 32-item walk still took 390 steps. All 63 eligible operators
were current and the public character check was active. Its blanket
fallback prevented the experiment from exercising this route. The
first alternate cold layout test build failed on a refutable pattern.
The corrected version passed 18 tests and still showed 390 steps.
Retain the cold variant separately.

On def60fb2, check the dispatch worker's guarded literal car, cdr
and type path and the traversal worker's independent tail recursion
proposal on a generated branch that tests and reuses the same live
field. They must retain the actual terminal call, original error
and character-table fallback. Verify standalone and with the call
and traversal stack in the Studio queue. Both are expected to reduce
work in the 32-item case, with little direct JSON benefit. Advance
only if they fix a measured issue or contribute to JSON performance.

### December 13. Follow live callbacks into the next call

Select runtime `cd9416342c4b60117fd19d454574e775936634cc` for
the M4 reference. The [Studio discovery](results/json-continuations-224/README.md)
measured 9.78% on the traversal changes, 2.73% on call handling
and 12.88% on both together, winning 5/5 pairs against #224 and
against each component. The [M4 samples](results/json-continuations-224/w225a/summary.tsv)
show a 5.24% and 4.94% increase for the 32-item walk at the two
path lengths. All 65 cases cleared material thresholds on repeat.
Keep watching traversal in the actual callers. All 12 callback
examples agreed across four builds including the two shared suffix
renderings. Keep both the original expectations and the stronger
print checks. The M4 script initially compared a squash commit
directly with its PR commit and stopped before measurement. Check
the clean commit, tree, verified source commit, suite digest and
toolchain separately.

Test the exact new revision against #224 and #213 under material-v1
with all prior controls. No speculative selector or registry extension
is in this batch. Separately, the compiler worker will investigate
whether a 512-cell traversal can prove that the ordinary evaluator
would decline an unprepared helper, retaining real future and write
effects. The data worker will count repeated roots and tag scans.
Dispatch will count the remaining symbol operations and exits on the
combined stack. Use the Studio for these diagnostics. A procedure that
leaves fewer public calls on the long numeric suffixes could remove
10–20% of the full response with little effect on a single field.

### December 13. Reject e52e39aa and isolate generated list calls

The first #225 trial passed 248 targeted, 92 focused and four
compilation-disabled checks. With 4.68% median absolute A/A variation
the single-pair floor was 9.36%. Screening gained 11.35% (5/5), then
confirmation 8.76% (8/10, 4.108 ms saved). This failed. The runner
stopped before the suite and has no regression documents for
`--retry-of`. Preserve the original data. The additional 65-case
location probes found material flags for the integer roundtrip of
999 (+10.67%, 92.521 µs against #224 at length 40), list traversal
at 32 (+10.50%, 1,152.5 ns against #213 at length 8) and 16
(+10.03%, 590 ns against #213 at length 40). Hold this revision.

The M4 also had substantial background load. The same integer
workload in the earlier separate builds was faster for both
components and both path lengths. Test the traversal worker's
selected-field recurrence on #224 alone, on the traversal arm and
with the combined changes. Use the same M4 binaries and matched
lengths for all siblings in the micro document. Check the surviving
build against both references before any fresh acceptance. Expect
at least 50% on the list walk, unchanged integer behavior and little
direct effect on either full or one-field JSON. The two-list and
recursive terminal paths must still preserve the live tail, including
effects, opaque inputs and replacement. Do not assume an unrelated
integer effect is repaired by a list change.

Use the documented grouping method once on a new surviving revision, keeping the prior failure. Each new group contains three fresh alternating process pairs. Use the median paired change within each group. Calibrate with five new identical-build groups, then require at least four wins in five screening groups and eight in ten fresh confirmation groups with locations swapped. Both stages must meet the greater of 2% and twice the median absolute grouped A/A change rounded up to 0.01 percentage point. Keep all other inputs, correctness checks, caller review, CI and regression requirements unchanged.

### December 13. Advance the smaller traversal and recurrence change

The [separated M4 builds](results/json-continuations-224/first-225/review.md)
exclude the combined cold constructor and lowering changes. That
combination cleared the original flags with the new tail recurrence,
but added 10.37% and 6.021 µs in the random caller at length 40
against #224. Two-list map also added 11.91% and 959 ns against
#213 at length 8. Remove the call series. All 65 cases with
traversal and recurrence alone cleared the material thresholds
at both lengths against both references. The integer roundtrip of
999 improved 1.98% and 3.54% against #224. Check eight-cell append
again over 8,000 calls after its +229 and +166.5 ns frozen flags.

Select `44d90389` on def60fb2. On the Studio the [smaller build](results/json-continuations-224/discovery/arc109-summary.tsv)
passed 39 focused checks. The full decode moved 72.129 to 64.490 ms,
a 10.35% gain in all five pairs. The 32-item walk improved 90.90%.
All eight final public terminal checks matched across four builds.
The real three-cdr expression replaced an unbound cdddr in the
first attempt. Retain the common error. The registry and private
selector [trial](results/json-continuations-224/discovery/arc107-summary.tsv)
did not advance. Combined they won only 2/5 pairs under drifting
`no-pgo` timings. Recheck the earlier flags and run the
predeclared grouped primary, all callers, live and cross-target
checks and fresh CI on the smaller candidate.

### December 13. Recheck terminal startup and edited VM instructions

Retain the [failed run of 1095e678](results/json-continuations-224/second-225/review.md)
on the M4 Max. The grouped primary saved 4.593 ms (10.11%, ten of ten).
Correctness passed in 89.18 s and CI passed. Terminal startup increased
24.25% against both references. Repeat the original PTY workflow at two
matched locations, keeping launcher downloads in the timing. Across all
84 sessions the REPL text matched. Ten swapped pairs gave +8.5 ms (+1.12%)
against #224 and +4 ms (+0.53%) against #213. Adventure loading and both
moves improved. Keep the failure separate from the next verification.

A later disjunction experiment exposed stale VM source. On unchanged #224
all five new tests failed. The first repair missed a left operand writing
to a freshly replaced inner operand spine. Recheck bounded instructions
and their syntax marks after possible shared edits. This also protects
the case and disjunction controls underlying the traversal change. All
22 focused checks passed on the revised code, including five alias tests
also checked with native compilation disabled. Exclude the experimental
disjunction.

Keep the smaller traversal trial with the VM repair. On the M4 against
#224 and frozen #213, precheck prior signals and run fresh A/A, screening
and confirmation groups of three. Expect 8–10% on full, about 3% on
one field and more than 50% on 32-item walks. Check accumulated lookup,
append, predicates, multi-list map, integer comparison and random calls.
Repeat all acceptance checks on this exact revision.

## 2026-12-13 · Recheck public constructor resolution on #224

On 7fc9e3b4, the three-pair M4 primary missed its 18.29% noise
threshold. Keep [that failure](results/json-continuations-224/third-225/review.md).
Seven pairs per primary group on the same revision gave a 2% floor,
10.28% screening and 10.50% confirmation, winning every group. The
full suite and CI passed. An additional shared-registry check then
found the same error on def60fb2 and 7fc9e3b4. Withhold that candidate.
The [fourth run](results/json-continuations-224/fourth-225/review.md) retains
the original evidence, including 43 supplemental caller comparisons.
The isolated end test added 15 ns against #213. Keep the full map and
fold callers alongside the direct repeat.

On ten paths a macro skipped the ordinary join resolution after a
write. Cold calls could also omit car, id and type. A later peer edit
could then change the selected primitive. The first repair fixed join
but left 132 of 405 mixed histories different. Restore the real public
preparations including unsuccessful compilations and cache eviction
order. Check stale targets, proper operands and registry ownership
before publishing any changes. With the full guard, both bases matched
all 405 mixed histories, thirteen cache states and the original live
results. The proposed runtime passed 261 focused checks. Another 34
cases tested three write phases each, including malformed operands,
errors, generated variables and compact data. The separate while and
loop expansion remains outside this trial.

On the Studio the intermediate repair in isolation moved full decode by
−0.10% paired gain against #224. With the list changes the full response
improved 9.57% over #224. Measure the final guard separately on that
host. Use the M4 Max on AC for acceptance against clean #224 and frozen
#213. Expect 8–11% on the complete response with schema, about 3% on
one field and over 50% on the 32-cell walk. Check the original controls,
integer and text workloads, captured pushes, append, public sorting,
lookups, map and both folds. Precheck prior signals. Keep seven pairs
per primary group. Require at least 2% and twice calibrated noise,
four wins in five screening groups and eight in ten fresh swapped
confirmation groups. Repeat all checks including CI on the new head.

## 2026-12-13 · Preserve binding behavior across evaluator calls on #224

The [fifth M4 run](results/json-continuations-224/fifth-225/review.md)
on d761cf83 passed the original local checks and CI. Full decode gained
10.29% in screening and 10.60% in confirmation, with 15 wins in 15
groups. The paired confirmation saving was 4.769 ms. A separate test
then transferred actual helpers to another evaluator. Five of twelve
uses exposed a different conditional after an unrelated write, both on
that commit and on clean #224. Withhold the revision.

The coordinator retains M4 Max acceptance on AC. Dispatch owns the public
binding controls. The compiler worker owns call boundaries, depth and
template continuations. The traversal worker owns list and suffix costs.
Keep the three experiments separate on the Studio. All trials use
def60fb2 as the base and preserve the fixture, schema, outputs, controls
and timing boundaries.

[Direct evaluation](results/json-continuations-224/discovery/arc141-summary.tsv)
restored shared conditionals but consumed most of the traversal saving.
Eight pushes and numeric pattern matching failed the M4 regression checks
at both locations. Project the selected calls from the protected source,
let Bel bind real optional parameters, use the actual map callback once
per name, leave deep stacks to Bel and only reuse private expansion cells
that have no external owner, watch or weak reference. Test real transfers,
eviction, displaced targets, rollback, held interiors, cyclic operands and
dynamic callers before timing.

The [initial compilation](results/json-continuations-224/discovery/arc147-summary.tsv)
improved full decode by 9.63% on the Studio. Eight pushes were
still over the M4 regression limit. Share a single checked context inside
each read-only initializer and check the captured helpers at each use.
[Location replays](results/json-continuations-224/fifth-225/bindl225/summary.tsv)
compare the final steps including eligible storage reuse. Track the
cost of real eight-push callers and the separate one, two and four
element points alongside the set control and numeric pattern dispatch.

The [Studio comparison](results/json-continuations-224/discovery/arc150-summary.tsv)
against #224 saved 11.25% on the complete response, 4.70% on one field
and 90.99% on the 32-cell walk. On the M4, the two 65-case location
repeats for this build put eight pushes at +3.41% and +3.28%.
The separate linked compiler touches eleven files and changes how
multiple callers return. Keep its larger trial attributable against
the next clean baseline.

Advance the traversal and live binding revision on the M4 Max on AC.
Expect 8–12% on full decode, 3–5% on one field and more than 50% on
the 32-cell walk. Use seven pairs per primary group and a floor of at
least 2% and twice measured noise. Require 4/5 screen and 8/10 fresh
confirmation wins at swapped locations. Repeat every gate against #224
and frozen #213. Check the previous signals early, both location
lengths, the new mutation scale, numeric pattern dispatch, length,
lookups, branch behavior, public map, both folds, integer arithmetic
and Dungeon text. Check the entire original response in Wasm. Retain
the nine cases and existing controls, and add 24 three-way checks of
live calls, stacks and suffixes to the 94 earlier comparisons.

## 2026-12-13 · Preserve the public reader on the way through binding

The [sixth trial](results/json-continuations-224/sixth-225/README.md)
on 8bee610e saved 4.937 ms per response but added 543.875 µs per
one-byte public file read. Both the 31.87% paired loss on ten pairs
and the repeats at the two matched location lengths block it. CI and
the correctness suite passed. Reject this revision. Keep the complete
reader call, its original file and its exact result.

Keep the M4 Max on AC as the acceptance machine with #224 def60fb2 and
frozen #213. Use the Studio for independent probes. The dispatch worker
owns binding and control transfers. The compiler worker checks peer
behavior, literals and constructors. The traversal worker checks bounded
visits and the file reader. The coordinator owns integration, numbers,
host serialization and validation.

The [isolation runs](results/json-continuations-224/sixth-225/one-byte/summary.tsv)
separate public preparation, unchecked and protected optional paths,
and return strategies. A single symbolic binding can share its checked
predicate after the real optional argument selection. A guarded compiled
validator must also resolve the original primitives at the selected sites.
Check the current plans of both Boolean macros, including a change by
a second evaluator at the same revision. Reject the earlier version
which missed a conditional in an overlapping macro. The restored
sequence matched all 36 ordered event and resolution comparisons,
696 public observations and [884 additional observations across 34
helpers](results/json-continuations-224/sixth-225/read-checks/arc170-peers.txt).

Advance the smaller build with checked literal publication and direct
conditional and function transfers on verified plans. The earlier
[Studio trial](results/json-continuations-224/discovery/arc166-summary.tsv)
improved full decode by 15.55% on five pairs. The M4 build with the
corrected validation order added 87.42 and 114.31 µs on the file read,
5.02% and 6.24% versus #224. It improved both comparisons against #213.
Keep the larger caller and stack changes separately attributable.

Expect 11–17% on the full response and 2–7% on one field. Recheck the
file reader before primary timing. Require the larger of 2% and twice
calibrated noise, seven pairs per group, 4/5 screening wins and 8/10
wins in fresh confirmation with reversed locations. Keep all correctness
and regression checks, 49 caller probes, 126 extra native and Wasm
comparisons, the complete public response in Wasm, the nine original
cases and both location lengths. Recheck both baselines and all prior
signals, including the one-character string, first and last key lookups,
push, numeric dispatch, append, public folds and Dungeon narration.

## 2026-12-13 · Continue through live initializers and share stack walks

[PR #225](https://github.com/getworkloop/coworker-protocol/pull/225)
on M4 Max won 5/5 screening and 10/10 confirmation groups, saving
6.713 ms per call, or 14.78%. See the [verification](results/json-segments-225/verified-225/summary.json),
[caller review](results/json-segments-225/verified-225/report.md)
and [one-byte checks](results/json-segments-225/verified-225/one-byte/summary.tsv).
Its merged tree matches the verified head. The [clean rebuild](results/json-segments-225/README.md)
at `5a6a409d` measured 39.057458 ms with schema, 38.250583 ms plain
and 2.307125 ms on the notification. Five of the original nine
meet their target. The direct 8,000-call end-test stress loop added 128 µs (+11.64%)
against #213, or 16 ns per call. Keep this aggregate flag. The
[public map checks](results/json-segments-225/verified-225/somecall/base213/repeat-totals.json)
added 6.66% and 6.31%. The [fold checks](results/json-segments-225/verified-225/lengthcall/base213/repeat-totals.json)
saved 23.32% and 26.77%. All four actual callers improved against
#224. No real caller crossed both thresholds. The 100 ms checkpoint
is complete.
Keep the 10 ms checkpoint and the 1 ms goal.

Of 1,450 samples on the separate checked profile, 1,437 included
`run_step` and 394 included `dispatch_applylit`. There were 60
exclusive samples in `live_stack_cell`.
Try keeping the real caller when a selected helper has a pending
initializer. A writer can finish a complete assignment and leave
its exact continuation to Bel. Guard the selected mutation and the
source of each nested operation before entry. Recheck all binding
locations and operator plans. Reuse a checked stack suffix only if
it is still live and unmodified. Keep shared or displaced controls
and unsupported forms on the ordinary path.

The [Studio pairs](results/json-segments-225/discovery/arc172-summary.tsv)
compare the proposed runtime against the exact #225 runtime under
the same build. The median saving was 13.965 ms or 22.98%, with five wins.
The [focused checks](results/json-segments-225/checks-225/studio-next.txt)
include capture, conditional exits, shared edits and aliasing.
Time the complete change on the M4 before deciding. Keep the Studio
on a separate queue for discovery only.

The compiler worker owns cross-call forwarding and counts fallbacks.
The traversal worker investigates repeated operator and argument checks.
The dispatch worker investigates general source constructors,
scheduler transfers and publication to other evaluators. The coordinator owns the measured
batch, integration, regressions and both serial queues.

Expect 15–25% faster full decode and 0–8% on one field. Keep seven
alternating pairs per group, five A/A groups and the larger of 2%
and twice measured noise. Require 4/5 screening and 8/10 fresh
confirmation wins with swapped locations. Check clean #225 and
frozen #213, all 130 workloads and correctness, compiler-disabled
behavior, full public Wasm output, 126 extra parity comparisons,
49 caller checks, both location lengths, one-byte reads, original
JSON controls, scaling, strings and CI. Require an independent
review at the fifth merge since the review after #221.

### Repair public branch reattachment before accepting linked calls

The [first linked run](results/json-segments-225/first-226/README.md)
passed the primary and local pipeline but is withheld. A separate
source constructor experiment exposed a wrong result in the control.
It reproduced on clean #225 before any optimization. Reattaching the
compiler left an installed public branch with empty pending parameters
and body. Restore both actual source cells on every attachment.
The coordinator and dispatch worker verified the reduced public loop,
real transformer and handler identity on M4 Max and the Studio.
The original constructor replay also recovered on the Studio. A
longer, instrumented disabled trace timed out and was excluded.

[Separate M4 pairs](results/json-segments-225/first-226/isolation/summary.tsv)
showed a 0.439 ms cost for the repair alone. Adding linked calls to
the repaired control saved 9.135 ms (23.77%, 10/10) and 3.17% on one field.
Keep the early rejection for callbacks without the captures required
by the predicate scan. It had little effect on full decode (+0.22%)
and reduced the excess time for 8,000 list end tests at both path
lengths from 176 and 184 µs to 92 and 124 µs against #213. The
1,000-lookup branch check now added 11 and 12.5 µs (4.12% and 4.72%).
These discovery runs provide no acceptance samples.

Use the same owners and serial hosts on #225. Reapply the full
predeclared thresholds, confirmation, suite, callers, controls and
CI to the combined revision, including live branch and closed
predicate checks. Expect 15–25% on full decode and 0–8% on one field.
Record synthetic costs and inspect the actual calling operations
before deciding. No correctness or acceptance criterion changes.

## December 15 · Echo baseline at f61c2c61

[Five samples per workload](results/echo-f61c2c61.md) reproduced the slow
256-row search. Holding the key constant more than halved miss time in the
scaling document. A larger difference between documents warrants isolating
setup and execution order before choosing an evaluator change.

## Echo · root closure capture validation

Starting from ea9395fa on the M4 Max. The standard 256-row last lookup
is primary. Its sampled character guard walks captures including unused
rows. Test skipping captures absent from the current root syntax, with
no changes to actual closures or compiled calls. Predict at least 50%
less time and a smaller gap between 28 and 29 extra globals. Check live
edits, lookup aliases, opaque syntax, cycles, argument data and nested
closures. Compare missing keys, scaling and packing alongside the suite.
Keep raw runs under tmp/echo-guard.

### Three-machine discovery on ea9395fa

The MacBook builds both PGO binaries and remains the reference machine.
Studio R compares 28 and 29 distinct names to 29 assignments of one name.
Studio B measures the standard search against an identical copy, then
screens the root-capture hypothesis. Use 10% and at least four wins in
five alternating pairs to advance. Keep the test change isolated until
we can rule out indirect access to skipped values and shared roots.

[Three-machine measurements and diagnostic patch](results/echo-ea9395fa/README.md)
showed a 95.77% median paired reduction in last-row search on Studio B
(5/5) and 95.46% on Studio R (10/10 with paths swapped). The scope
discontinuity largely disappeared. Turn 20 packing slowed in 14 of 15
pairs. Keep the diagnostic out of the evaluator. Next, restrict the
optimization to provably safe closures and measure the cost of inspecting
small scopes. The earlier baseline suite log also records an examine_bell
REPL replay failure that needs separate reproduction before acceptance.

## Echo · compiled comparison loop on 09b5b859

Test whether the VM can lower a pure unary comparison over list elements
and a captured operand, with live dependency checks. Predict below 1 ms
for echo-find-last-256 and echo-find-missing-256. Use the unchanged
search document, check first match, live edits, dynamic bindings, errors,
shared data, cycles and observer behavior. Measure packing separately.
MacBook builds, both M2 Studios check the same binary. Treat any new
function-specific host implementation as diagnostic pending review.

[Compiled comparison results](results/echo-comparison/README.md) on
the original probes reached 0.250–0.305 ms for last-row searches and
0.067–0.073 ms for misses across the three machines. A direct prototype
with bounded comparisons alone took 2.18 ms on the last row. Watching
unary cells reduced repeated comparisons, but the character guard still
spent most samples hashing the input. Limiting the speculative walk's
unary work and using the existing compiled predicate loop brought every
release sample below 1 ms. Keep the earlier capture patch out. Packing
and the 512-row scaling discontinuity remain open. No merge yet.

## Echo · unary length budget on 6b39099f

A 512-row search compares a unary key larger than the length cache's
480-cell cutoff. Test the existing compact scanner's unary limit instead.
Predict under 1 ms for echo-scale-last-512. Check the first value beyond
the bound, mutation and cycles. Compare search, scaling and packing on
Studio R and then the reference Mac. Keep raw evidence under tmp/next.

Advance only for at least a 10% median paired reduction above A/A noise,
four wins in five and eight in ten fresh pairs. Use the existing optimized
6b39099f executable and rebuild the candidate with identical PGO flags.

## Echo packing · unary recursive maps on 6b39099f

Studio B explores the pure branch of a recursive list transform. Profiling
showed many small interpreted calls, pair allocations and binding scans.
Using a checked constant for integer text left turn 20 at 202 ms.
Lower unary conditions, constructors and recursive mapping together.
Aim for over 90% savings on echo-pack-turn-20 and a gain on turn 1.
Preserve live helper replacement, identity of constants, fresh outputs,
errors, dynamic scope and observer visibility. Unsupported forms must
decline without publishing output.

Studio B measured 220.04 to 1.98 ms over five exploratory release pairs
on the unary cache change (#324). Also guard the private car and cdr
registry entries for reference traversal. Repeat verification against
afa2da22 on the M4 Max with swapped executable locations. Preserve the
512-row search result. Record paired runs and the suite under tmp/tree.

The closed-only release cut turn 20 from 195.88 to 2.09 ms in five
reference screening pairs, but 400 checked Echo requests on Studio B
showed no comparable effect. The app captures a private recursive function
in a single lexical cell. Test a second version that verifies the cell
still points to the running closure, rejects shadowing and otherwise
keeps the original fallback. Require the same checked probe and a gain
in durable Echo. Compare against #324 on the reference machine.

## Echo · destructuring predicates on 8d7319f9

Record worker on Randall’s Studio, isolated perf/echo-record checkout.
The exported CWR lookup checks a destructured first field before a
version condition. Test whether public some can skip proved mismatches
without evaluating any version checks or copying the tail. Expect the
historical hit and miss under 1 ms, latest lookup unchanged. Check live
bindings, row arity, callback effects, and suffix identity. Raw runs
under tmp/scan. Recorded after writing the prototype, before comparing
optimized builds.

[Studio R samples](results/echo-record/studio-r.csv) for
[the checked CWR lookup](benchmarks/echo-probe/benchmark-echo-find-record.rbel.md)
compare PGO builds of 8d7319f9 and 778f3b42. Run each binary with
`--benchmark` on the same document, alternating order between pairs.
Five A/A pairs showed median differences of 3.0–3.7%. Both full scans
won five pilot pairs and all ten fresh pairs after swapping executable
paths. On the fresh pairs, historical lookup fell from 13.798 to
0.351 ms and misses from 11.419 to 0.107 ms. Latest lookup took
0.249 ms against 0.257 ms. All candidate times were below 0.371 ms.
The measurement covers the exported lookup on a synthetic graph,
excluding packing and conversation replay.

Recheck on the reference M4 Max after #325 on 7eb08cfb. Require both
historical and missing lookups under 1 ms with at least 10% improvement,
four wins in five pairs and eight in ten new pairs after swapping paths.
Keep the history algorithm unchanged. Compare durable turns separately
on the development app with the same reviewed fingerprint in both arms.

## Echo · pending scans and symbol membership on 38e8c937

In the isolated development app, 109 ms of the 172 ms twentieth durable
request remained in pending scans. Two Studio trials target different
parts of that work. One skips rows that fail a proven leading test in a
destructuring predicate. The other returns the original matching tail for
default symbol membership. Keep all live reads, grants and callbacks.

Test the combined patch on the reference M4 Max. Require at least 10%
above A/A variation on echo-response-other and symbol-reader, four
wins in five and eight in ten swapped-path pairs. Check the full
conversation independently against #326 and repeat flagged regressions.

## Echo · identity projections on 3c3f359c

The identity experiment on Studio R checks a captured pair against the
first field of a row. Reuse the VM's predicate traversal with the identity
primitive, preserving live operators, original row identity and first-hit
order. Test an equal-looking but distinct pair, mutation, and misses.
Predict at least 10% savings above A/A variation on the short-list hit,
four of five screening pairs and eight of ten fresh pairs. Keep evidence
under tmp/identity. Verify the whole app separately on the pinned host.

The minimal pair-valued lookup did not reach the expected improvement.
It already took 0.0026 ms on both arms. A separate probe added before
candidate timing invokes the exported CWR function on three distinct
sessions. Its five baseline-copy pairs varied by 0.7–1.8% (median absolute
paired percentage). All positions improved in five screening pairs and
ten fresh pairs after swapping paths. First, middle and last medians fell
from 0.0568, 0.0782 and 0.1000 ms to 0.0246, 0.0233 and 0.0233 ms.
Use the exported function as the representative target for independent
reference confirmation. Keep the bare cases as controls.

### Small whole comparisons after #327

Against 3c3f359c, test whether comparing validated unary lengths directly
in the existing guarded public <= bridge saves at least 10% on a checked
three-way whole comparison. Keep unrecognized inputs on the existing path.
Check the effect on durable Echo turn 20 independently.

Randall's Studio, release rustc -O without PGO, same startup image.
Five A/A pairs differed by less than 1% in medians. The candidate won
5/5 screening and 10/10 swapped-path pairs for both cases. Confirmation
medians in ms per call were 0.09520 to 0.00922 at the inclusive bound
and 0.09075 to 0.00931 outside. This is screening evidence only.

On the reference MacBook, both bounds and all three session positions
won 5/5 and 10/10 against 3c3f359c. The 132-workload suite had no new
misses, but a separate historical miss regressed 14.35%, then 14.14%
in ten fresh pairs. Do not advance that version. Test whether borrowing
keys and avoiding unused clones in destructuring scans recovers at least
10% on echo-record-missing relative to 622ee0e5. Preserve the exact
row width check before rejecting a row, and measure against main again.

### Symbol conjunction on 622ee0e5

Test whether some can return the original suffix for conjunctions of
identity and default membership on symbol operands. Decline uncertain
syntax and data. Require at least 10% above A/A variation on checked
searches, four of five wins and eight of ten fresh swapped-path wins.
Check the unchanged conversation independently. In an initial application
screen on Randall's Studio, turn 20 fell from 108.67 to 103.76 ms across
five pairs. All 400 requests and final state checks passed.

Reapplied on d757a438, the optimized Studio screen and confirmation won
5/5 then 10/10 on both operands. Hit 0.0810 to 0.0358 ms, miss 0.0651
to 0.0306 ms. Paired baseline variation 4.3% and 4.6%, respectively.
The preceding borrowed-field change alone saved 1–2.5% in isolation.
The combined #329 revision passed 810 Rust and 46 language tests and
the ten-pair MacBook confirmation cleared the historical miss regression.

### Avoid hashing every cell of a simple spine on 6d09fd6c

Try constant-space cycle detection for read-only bounded list conversion
and binding collection. No changes to graph walks or visited set semantics
for shared subtrees. Look for 10% lower identity-binding-middle and
conjunction-hit time, then check durable turn 20. Keep all existing
limits and reject improper and cyclic inputs.

The first spine prototype cut durable turn 20 from 108.06 to 105.73 ms
on Bolty. Separately, the original conjunction revision slowed whole-upper
and whole-outside on Randall's Studio. Try checking live comparison
registry cells directly against their installed snapshot, retaining
identity checks and the final nil requirement. Target 10% on whole-upper
and whole-outside relative to d757a438. Test live edits and cycles.

### Borrow shallow equality paths on 1eee5d6c

On Randall's Studio, echo-record-missing slowed 21% on the first
comparison and 18% after swapping paths. Try borrowing the first
16 comparisons across the nested key before switching to the existing
owned cursor. Keep the same fuel, depth, foreign-value checks, equality
order and unary mutation tracking. Require at least 10% on the historical
miss vs 1eee5d6c and repeat with the clean d757a438 build.

### Guarded equality and inclusive bound in find on ad37279e

Coordinator, MacBook build and Studio confirmation. Against a5e7d0ec
the guarded symbol patch saved about 66% on conjunctions. Latest and
missing record reads were 10–12% slower on one Studio even after
swapping paths. Test a complete read-only find using the existing
equality and whole-number checks. Preserve first-match identity, order,
short circuit, live bindings, budgets and ordinary fallback. Require
10% on latest and missing versus the draft and recheck full Echo with
the same pinned host. A field borrowing trial saved only 0.36 ms and
scoped compact-scan marks saved 2.24 ms on turn 20. Neither is included.

### Scoped marks on shared compact scan nodes after 28c03da6

Coordinator on MacBook, one checked 20-turn host per Studio. The first
Bolty trial of bounded find cut SQLite turn 20 to 102.65 ms. Sampling
found compact scanning among the largest costs in pending checks. A
temporary mark occupying padding on a shared pair can eliminate hashing
for graph joins. Test all exits, cycles, shared tails, and invalidation
after mutation. Keep limits, scan order and the public model unchanged.
Measure whether this brings durable turn 20 below 100 ms against the
same pinned host. First five Bolty pairs yielded a 99.78 ms median with a
100.13 ms maximum. A separate capture lookup trial lacked consistent wins.

In ten further alternating pairs with reversed launch order, scoped marks
won all ten turn-20 comparisons per Studio. Medians fell 98.58 to 96.64 ms
and 102.12 to 99.55 ms. Two individual turns exceeded 100 ms on the
second machine. Six focused checks passed, including alias edits after
early returns. On a separate no-PGO comparison a retained 96-row
association list improved by 71% for get and 19% for record/get. Use
both checks as primaries with the normal 2% noise floor raised to the
median absolute A/A spread, plus the unchanged Echo and full suites.

On the MacBook, 301a3f10 improved both primaries in all five screening
pairs and in 10/10 and 9/10 fresh pairs by 58.5% and 12.6%. A/A
variation was 6.62% and 3.72%. All 889 checks passed. In the 132-case
suite, append-eight and a scope miss added 355 ns and 3 ns on repeat.
Hold this revision. The 512-row last hit took 32% longer in a separate
ten-pair repeat. On one Studio the recomputed large-key miss added
12.8% (9 µs) despite remaining under its absolute target.

The next MacBook and Studio comparison retains both primary workloads
and thresholds against the clean #332 binary. Check the projected input
spine without collecting the rows and borrow each projected head. Require
the scaling regressions to clear, including with swapped executable paths.

## Echo scaling and project PGO on 1c48e2dc

The coordinator owns the M4 Max comparison and integration. Keep Echo,
CWR and training inputs fixed. On the second Studio, measure a continuous
1,000-turn session with the experimental standard-trained host from
286b4149. The application and evaluator sources match 1c48e2dc.
This run establishes feasibility and identifies growth. It cannot qualify
the launcher or establish a reference-machine result.

The launcher investigator will test whether the existing standard training
reduces the sum of 20 warm durable request latencies by at least 10% over
the same project host without PGO. Check for stale profiles, changed
replies, lost history and build overhead. An earlier six-round exploratory
comparison found a 21.9% reduction. Adding Echo yielded a further 1.16%
median paired improvement, below the 2% minimum. Leave Echo out of training.

On the other Studio, investigate whether a search fallback around 512 rows
contributes to late turns. Check row identity, effects and miss behavior
before considering any change. Treat component results separately from
whole-turn gains.
## December 16 — Durable Echo with both reviewed fixes

On Randall’s M2 Max Studio, enabling planning on the standard PGO host (#339 at 2dee2a41 plus #354 at 37d22e28) won **one of five** alternating pairs. Median paired time increased 0.70% (7.49 ms across 20 turns). Calibration showed 0.62% median absolute variation across five identical pairs. The result missed the 2% screening floor and four-win criterion. No confirmation run or reliable regression claim.

| Median | PGO | PGO with planner |
|---|---:|---:|
| Total request time | 1075.34 ms | 1082.83 ms |
| Turn 1 | 33.65 ms | 33.77 ms |
| Turn 10 | 52.20 ms | 52.83 ms |
| Turn 20 | 75.42 ms | 75.70 ms |
| Turn 20 RSS | 37792 KiB | 37904 KiB |

Both arms first exceeded the 35 ms median budget on turn 3. All 400 replies and 20 restart checks passed including calibration. This exploratory comparison leaves the 256-response empty poll and 1,000-turn target unverified on this build.

Keep both drafts open. Next, measure index builds and reuse on durable sessions separately from timing. Compare the original planner with #354 on short searches, echo-stale-256 and Dungeon Crawler gm-original-256. Complete launcher acceptance separately on the reference machine.

[Studio samples and reproduction steps](results/studio-planner-354/README.md)

## December 16 — Why durable Echo loses indexed lookups

The 512-row index construction limit in #354 explains the drop in indexed lookups. Two diagnostic sessions on 37d22e28 plus 2dee2a41 matched through turn 45. At turn 46 only one of two builds succeeded with the original limit. Across turns 47–60 all 28 attempts failed. Raising just the construction limit to 1,024 restored all 28 builds and 1,400 probes over those turns. Recorded linear scan visits fell from 333,312 to 28,042. Both sessions passed all 60 replies and restart checks.

Even the original rule served 478 probes from 31 builds during turns 1–20. The earlier neutral timing result therefore warrants investigation of construction cost and remaining work. Both limits yielded the same history benchmark counts, with 7 builds and 3,887 probes in Echo and 4 builds and 57 probes in Dungeon Crawler.

No timing claim. The higher cap can move the failure later and the 512-cell scan limit still applies. Keep the change diagnostic only. Next count fallback after scan exhaustion and evaluate a bounded partial index that resumes scanning the uncovered tail while preserving order, identity, version checks and mutation invalidation. Repeat short-search, grant and recovery checks before timing. Standard PGO launcher acceptance remains open.

[Per-turn diagnostics and method](results/durable-diag-354/README.md)

## December 16 — A bounded prefix restores probes but misses early searches

Local candidate 91d5e4fd on 37d22e28 indexes at most 512 rows and passes matching rows in order followed by the live unindexed tail to the existing evaluator. The instrumented run used the same integration tree 4f850eb3 as the previous diagnostic, with the candidate applied. No PGO or timing conclusions.

Across durable Echo turns 47–60, 28 builds served 1,400 indexed probes, matching the 1,024-row diagnostic. Each probe checked one row. Completed unindexed scans recorded 28,042 visits. Another 182 unindexed searches exhausted the 512-cell budget, adding 93,184 visits before fallback. These visits were absent from the older completed-scan metric. Exhaustions grew from zero at turn 47 to 26 at turn 60. On turn 60 the first 13 deep scans on a new root exhausted the budget before two completed scans triggered promotion.

All 60 replies and restart passed. Both modes passed 208 focused tests each and agreed on version bounds, misses, identity and mutation up to 1,025 filler rows. Echo ordering and Dungeon Crawler grant denial passed in both modes, though those two fixtures built no index. History diagnostics produced 7 builds and 3,887 probes for Echo and 4 builds and 57 probes for Dungeon Crawler.

Next test counting exhausted nonempty scans toward promotion before falling back. Verify early deep lookups, cycles, grant changes with active indexes and short-search overhead. The prefix also adds a bounded cycle check on long inputs. Keep both drafts pending performance acceptance.

[Per-turn counters](results/partial354/README.md)

## December 16 — Count exhausted scans before ordinary evaluation

Local b8d86814 builds on 91d5e4fd. When a linear search uses all 512 cells and another row remains, record the work before returning to ordinary evaluation. Keep the two-search threshold and the 512-row prefix. The diagnostic used the same 4f850eb3 integration and probe as the previous partial index experiment.

Over durable Echo turns 47–60, exhausted linear scans fell from 182 to 50 (26 to 4 at turn 60). All 1,582 indexed searches completed within budget. Unlike the previous trace, the 28,628 linear visits already include exhausted scans. Indexed cells rose from 1,400 to 6,950 as probes began searching the live tail. Across both paths the counted cells fell from 122,626 to 35,578. These counts omit construction and ordinary evaluation. No latency claim. Another build ran during diagnostics.

All 60 replies and restart checks passed. Both modes passed 208 focused tests and the version, identity, mutation, order and grant examples. The grant example did not exercise an active index. Next measure the clean PGO integration bb71595a with diagnostics off. Check further tail growth and index invalidation on grant changes before considering a merge.

[Per-turn counters](results/early354/README.md)

### Grant check with a warm index

The short grant example above did not build an index. A separate check in 066b1889 used the long Dungeon Crawler history. Six repeated authorized reads of checkpoint zero preceded another authorized read, an ungranted latest read and an authorized latest read. Both modes returned the original items, permission-denied and the latest items in order. The planner process reported one build and six probes. This verifies per-call grant enforcement in a workload that activated the index. It does not test revocation during a call.

## December 16 — One block over 60 durable Echo requests

On an M2 Max Studio, enabling planning reduced total warm request time by 4.83% in five screening pairs and 4.91% in ten fresh confirmation pairs. Every pair favored planning. The first 20 requests took 0.33% longer in confirmation, inside the 2% floor. Turns 47–60 took 12.14% less time. No history slowdown exceeded its floor. The stale 256-response poll took 176 ms, above the 153 ms goal.

The MacBook build combined #339 at 2dee2a41 and #354 at 37d22e28 with 91d5e4fd and b8d86814. On the same standard PGO executable compare RBEL_BUILD_MODE=pgo and combined. Run benchmarks/echo-probe/conversation.py with --turns 60, --host and a fresh --out per session. Alternate AB and BA. All 40 sessions verified replies and restart. Exclude startup and restart. For each metric use the median of 100 × (1 − B/A) across pairs. Five PGO vs PGO pairs set the floor at the greater of 2% and twice the median absolute paired difference. Require four of five wins to advance and eight of ten to confirm, both above the floor. History workloads use five screening pairs each. These exploratory results compare planner modes, including all enabled rules.

[Session samples](results/early354/sessions.csv) · [Timing summary](results/early354/summary.txt) · [History samples in seconds](results/early354/history.csv)

## December 16 — A second block for the live tail

The first index extension occurred at Echo turn 54. Over turns 96–110, indexed fallbacks dropped from 225 to 56 and indexed cells visited from 472,830 to 41,517. This includes 512 cells per exhausted search and excludes index construction and ordinary evaluation. At turn 110, four of 226 indexed searches still fell back, down from 29.

Compare the preceding one-block integration with the same tree plus the second-block change (original experiment 67da16b1). Build separate standard PGO hosts, disable diagnostics and set RBEL_BUILD_MODE=combined. Use the same durable Echo probe with 110 turns. Pair 0 ran one block then two, pair 1 reversed the order. All replies and restart checks passed. Timing excludes restart.

| Warm request time | Pair 0 change | Pair 1 change |
| --- | ---: | ---: |
| First 20 | +11.33% | +7.14% |
| First 60 | +2.96% | +2.70% |
| Turns 96–110 | −43.28% | −46.25% |
| All 110 | −17.91% | −23.35% |

Turn 110 still took 641–643 ms against the 35 ms goal. The MacBook ran on battery with no noise calibration. Compare strategies in a single executable on a powered host before attributing the early slowdown to runtime bookkeeping.

[Request timings](results/second354/turns.csv) · [Instrumented search counts](results/second354/comparison.csv)

## December 16 — Isolate extension cost on the merged planner

The early slowdown did not reproduce with a runtime switch on Randall’s M2 Max Studio. Across ten alternating pairs the two-block arm took **0.047% longer** by median paired difference and won five times. Five identical one-block pairs put the floor at 2%. All 30 sessions checked every reply and the full history after restart. This isolates runtime behavior with shared code layout. It cannot rule out overhead common to both arms.

The larger change is in the baseline. Five fresh 20-turn sessions on ffa7fb75 with standard PGO and planning enabled took a median 5,811 ms total. Turns 1, 10 and 20 took 192, 280 and 415 ms by median. All five missed 35 ms on turn one. The stale 256-response poll took 242.42 ms, session reads 185.91 ms, searches 38.35 ms and the other-integration control 65.42 ms. Dungeon Crawler’s original checkpoint took 0.827 ms at 256. The earlier integration predates the vocabulary migration and used a different build. Attribution needs a separate experiment.

Use the 20-turn conversation procedure above with fresh logs. The first restart failed with an unbound len, so exclude it. All subsequent sessions used the length verifier from #367. For the local comparison build, apply the two-block change to ffa7fb75. Use a process-constant switch to skip record_probe in arm one and enable it in arm two. Hold both scan budgets at 512, use combined mode, keep counters off, and compare the exact same executable. Start each even pair with arm one, reverse odd pairs. The noise phase always uses arm one. Report 100 × (two / one − 1). Both builds used rustc 1.100.0 and nine standard training profiles excluding Echo.

- Main profile SHA-256 `1e98497bb417cee4d42548b59a4c93932a9e84ef32b8ee987ed5d4c35f066f33`
- Switch profile SHA-256 `2984d144eaeea9a683a07f5cce8d5ff7b93fe62085347272b305eadb86097d5f`

[Checked sessions](results/second354/short-refresh.csv) · [Independent history samples](results/second354/history-refresh.csv)

Keep the extension experimental until the long-session result holds on the refreshed baseline. The switch is restricted to the measurement build.

## 2026-12-16 — Scoped data visits in the character lookup guard

Assistant on M4 Max, baseline 921b3e55. During a separate late Echo profile, the lookup guard spent 409 of 2,968 samples in its graph walk. A same-binary trial replacing the address set with temporary pair marks won five of five checked 60-turn pairs (10.07% median saving, medians 32.27 s and 29.21 s). Each arm passed 260 targeted checks on M2 Max. The 20-turn trial saved 3.25% but the first empty poll comparison slowed by 3.70% at 256 rows. Excluded one interrupted pair and repeated it in full. These are exploratory results.

Test the change without a runtime switch. Keep all lookup checks and budgets, including for data shared with syntax. The primary metric is total reply time for 60 checked durable Echo turns, with restart verification. Calibrate five A/A pairs first. Require the larger of 2% or twice the median absolute paired variation, four of five wins and then eight of ten fresh wins with locations reversed. Check early replies, empty polls, history reads and Dungeon separately.

Ten additional pairs with the discovery switch showed a 0.98% stale-256 improvement (1.52% excluding the pair with another process seen between cases). The initial small regression did not repeat. At 921b3e55 the clean candidate passed 260 focused checks in both modes, both Dungeon grant comparisons and restart. A separate local program overlapped the third A/A pair. Kept the two complete pairs and the partial sample separately. Superseded this calibration when #364 changed list operations and the search fixture. Repeat the same 60-turn plan from 6752e925 on M4 Max. Keep these results separate from the prior series.

On 6752e925 both modes passed 260 checks and both executables passed original, denied and current checkpoint reads and five-turn recovery. The first baseline pair completed. AC power was interrupted during the next pair. Exclude that sample and start fresh on 00c035ae after #369 changed the workload. Keep the same predeclared primary, thresholds and controls.

At 00c035ae versus e3827598 on M4 Max, five identical pairs set a 2% floor. Scoped marks won 5/5 screening pairs (10.91%) and 10/10 fresh pairs (9.75%). Confirmation medians were 31.19 and 27.79 seconds. Turn 60 fell from 938 to 823 ms. The first reply was 6.27% slower in screening but only 0.41% slower in confirmation after swapping executable locations. Excluded and replaced four interrupted pairs across calibration and confirmation. All 40 retained sessions passed recovery. Native tests at 6834b011 on the following vocabulary revision passed 808/808 in PGO and combined on the Studio. Repeat the same gates after the vocabulary changes on main. Keep all prior samples exploratory.

## December 16 — Composite default lookups and scoped marks

A separate diagnostic at ae9a7ec0 counted 633 live calls to the projected comparison in ten replies, excluding 3,790 setup and restart calls. On M2 Max, 709f1c60 used the existing guarded binary lookup for keys of two to four symbols or short texts and up to 128 rows. With PGO and planning held fixed, switching on this rule alone saved 7.61% over 20 turns in five of five alternating pairs, with a 16.28% gain at turn 20. The first 60-turn pair saved 12.06% but the gain disappeared at turn 44.

Test a 512-row bound at 882898b6 alongside scoped marks. Predict at least 10% improvement over 60 durable replies. Preserve first row identity, a live read of every compared field, mutation, custom comparators and ordinary fallback. Use the same five calibration, five screening and ten fresh confirmation pairs. Recheck gm-original-256 first because the previous separate marks comparison lost 4.41% on that control. Keep short searches and grants, restart, mutation and both native modes as independent checks.

### Combined lookup comparison on e4ccdd10

With standard PGO and planning enabled on both sides, the MacBook compared e4ccdd10 with 88f74939. Five identical-build pairs set a 2.38% floor. The candidate won five of five screening pairs (24.43% median reduction over 60 durable replies) and the first eight independent confirmation pairs (24.69%). The first 20 replies improved by 8.59% in those eight pairs. Each retained session verified 60 replies and recovery after restart. Exclude interrupted pairs and repeat them in the same order.

Three preliminary history pairs put the candidate stale poll at 226.75 ms and the original Dungeon Crawler checkpoint at 0.77 ms for 256 rows. The stale poll remains above 153 ms. These measurements precede the subsequent vocabulary changes and second index block. They do not measure the merged combination.

## December 16 — Pair construction in recursive maps

The log encoder uses a closed helper that calls `bel/join` with its arguments reversed. The existing map compiler recognizes `bel/cons`. Check the live helper body and primitive before choosing the order of the two results. Preserve source evaluation order and decline when the helper captures values, repeats an argument or no longer calls the primitive.

On eb00a23e, compare the old fallback, a direct check for the canonical prepend definition and the general plan in one standard PGO host. Use separate diagnostics for the private recursive function and verify recovery. Predict over 10% less time for 20 durable replies. Calibrate with five identical pairs, screen five alternating comparisons with history controls and confirm over 60 replies in ten fresh pairs. Use the larger of 2% and twice the median absolute paired difference as the floor. Require at least four screening and eight confirmation wins. Keep Echo and CWR unchanged.

### Echo results for PR #380

[PR #380](https://github.com/getworkloop/coworker-protocol/pull/380) merged as `8e89a281`. A separate standard PGO build based on `eb00a23e` selected the old fallback, direct prepend check or general plan. Echo stayed out of training. The selector was absent from the merged patch.

| Durable replies | Old median | General plan median | Median paired saving | Wins |
| --- | ---: | ---: | ---: | ---: |
| 20 | 5.07 s | 1.42 s | 71.62% | 5/5 |
| 60 | 26.36 s | 9.69 s | 63.35% | 10/10 |

Median turn 60 fell from 757 to 326 ms. The direct check took 1.44 s for 20 replies. Its 1.92% paired difference from the general plan fell below the 8.04% calibration floor. All 45 retained sessions verified recovery. Two interrupted comparisons were replaced.

Treat these as historical measurements. Power state was unverified for the comparison. The operator reported Low Power Mode during follow-up work on the MacBook. A separate short Echo history check showed a 9.5% slowdown over seven pairs that varied with run order. That result is inconclusive. Repeat the [power checks and calibration](experiment-protocol.md#schedule-the-machines) on current main before drawing conclusions about merged performance. The 1,000-turn goal remains open.

## Guarded tag filtering across long histories

Echo's response search uses a pair alias and a composed second-field
accessor. Check their live definitions before rejecting rows. Leave possible
hits to the callback, including all current resource and permission checks.
At the 512-row limit resume at the first unchecked row. Restarting the search
instead raised turn 60 from 335 to 492 ms in the initial trial.

On 16637810 with the experimental selector, the Studio ran five alternating
pairs of 60-reply Echo conversations in combined mode on the same PGO binary.
With direct filtering and continuation, median total time fell from 10.274 s
to 7.430 s and median turn 60 from 340 to 244 ms. Paired savings in order
were 27.36%, 27.63%, 27.79%, 27.31%, and 27.76%. All ten histories recovered
after restart. The separate tag index added only 0.01% in the 20-reply
screen. Keep direct filtering and continuation alone. These timings describe
the prototype before removing instrumentation and rebasing.
