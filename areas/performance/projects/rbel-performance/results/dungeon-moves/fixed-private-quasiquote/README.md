# Fixed-size private quasiquote

The original provider-free Dungeon moves were measured from submission through the next prompt. The baseline was merged main at `e7ebbe518036832a882f4b9695ebca7f7abc16d7`. Both executables were built with the same optimized toolchain through `direnv exec .`. The excluded prime and all five alternating warm pairs matched the frozen submitted source and rendered output in all four phases.

| Phase | Baseline median | Candidate median | Median paired saving |
| --- | ---: | ---: | ---: |
| Examine bell | 137 ms | 126 ms | 11 ms |
| Leave crypt | 150 ms | 136 ms | 12 ms |
| Load adventure | 11.715 s | 10.534 s | 1.183 s |
| Direct-binary initial prompt | 19 ms | 19 ms | 0 ms |

Bell saved 11, 14, 13, 9 and 10 ms within the five pairs. Exit saved 12, 12, 11, 17 and 25 ms. Both move medians remain above 20 ms. [Raw replays and per-pair savings](moves/paired-savings.json)

The private VM lowers a two-element quasiquote with a literal symbol followed by one bound lexical symbol. During image activation it certifies the original ordinary macro, the recursive expander source and capture, and the registry links needed by `if`, `quote`, `cdr` and `join`. The call must select the certified descriptor under the active image seal and use the certified lexical quote binding. The VM reads the lexical value and allocates both output cells on every call. Calls outside the guard still evaluate through the original transformer.

A separate count-only replay verified 142,340 lowered calls during adventure load, 1,492 during bell and 1,602 during exit. Its four phases matched the same frozen transcript. [Admission counts and observer](admissions/summary.json) · [Timed executable identities](executables.sha256) · [Toolchain](toolchain.txt)

The prepared private predicate improved from 11.407 to 3.672 µs on a matching descriptor and from 10.379 to 2.687 µs on a second-field mismatch. The unchanged positive and atom controls moved 5 ns and −1 ns. The standalone parity checks exercise fresh spines, identity, independent mutation, lexical capture, rebinding and one effect on fallback. [Prepared pairs](prepared/summary.json) · [Parity fixture](quasiquote-observable-parity.rbel.md)

All 252 native tests passed. All 24 focused WASI tests passed with ahead-of-time compilation enabled and disabled. The focused tests cover original registry resolution, lexical rebinding, source mutation and admission to the native path. [Native suite](native-full.log) · [WASI enabled](wasm-focused-enabled.log) · [WASI disabled](wasm-focused-disabled.log)

The wider benchmark comparison passed 830 expectations across 83 cases and introduced no target misses. Both arms met 73 of the 83 targets. All seven cold CLI cases met 20 ms. Cached Nix launcher-to-prompt timing was 0.889 → 0.892 s, with identical prompt output and both under 1 s. The checked 256-example submission took 23.504 → 23.324 ms in the wider sweep. [Wider samples](wider-summary.json) · [Launcher samples](launcher/startup-samples.json)

The original short checked-reader flag did not repeat. The five matched pairs measured +4.05% at the original batch and −0.10% over 1,000 calls. Flags in first association-list hit, catch/throw and bracket shorthand also cleared at the original and longer batch sizes. The first long `apply or` recheck measured 93 → 104 ns. A final counterbalanced set measured 125 → 117 ns at the original batch, 93 → 94 ns over 10,000 calls and 97 → 96 ns over 100,000 calls. [Checked reader recheck](reader-recheck/summary.json) · [Nanosecond rechecks](flagged-0-nano-recheck/summary.json) · [Bracket shorthand recheck](flagged-0-micro-recheck/summary.json) · [Apply or repeat](launch-final-recheck/summary.json)
