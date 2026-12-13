# PTY shutdown comparability · 13 December 2026

**Keep the original driver for acceptance.** The draft removes the timeout in both paired comparisons. Current main’s full suite moved from 19 to 20 ms for examine_bell, crossing its strict target. The predeclared timing equivalence checks also failed to establish comparability. The study cannot attribute the cause to the driver. Preserve the historical anchor and record this diagnostic separately. No baseline or policy changed.

## What changed and what stayed fixed

A uses the original replay driver. B uses the isolated drain-and-reap draft. Their first 3,929 bytes through the Ctrl-D write match. The two native executables are the original, hash-checked M4 Max releases. Within each comparison only the post-Ctrl-D driver suffix changes. Each private B tree is a diagnostic derivative, never a frozen or clean-main baseline. See [the design](PLAN.md), [hashes](copies.json), [original inputs](originals.json) and [all computed values](analysis.json).

| Input | Original Git commit | Private B tree | Native SHA-256 |
| --- | --- | --- | --- |
| #213 | `31fdaf4391196f55c854ac314e8bf0b8275a8462` | `2216307faa2cc6d52afadec3801c15d88fb8e85c` | `78530feae3d91aa878bf2dfe099a82d9d57604cb47bd9518ae6d170bcbd5d1c2` |
| Main after #229 | `b6f76fd2c2b6ac91516026a56b79107ad4d33901` | `f5b1fb357aa5a997eaffab9c69e642dad75b0376` | `3018d32a38f642545872e8585542ae5082a28ceb3768b49d64d3f5665cfacb21` |

