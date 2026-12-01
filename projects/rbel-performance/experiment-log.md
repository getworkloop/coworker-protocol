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

**Next experiment.** The private [`proper` definition](../../areas/rbel/bel.rbel.md#L2311) tests each list cell with `(or (no x) (and (pair x) (proper (cdr x))))`. Try expressing that fixed logic once in Bel using lazy branches. Evaluate `no` once, preserve its exact truthy return value, and call the installed pair predicate and recursive binding on the other path. Keep the dynamic expansion path for replaced control operators. This aims to avoid building fresh control syntax at every cell while preserving the evaluator’s extension behavior. The profile measures the opportunity. A speedup still needs a trial.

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

**Decision.** The behavior gate stopped the full benchmark run. Two regression checks in the regular [language test suite](../../areas/rbel/tests.rbel.md#proper-list-checks) preserve truthy value identity and observe a control operator replaced during the same call. The counter reproducer runs separately because it edits the installed transformer’s source. Future work on this site can measure the cost of constructing a fresh expansion while preserving each invocation.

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
