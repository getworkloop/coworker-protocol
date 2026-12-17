# Compiled private symbol tree scan

The baseline is merged #90 at `3234b19bb0a7ddf651c0def386fa06aa36d054b0`. The original provider-free Dungeon moves were timed from real submission through the next prompt. The excluded prime and all five alternating warm pairs reproduced the frozen submissions and rendered output in all four phases.

| Phase | Baseline median | Candidate median | Median paired saving |
| --- | ---: | ---: | ---: |
| Examine bell | 124 ms | 113 ms | 11 ms |
| Leave crypt | 135 ms | 126 ms | 10 ms |
| Load adventure | 10.430 s | 10.231 s | 215 ms |
| Direct-binary initial prompt | 19 ms | 19 ms | −1 ms |

Bell saved 12, 7, 16, 2 and 11 ms within the five pairs. Exit saved 11, 6, 15, 1 and 10 ms. Both moves remain above the 20 ms goal. [Raw transcripts and pair measurements](moves/paired-savings.json) · [Release executable identities](executables.sha256)

The compiler recognizes the authored private identity membership scan and emits a bounded car-before-cdr traversal. The plan is attached only to a matching protected closure. It checks the protected live dependencies before running, and declines on non-symbol queries, opaque cells, more than 16 pending left branches or more than 256 visited values. The original evaluator handles declines. Focused tests verify early and late matches, fallback for deep and cyclic trees, order across opaque input, and live and restored rebinding.

A separate #90 observer found one repeated 211-value miss shape in 59 bell roots and 54 exit roots. The prepared fixture reconstructs the captured pair topology and atom values before timing. This primary improved 137.753 → 1.371 µs (99.0%). The early hit improved 0.972 → 0.109 µs. An independent candidate observer admitted all 1,395 load, 63 bell and 57 exit scans and reproduced the frozen transcripts. Compared with the corresponding baseline observer, the compiled plan avoided 261,464, 12,502 and 11,424 recursive generic calls in those phases. [Exact observed fixture](prepared-observed.rbel.md) · [Prepared pairs](prepared/summary.json) · [Baseline root counts](baseline-observer-summary.json) · [Candidate admissions](candidate-admission-summary.json)

All 255 native tests passed. All 27 focused WASI tests passed in each ahead-of-time compilation mode. [Native suite](native-full.log) · [WASI enabled](wasi-focused.log) · [WASI disabled](wasi-focused-disabled.log)

The five wider pairs passed 830 expectations with zero new target misses and no regression above 10%. Both arms met 73 of 83 targets. The record finder with dynamic `err` slowed in all five pairs, from a median of 375.444 to 397.712 µs (+5.93%, within the 10% guardrail). The checked 256-example submission improved 23.754 → 23.185 ms. [Wider timings](wider-summary.json)

The official cached Nix launcher reached the same prompt in 0.920 → 0.933 s. Both arms met the 1 s target. [Launcher pairs](launcher/startup-samples.json)

PR #90 had repeatable small costs on two-list map and on both captured and uncaptured three-argument rest calls. In this comparison, wider map held at 12.958 µs. One focused single-call map repeat flagged +16.4%, while its 2,000-call counterpart changed +0.55%. A full-document repeat measured −1.28% for the original and +0.12% for the long batch. Captured rest changed +1.42% at its original batch size and 0% over 400,000 calls. Uncaptured rest changed 0% and −0.60%. [Carried controls](carried-control-pairs.json) · [Full-document map repeat](map-context-pairs.json)

The final compiler source rejects parameters that collide with each other or with an operator used in the recognized form. This proof check emits byte-identical Rust on the timed source. [Generated-code identities](generated-code.sha256)