The first setup stopped on a misspelled private metadata key before timing. The corrected setup and the [initial error](setup-failed-0/error.txt) are separate. The [standalone run](trial-1/sessions.jsonl) completed 104 sessions. Its [first #213 suite](trial-1/frozen/suite-A/stderr.txt) failed the observer socket test before any suite replay because the study temporary directory was too long. After that lock context exited, the same standard lock was reacquired for the [separate cadence group](RESUME.md). The [specific test](trial-2/socket-control.log) and all four correctness checks passed with equal 49-byte temporary roots. All four suites then produced complete reports. No failed result entered a median.

## Time after the final prompt

For each fixed binary, the first two columns show the paired median saving A minus B over ten fresh alternating confirmations after swapping locations. Parentheses show the second and ninth ordered savings, a nominal 97.85% median interval under independent continuous pairs. The main observation starts at receipt of the driver's flushed final phase line and ends on driver exit. It includes evidence writing and parent scheduling. The cross-check subtracts the four rounded phase durations from process wall time. Full suite totals include correctness and all other workloads.

| Input | Observed post-prompt saving | Wall minus phases | Suite A | Suite B | Suite A minus B |
| --- | ---: | ---: | ---: | ---: | ---: |
| #213 | 10.0120 s (10.0101–10.0196) | 10.0125 s (10.0045–10.0173) | 223.49 s | 164.80 s | 58.69 s |
| Main after #229 | 10.0173 s (10.0053–10.0195) | 10.0165 s (10.0059–10.0199) | 206.54 s | 152.70 s | 53.84 s |

- A had 64 replays. All reported the ten-second shutdown timeout. The original driver omits the raw tail and child return status.
- B had 64 replays. All reached EOF, captured the expected 83 bytes including the stty diagnostic, exited with child status zero and needed no forced cleanup.
- All 128 records passed phase, submission, rendered REPL text, checkout, completion and zero-provider-field checks. 0 had a launcher preamble. The driver sets the provider field to zero. No provider instrumentation was added.
- No persistent new study process was detected at group checks. Four pre-existing sleeping RBel processes were left alone. macOS background activity was present. See [standalone host checks](trial-1/host.jsonl) and [suite host checks](trial-2/host.jsonl).

## Timed phases and order

The paired change is 100 × (B − A) / A. Positive values indicate a slower B. AA and BB are slot 1 relative to slot 0. AB and BA split confirmation by execution order. The interval expands the second and ninth paired changes using ±0.5 ms per rounded reading. All controls, screen, confirmation, both confirmation orders and interval endpoints must lie within ±5% for this diagnostic. Serial correlation, few pairs, quantization and background work limit inference. A median within bounds alone cannot establish equivalence.

### #213

| Phase | A / B medians (ms) | AA | BB | Screen | Confirm | AB | BA | Adjusted interval | Outside margin |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| startup | 773.5 / 768 | -1.89% | +1.68% | +0.91% | -1.09% | +1.43% | -2.72% | -3.79% to +1.72% | None |
| load_prepared_adventure | 1635.5 / 1637 | -0.37% | -0.49% | +0.18% | +0.27% | +0.49% | -0.12% | -0.30% to +0.91% | None |
| examine_bell | 47 / 47 | -2.13% | +0.00% | +2.13% | +0.00% | +0.00% | +0.00% | -4.21% to +4.49% | None |
| leave_crypt | 52 / 52.5 | +0.00% | +0.00% | +0.00% | +0.00% | +0.00% | +0.00% | -5.61% to +5.94% | interval_low, interval_high |

Timing after each preceding driver, in ms. These descriptive medians include all non-prime sessions within this reference. Phase order is startup, load, bell, exit. The predecessor groups are not randomized separately.

- A after A was 774 / 1625.5 / 46 / 52. A after B was 775 / 1640 / 47 / 53.
- B after A was 776 / 1639 / 46 / 52. B after B was 768 / 1640 / 47 / 52.5.

The ten matched confirmation pairs saved a combined 100.142 seconds after the prompt. Projecting the median to six sessions gives 60.07 seconds. The suite wall difference above is directly measured.

### Main after #229

| Phase | A / B medians (ms) | AA | BB | Screen | Confirm | AB | BA | Adjusted interval | Outside margin |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | --- | --- |
| startup | 824.5 / 818.5 | +0.85% | -0.61% | -1.33% | -0.79% | +1.47% | -1.93% | -2.06% to +1.71% | None |
| load_prepared_adventure | 790 / 793 | +0.25% | -1.00% | -0.77% | +0.00% | +0.00% | +0.00% | -0.63% to +1.41% | None |
| examine_bell | 19.5 / 20 | +0.00% | +0.00% | +5.26% | +0.00% | +0.00% | +5.26% | -9.76% to +10.81% | screen, BA, interval_low, interval_high |
| leave_crypt | 22 / 22 | -4.55% | +0.00% | +0.00% | +0.00% | +0.00% | +0.00% | -8.89% to +9.76% | interval_low, interval_high |

Timing after each preceding driver, in ms. These descriptive medians include all non-prime sessions within this reference. Phase order is startup, load, bell, exit. The predecessor groups are not randomized separately.

- A after A was 824.5 / 789.5 / 20 / 22. A after B was 826 / 792 / 19 / 22.
- B after A was 829 / 791 / 20 / 21. B after B was 815 / 794.5 / 20 / 22.

The ten matched confirmation pairs saved a combined 100.150 seconds after the prompt. Projecting the median to six sessions gives 60.10 seconds. The suite wall difference above is directly measured.

## Full suite cadence

Each arm used the unedited prebuilt suite, including one correctness run, one PTY warmup and five samples of each of 130 workloads. #213 ran A then B and current main ran B then A. There is only one full suite per arm for each reference. Keep these observations separate from the standalone confirmations. They cannot establish a causal slowdown or clear a flagged case. Raw rows remain under [trial-2](trial-2). File-write spacing indicates cadence, including all work between adjacent replay saves.

### #213

Median intervals between replay writes were 24.601 s for A and 14.930 s for B. The comparison found 3 slowdowns above 10%. No workload newly missed its target. The Dungeon objective is strictly below 20 ms for each move. All four phases and correctness appear alongside any flagged workloads.

| Workload | A median [range] | B median [range] | Change | Reason to review |
| --- | ---: | ---: | ---: | --- |
| startup | 0.775 [0.769–0.798] s | 0.803 [0.795–0.813] s | +3.61% | — |
| load_prepared_adventure | 1.618 [1.606–1.637] s | 1.658 [1.643–1.668] s | +2.47% | — |
| examine_bell | 46 [45–47] ms | 47 [45–49] ms | +2.17% | — |
| leave_crypt | 50 [50–52] ms | 52 [51–55] ms | +4.00% | — |
| correctness | 86.95 s | 86.48 s | -0.54% | — |
| public-get-first-id | 959 [667–1291] ns | 1125 [667–1583] ns | +17.31% | over 10% |
| public-get-last-default | 1.708 [1.666–2.291] µs | 1.917 [1.791–2.291] µs | +12.24% | over 10% |
| repl-checked-submission | 8.39462 [7.99008–8.57746] ms | 9.24521 [8.4025–10.0561] ms | +10.13% | over 10% |

### Main after #229

Median intervals between replay writes were 21.174 s for A and 11.335 s for B. The comparison found 6 slowdowns above 10%. One workload newly missed its target. The Dungeon objective is strictly below 20 ms for each move. All four phases and correctness appear alongside any flagged workloads.

| Workload | A median [range] | B median [range] | Change | Reason to review |
| --- | ---: | ---: | ---: | --- |
| startup | 0.822 [0.816–0.836] s | 0.845 [0.812–0.859] s | +2.80% | — |
| load_prepared_adventure | 0.789 [0.782–0.794] s | 0.799 [0.796–0.801] s | +1.27% | — |
| examine_bell | 19 [19–20] ms | 20 [19–22] ms | +5.26% | new miss, outside ±5% |
| leave_crypt | 21 [21–22] ms | 22 [21–23] ms | +4.76% | — |
| correctness | 88.27 s | 92.74 s | +5.06% | — |
| bel-append-eight | 1.5 [1.459–1.917] µs | 1.667 [1.334–1.709] µs | +11.13% | over 10% |
| bel-catch-throw | 292 [250–292] ns | 333 [291–334] ns | +14.04% | over 10% |
| bel-nof-rand-ten | 55 [49.083–59.167] µs | 63.709 [52.916–85.958] µs | +15.83% | over 10% |
| bel-put-comparator-dynamic | 38.387 [37.179–42.462] µs | 42.308 [39.088–50.608] µs | +10.21% | over 10% |
| json-decode-string-1 | 388.179 [382.754–463.629] µs | 428.671 [397.413–451.558] µs | +10.43% | over 10% |
| public-get-first-id | 1000 [959–1042] ns | 1125 [959–1250] ns | +12.50% | over 10% |

## Disposition

No adoption from this study. Prioritize an order-balanced, pace-matched investigation of the flagged documents and higher-resolution comparison of the move timings if further work is authorized. The ±5% criterion here is diagnostic only. Acceptance retains its original correctness, target, paired repeat and cumulative rules. The original driver and #213 remain canonical. Rollback of an isolated trial consists of selecting A again. Any future adoption needs explicit comparable-reference review, a separately versioned record and a reversible change. Keep previous evidence intact.
