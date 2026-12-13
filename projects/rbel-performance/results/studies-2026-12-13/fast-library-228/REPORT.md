# FastLibrary declines at dispatch_applylit · December 13, 2026

**Negative. Stop after the first five pairs.** The entire 582 nil returns in a complete schema decode took 2.814 ms (2.745–2.828), or 6.57% of the new Studio control. The 10% discovery screen was 4.2822125 ms. Even this deliberately generous bound includes required work. No single avoidable class is large enough. This screen makes no acceptance decision.

## Measurement and checks

Live remote main matched `a93c68afc54ed10d060f0623a3da503f1a52e52d` (#228) before setup. Both fresh Studio copies were pinned to this revision and tree `ddd1d4c386c867a7b14c2773b87c4bc670a36b41`. The clean checkout remained on main. Only the isolated probe copy received the temporary patch (local only, `fast-library-228/studio/diagnostic.patch`). No draft or runtime optimization was incorporated.

The M2 Max Studio ran the pinned Nix shell with Rust 1.100.0, AC power, no thermal warnings and the shared measurement lock. No other build, benchmark or profile ran on the host during measurement. The [clean](studio/control-preflight.txt) and [paired](studio/screen-2-preflight.txt) preflights reported 87.70% and 85.53% idle. Clean and probe were both fresh standard builds. See the [manifest](studio/build/manifest.json), [control record](studio/control/record.json) and [design](studio/control/design.json). No M4 measurement was used.

The benchmark checked the original expected value before timing. The prepared fixture includes its final LF, 1,785 bytes, SHA-256 `5f4227f0aecfd49e4834aaf98369b1d715f4d0d57e03122c110052c384b0374c`. Complete Bel equality including timestamps passed twice on each build. Separate assertion runs with the recorder on reproduced the ordered outcomes, target classes, reasons and routes. These runs were excluded from timing. The first [driver attempt](studio/screen.log) stopped on a missing Python import before any pairs started. Corrected driver (local only, `fast-library-228/stage2.py`) and [completed run](studio/screen-2.log) used a fresh directory. No interrupted samples entered the results.

| Public decode | Clean median ms (range), five samples | Declines / successes per call | Entire decline time ms | % of clean | Excluding nested execution, ms | Warm preparation, ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Schema](studio/control/schema-clean.txt) | 42.822125 (42.687208–42.982667) | 582 / 984 | 2.814091 | 6.57% | 2.038110 | 0.677498 |
| [Plain](studio/control/plain-clean.txt) | 42.673250 (42.634666–43.263958) | 575 / 967 | 2.670786 | 6.26% | 1.912497 | 0.662789 |
| [One field](studio/control/micro-clean.txt) | 2.139133 (2.131013–2.223879) | 39 / 62 | 0.177142 | 8.28% | 0.142638 | 0.078130 |

All counts were stable. The recorder saw zero recursive entries at this specific call site, zero site calls under `fold_call_group` and zero errors. Other routes to `fast_library` were excluded. One-field batches were divided by ten. The time columns are progressively narrower views.

## How much of a decline might be avoidable?

Only the `Primitive::FastLibrary.call` in `dispatch_applylit` was timed, including argument clones and primitive entry. Timing ended before any fallback or use of the result. An outer `Ok(Value::Nil)` was a decline. A successful wrapper containing a Bel nil was a success. Success, nil and error outcomes were separated before attribution. No values, references or addresses were retained.

The meter switched between non-overlapping phases. It excluded nested execution as a whole, including evaluator calls, region compilation, projected callbacks, activation trials and local map or other helper execution. Every recorded interval reconciled exactly before taking medians. On schema, the instrumented whole took 44.103 ms. Of this, 33.031 ms lay outside the site, 8.278 ms was successful work and 2.814 ms was spent in nil returns. Medians were computed independently.

| Disjoint part of a nil return | Schema ms | Interpretation |
| --- | ---: | --- |
| Nested execution | 0.776 | Includes required or potentially effectful calls. Excluded. |
| Cold or effectful preparation | 0.058 | One failed map predicate installed seven new syntax watches and a region template, also visiting 399 watched cells. All non-execution time in that call is protected. |
| Guards and admission | 1.227 | Includes dynamic lookup, dependency checks, compact scans, activations and ordinary cleanup. Excluded. |
| Primitive entry and exit | 0.069 | Includes character lookup and boundary overhead. Excluded. |
| Remaining warm preparation | 0.677 | A 1.58% ceiling across several reasons. Some live validation and observer cost remain here. |

