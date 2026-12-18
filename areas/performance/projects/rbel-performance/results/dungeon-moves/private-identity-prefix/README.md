# Bounded private identity prefix comparisons

On merged field bindings, the incremental change saved a median 3.5 ms on bell and 4.5 ms on exit across ten pairs in two independent cohorts. [Full #92 comparison](on-92/README.md)

## Original standalone comparison on #91

Trial P compares merged main `f9595a7e00b630c429210bf3ce6a54904750414d` with the guarded prefix compiler rule. The rule matches the private reference closure’s parameters and body, requires the explicit identity primitive and current certified image dependencies, and compares the existing cells in source order. The reference closure handles other comparators, opaque fields, invalidation and inputs that exhaust the bound. The authored language source is unchanged.

## Prepared comparison

The callable, input, prefix and comparator are prepared before the timer. Five alternating release samples observed the following medians.

| Prepared case | Main (ns) | Trial P (ns) |
| --- | ---: | ---: |
| Two cells, match | 3,410 | 105 |
| Two cells, second-cell mismatch | 2,421 | 85 |
| First-cell mismatch | 1,181 | 76 |
| Input too short | 2,275 | 83 |
| Atomic input | 1,053 | 84 |
| Custom comparator | 3,833 | 3,909 |
| Default comparator | 3,764 | 3,740 |

The primary improved by 96.5%. A separate five-sample baseline taken before editing measured 2,433 ns. [Fixture](prepared-prefix.rbel.md) · [Before editing](baseline-before-edit.json) · [Raw alternating samples](screen/summary.json)

## Original Dungeon moves

One excluded warm-up pair and five counterbalanced real PTY pairs reproduced the frozen source and rendered output at all four prompts. The fixture is provider-free. Move durations start at submission and end at the next prompt. The direct binary initial prompt and cached launcher are separate measurements.

| Phase | Main median (range) | Trial P median (range) | Median paired saving |
| --- | ---: | ---: | ---: |
| Direct binary initial prompt | 22 ms (22–25) | 22 ms (22–23) | 0 ms |
| Adventure load | 10.829 s (10.606–10.998) | 10.078 s (9.985–10.437) | 690 ms |
| Examine bell | 119 ms (118–121) | 114 ms (111–116) | 7 ms |
| Leave crypt | 135 ms (132–138) | 124 ms (124–129) | 8 ms |

Both moves improved in every pair and still exceed 20 ms. Paired savings for bell were 9, 7, 2, 4 and 8 ms. Exit savings were 14, 7, 6, 8 and 12 ms. [Raw replays and paired summary](moves/paired-savings.json) · [Build inputs and SHA-256](source-provenance.json)

A separate count-only release build recorded 152,805 admissions at adventure load and 1,551 and 1,627 on the two moves. Each observed explicit primitive identity call entered the fast path. Bell had 440 true and 1,111 false results. Exit had 476 true and 1,151 false results. The observer matched all four archived submissions and their renderings. [Admission results](admissions/admission-summary.json) · [Observer patch](admissions/admission-observer.patch)

## Correctness

The native suite passed all 257 tests. There are two focused prefix regressions, covering pair identity, early mismatch, short and atomic inputs, an opaque callable, improper input, the bound, a custom comparator, rebinding, and an alternate restored image with a changed private quote. Both passed with AOT enabled and disabled. Focused Wasm also passed 29 tests in each mode. [Verification logs](verification/)

## Wider workloads and launcher

All 830 document expectations passed. The candidate met 73 of 83 targets, up from 72. The 31-to-32 increment under `lock` and `err` moved from 1.005 to 0.986 ms. All seven cold CLI cases remained below 20 ms. The checked 256-example submission measured 24.784 to 24.659 ms. The checked-reader control measured 68.712 to 63.304 µs. The two-list map measured 13.208 to 13.792 µs. Captured and uncaptured three-argument rest calls measured 223 to 220 ns and 174 to 175 ns.

The initial multiline narration sample flagged a 14.5% regression. Five alternating rechecks changed the median by −2.5% at the original single-format count and +0.6% at 500 formats per sample. No workload acquired a new target miss. The official cached Nix launcher reached the real initial prompt in 0.889 s on main and 0.907 s on Trial P. All ten warm prompt captures matched exactly. [Wider samples](workloads/document-summary.json) · [Narration recheck](workloads/narration-recheck.json) · [Launcher samples](launcher/startup-samples.json)

## Reproduction

Build the two revisions with `coworkers/rbel-bootstrap/build.sh` in the repository development shell. Use the stored [prepared fixture](prepared-prefix.rbel.md) with each executable’s `--benchmark` entry point. Run the 20 ms bucket from each revision with `direnv exec . ./coworkers/rbel-bootstrap/bench.sh 20ms` to exercise the official startup and move entry points. The paired runs here alternated the built releases using the original Dungeon replay with a one-second EOF grace after the last prompt. The cached startup run used the [official launcher timing harness](../fixed-private-quasiquote/launcher/startup.py). [Toolchain](verification/toolchain.txt)
