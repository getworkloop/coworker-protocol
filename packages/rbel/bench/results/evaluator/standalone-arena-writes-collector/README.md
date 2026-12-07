# First-call costs in standalone compiled Bel

On the opt-in compiler at `fa58eeabc4ea`, Node ran the recursive collector in **0.24 ms** on its first call with eager Wasm compilation and **1.20 ms** with its default settings. Both ran in **0.13 ms** once warm. The compiler experiments produced a smaller improvement for printing and a slowdown for fractions. We kept the compiler checkpoint and the existing engine default. [Paired measurements, counters, ranges, and Wasm hashes](measurements.json)

Each program calls its Bel functions directly. We timed the first invocation after VM initialization in fresh Node v26.12.0 processes on an Apple M4 Max, with seed 0 and 4,194,304 initial guest pairs. Output verification ran outside the timer. Arena and diagnostic write comparisons used all six orders of three variants. The clean write-guard comparison alternated eight pairs. The collector comparison used twelve trials per variant. The decision threshold for a compiler change was a 25% reduction in first-call time and a benefit for independent user code. [Evaluator performance runbook](../../../../../../memos/runbooks/rbel-evaluator-performance.md)

## Temporary pair capacity

Each table entry gives the first-call and warmed median in milliseconds. The setting changes an arena private to a compiled attempt. The Wasm module’s private memory grew by 128 KiB at 8,192 slots and by 384 KiB at 16,384 slots relative to the checkpoint.

| Program | 4,096 slots | 8,192 slots | 16,384 slots |
| --- | ---: | ---: | ---: |
| `(+ .05 (/ 19 20))` | 57.59 / 50.37 | 72.64 / 65.03 | 59.46 / 51.57 |
| User function with caller-supplied fractions | 59.01 / 50.09 | 72.72 / 64.07 | 60.49 / 51.42 |
| `(< 'apple 'apply)` | 27.30 / 17.94 | 25.49 / 16.40 | 25.39 / 16.50 |
| Three-way `swap` | 8.44 / 2.61 | 8.45 / 2.55 | 8.52 / 2.56 |
| Ten seeded digits | 0.62 / 0.13 | 0.61 / 0.12 | 0.60 / 0.13 |

The fraction peaked at 13,103 temporary pairs. With room for all of them, 41 attempts exhausted their step allowance and three reached the 256-frame limit. Those three stacks contained 723 calls to `map`. The user function showed the same sequence of limits and returned both expected fractions when called with different arguments. Symbol comparison peaked at 7,256 pairs. Its 29 depth-limited stacks contained 1,780 calls to `pos`. The stack probes reproduced the discarded-step counts from the capacity trials. Keep the 4,096-slot arena. The next compiler experiment should test whether a list traversal can finish with fewer nested evaluator frames. Both `map` and `pos` do work after the recursive call returns. [Bel map](../../../../literate/bel.rbel.md#L1529) · [Bel pos](../../../../literate/bel.rbel.md#L4906)

## Early fallback for writes

Both printing examples reached `xar` on a pair owned by the guest after doing 736,680 speculative steps across 18 attempts. Replaying a trace that knew which attempts would fail let each call fall back to the ordinary evaluator at entry. The practical guard could learn an argument position after observing an expensive failed write and could try the compiled path again periodically. The two comparisons used their own matched baselines.

| Program | Trace disabled → perfect replay, first | Checkpoint → practical guard, first | Checkpoint → practical guard, warm |
| --- | ---: | ---: | ---: |
| `record` with three `pr` calls | 44.92 → 28.53 ms | 44.56 → 36.63 ms | 36.05 → 28.30 ms |
| `prs` | 44.33 → 28.61 ms | 44.45 → 36.76 ms | 35.46 → 28.39 ms |

The practical guard saved 18% on first calls. It skipped ten attempts per printing call. Falling back earlier exposed additional inner calls, and 14 attempts still reached an external write. Each print returned the expected characters. The independent helper updated a caller-owned pair through an alias exactly once per call. The guard skipped zero attempts in that helper. A private mutation in another branch of the same function still compiled after repeated external writes. The clean guard took 2.65 ms on warm standalone `swap` against 2.61 ms at the checkpoint, within the paired variation. Guest allocations matched for both prints, both mutation branches, `swap`, and the seeded digits. We kept the guard as an experiment.

## Recursive collector and engine startup

The collector produced 135 temporary pairs and published 101 of them in one successful compiled attempt. Publishing the result took 0.013 ms. Timing the 135 pair stores individually gave 0.015 ms in total, below the 0.019 ms calibration for adjacent clock reads. The inclusive evaluation took 0.64 ms with coarse clocks. The separate phase probe measured 0.071 ms preparing the attempt. The uninstrumented collector took 1.232 ms on its first call and 0.129 ms warm in this series. Copying the returned graph accounts for little of the 0.232 ms gap.

A separate comparison used the **same uninstrumented Wasm binary** under two Node settings. Timing began after reading the bytes. The last column runs from Wasm module creation through decoding the first checked result. Component medians are computed independently.

| Node configuration | Module creation | VM creation and initialization | First collector call | Warm call | Through first result |
| --- | ---: | ---: | ---: | ---: | ---: |
| Default | 2.52 ms | 316.50 ms | 1.204 ms | 0.130 ms | 320.60 ms |
| `--no-wasm-lazy-compilation` | 24.19 ms | 264.45 ms | 0.238 ms | 0.132 ms | 289.76 ms |

All twelve eager first calls beat their paired controls. Each run reproduced the complete seeded result and the following eight coin flips. Eager compilation also moved first-call ten-digit generation from 0.58 to 0.20 ms and standalone `swap` from 8.48 to 5.50 ms. Fractions still took 54.36 ms and printing with `prs` took 40.02 ms. Report the engine mode separately when comparing a first call with the 1 ms target.

## Reproduce

Use the checkout at `fa58eeabc4ea31935e31828e33fe45348364939c` and the opt-in compiler toolchain. From `packages/rbel`, the following commands build the programs and run the three comparisons. The replay kit contains the Bel sources, diagnostic patches, Node drivers, and the assertion that checks mutation through an alias. Its frozen relative import path preserves the source labels embedded in Wasm. [Replay kit](replay.tar.gz) · [Compiler toolchain](../../../../experiments/compiled-call-chains/README.md#build-and-measure)

```sh
work=$(mktemp -d)
tar -xzf bench/results/evaluator/standalone-arena-writes-collector/replay.tar.gz -C "$work"
python3 "$work/replay/build.py" "$PWD" "$work/run"
python3 "$work/replay/run.py" "$work/run" all
```

Select `capacity`, `writes`, or `collector` in place of `all` for a single experiment. Each suite writes its samples under the run directory.