The cold call was the only observed direct effect among schema declines. No new watch or tracked effect appeared on plain or one field. Direct watch changes, character writes, region revision changes, template and limit installs, canonical mask fills and printer or stream setup were marked. The effect counters cover these sites only. A warm visit alone does not prove reversibility. All original guards, writes, watches and fallback ran normally.

| Terminal reason | Schema count | Gross ms | Excluding nested work, ms | Remaining warm preparation, ms | Plain count | One-field count |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Region preparation and activation both declined | 182 | 0.865 | 0.489 | 0.250 | 177 | 20 |
| Prepared region failed lookup guard | 91 | 0.709 | 0.674 | 0.283 | 91 | 7 |
| Predicate could not be admitted | 54 | 0.402 | 0.370 | 0.142 | 52 | 2 |
| Traversal, supplied-argument and activation route declined | 91 | 0.307 | 0.110 | 0 | 91 | 10 |
| Compact scan then activation declined | 55 | 0.273 | 0.151 | 0 | 55 | 0 |
| Compact guard declined | 103 | 0.230 | 0.214 | 0 | 103 | 0 |
| Prefix guard declined | 6 | 0.010 | 0.010 | 0 | 6 | 0 |

**Smaller signals.** The largest remaining class was preparation before the lookup guard, 0.283 ms (0.274–0.293) across 91 calls, about 3.11 µs each and 0.66% of full decode. Plain showed 0.286 ms across the same 91 calls. A different class spent 0.250 ms preparing regions that declined before activation also failed. Neither result warrants bypassing preparation. Across the entire nil population compact checks alone took 0.579 ms, already represented in the table. On the success side, 99 public region calls had 1.225 ms in combined guard and admission work. These are required checks until proven otherwise.

## Observer uncertainty and decision

Each set used fresh processes in alternating order, identical document IDs and verified same-length sibling paths. Positive B−A means the probe was slower. Percentage and millisecond summaries use the median within-pair difference, with five pairs per stage.

| Workload | A/A median absolute variation | B−A ms (range) | Paired overhead |
| --- | ---: | ---: | ---: |
| Schema | 0.516% | +0.012 (−0.194 to +1.942) | +0.027% |
| Plain | 0.477% | +0.408 (−0.410 to +1.108) | +0.942% |
| One field | 0.497% | +0.016 (−0.010 to +0.033) | +0.751% |

The clock's smallest positive difference was 41 ns. The median empty interval was zero at this resolution. The net difference includes code layout, timer calls and other variation. An individual schema pair was 4.56% slower with the probe. No overhead correction was applied. Even charging the largest observed probe advantage of 0.194 ms entirely against the largest gross nil observation gives 3.022 ms. This sensitivity check is not a confidence limit. The first bound was conclusive, so no swapped repeat was run. Sub-millisecond savings remain unproven.

**Recommended decision.** Close nil-return optimization. If another diagnostic is assigned, measure exclusive `run_step` dispatch overhead outside both the measured site and call groups, separating native or compiled execution and state destruction. The 33.031 ms outside this site includes other evaluator paths, including groups. It cannot be attributed to dispatch or combined with old sample counts. The largest measured success class here was 767 ordinary helper returns taking 2.326 ms including their required execution.

Both timing hosts and main are released. The M4 stayed unused. The two Dungeon target losses and the #227 decision stand. No implementation, acceptance, parity claim, PR or CI change followed. #229 was excluded.

## Evidence

- [Raw schema pairs](studio/screen-2/schema/pairs.jsonl) and [events](studio/screen-2/schema/pairs.err), [plain](studio/screen-2/plain/pairs.err), [one field](studio/screen-2/micro/pairs.err) and [clean A/A](studio/control/schema/noise.jsonl).
- Complete [clean checks](studio/control/output/checks.json) and [probe checks](studio/screen-2/output/checks.json). The active assertions and their logs are under `studio/screen-2/`.
- [Summary](studio/attribution.json), [per-sample rows](studio/observations.json), replay (local only, `fast-library-228/analyze.py`) and [replay output](studio/analysis.log). The analyzer verifies input hashes, IDs, alternating pairs, build identities, outcome sequences, phase sums and native elapsed times. Run `python3 -B analyze.py` from this folder to replay the saved files without invoking the evaluator. The embedded target and route labels reflect the terminal branch. For example, successful early map returns retain the initial `shape` label and are distinguished by outcome and target.
