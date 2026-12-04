# Evaluate a private conjunction directly

On main revision `286f256`, a named private `and` with at least two operands invokes its transformer, constructs an `if` expression, and invokes that transformer before evaluating the first operand. For two through twelve operands, the candidate enters the existing branch evaluator directly when both live transformers are certified and the VM is below the native depth limit. The truthy branch still evaluates a fresh `and` suffix in the caller’s environment. Direct calls to the transformer retain their observable syntax and pair identity.

## Full Dungeon replay

The two optimized executables used the same generated Rust, startup images, and arm64 Rust toolchain. The first pair primed the runs. Five measured pairs followed in alternating order. Each move starts at terminal submission and ends at the next rendered prompt.

| Phase | Baseline median | Candidate median | Median saving within pairs |
| --- | ---: | ---: | ---: |
| Prebuilt REPL to first prompt | 19 ms | 20 ms | 0 ms |
| Load adventure | 13.173 s | 12.790 s | 375 ms |
| Examine bell | 149 ms | 144 ms | 6 ms |
| Leave crypt | 161 ms | 157 ms | 6 ms |

Bell saved 12, 4, 12, 6 and 3 ms across the five pairs. Exit saved 3, 6, 9, 16 and 4 ms. All twelve processes returned the expected four prompts and matched every submitted form and rendered output from the frozen replay. The harness stopped the processes on EOF timeout after the final measurement. The driver recorded zero provider calls. Both warm moves remain above their 20 ms target. [Exact samples and binary hashes](moves.json) · [Per-process records](pairs/)

Separately instrumenting the corrected candidate counted **6,779 direct stages on bell and 7,257 on exit**, including 2,582 and 2,805 recursive stages. Adventure load entered the direct path 569,091 times. The only declines on the two moves were single-operand calls. Diagnostic elapsed times are excluded from the table. [Admission counts](admissions.json) · [Count-only replay](observer-replay.json) · [Observer changes](observer.patch)

## Prepared calls and behavior checks

The prepared two-operand call with a truthy first operand measured 1,134 → 469 ns. The median within-pair reduction was 58.6%. The one-operand control measured 336 → 329 ns. Calling the transformer itself measured 239 → 238 ns. With a caller-local replacement for `if`, the median rose from 978 to 987 ns. [All 18 prepared cases](prepared.json)

All 234 optimized native tests passed. Seven focused tests passed on native and WASI with ahead-of-time compilation enabled and disabled. They check short-circuit side effects, consumption of mutable operand expressions, rebinding during evaluation, registry mutation, and depth limits. A separate restored image points the `and` descriptor at an unrelated native transformer with the same arity. That test checks both the substitute’s result and zero admissions to the direct path. [Native suite](native-full.log) · [Native fallback](native-disabled.log) · [WASI enabled](wasm-enabled.log) · [WASI fallback](wasm-disabled.log)

An optimized build without startup images compiled, returned the expected router usage, and evaluated two private conjunctions through the bootstrap core. One returned the final operand and one short-circuited a missing variable. A separate attempt to run the full source-only public CLI `--eval` reached its 150-second limit before returning a value. [Private fallback smoke](no-image-core.log)

Five alternating pairs over 83 document cases passed all 830 expectations. No previously met target was missed and no median regression exceeded 10%. The largest adverse median was the first public association-list lookup at 708 → 750 ns (+5.9%, overlapping ranges). The checked REPL submission measured 23.016 → 23.476 ms, above target on both builds. Fresh native CLI startup measured 12.869 → 13.118 ms. All seven CLI cases in the 20 ms tier met their targets. [Workload samples](workload-samples.json) · [Per-case comparisons](workload-analysis.json)

The official launcher comparison timed `nix develop -c ./coworkers/bin/rbel` through the first real terminal prompt from two clean Git checkouts. Each build had its own primed executable cache. Medians were 0.900 s on main and 0.904 s on the candidate, with overlapping ranges and both below the one-second target. [Launcher samples](startup-samples.json) · [Summary](startup-summary.json)

## Reproduce the comparison

Build the optimized baseline from `286f256` and the candidate from this change with the repository’s pinned development shell. Keep the binaries in a scratch directory under different names. Copy the existing [paired replay runner](../private-scope-reuse/paired-replay-short-shutdown.py) and its [PTY driver](../private-scope-reuse/replay-prebuilt-short-shutdown.py) into the same directory. From the baseline repository root, run the paired script with a new output directory name, the candidate binary name and the baseline binary name, in that order. For the prepared conjunctions, run each executable with `--benchmark` and the absolute path to the [fixture](prepared.rbel.md).
