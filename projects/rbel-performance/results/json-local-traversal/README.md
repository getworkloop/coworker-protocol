# Preserve ordered local assignments in compiled list traversals

[PR #219](https://github.com/getworkloop/coworker-protocol/pull/219) compares `ca404a11` and `cd032007` on an M4 Max on AC with the pinned profile-guided toolchain. The [record](verification-summary.json) identifies the revisions, build hashes, timings and checks. Follow the [experiment procedure](../../pipeline/README.md) with the inputs and timing boundaries in the original documents.

## Paired comparisons

Use 1 alternating pair per group for `codex-thread-start-decode`. The [A/A samples](noise.jsonl) set a 2.00% threshold. The [screen](screen.jsonl) gained 15.90% with 5/5 wins. Swap the executable locations for [ten fresh pairs](confirm.jsonl). The confirmation gained 15.96% with 10/10 wins and a median saving of 26.7188 ms.

Times below are independent medians in milliseconds. Gains are medians of within-pair percentages. Each measurement checks its complete result.

| Workload | Before | Candidate | Gain | Wins |
| --- | ---: | ---: | ---: | ---: |
| [json-decode-empty-object](benchmark-json-decode-micro.jsonl) | 0.280 | 0.279 | 0.15% | 3/5 |
| [json-decode-empty-object-schema](benchmark-json-decode-micro.jsonl) | 0.755 | 0.736 | 4.45% | 3/5 |
| [json-decode-one-field](benchmark-json-decode-micro.jsonl) | 2.991 | 2.536 | 14.18% | 5/5 |
| [json-decode-one-field-object-schema](benchmark-json-decode-micro.jsonl) | 3.323 | 2.867 | 13.63% | 5/5 |
| [json-decode-one-field-property-schema](benchmark-json-decode-micro.jsonl) | 3.909 | 3.473 | 10.51% | 5/5 |
| [json-decode-string-1](benchmark-json-decode-micro.jsonl) | 0.808 | 0.797 | 0.61% | 5/5 |
| [json-decode-string-8](benchmark-json-decode-micro.jsonl) | 0.833 | 0.814 | 2.69% | 4/5 |
| [json-decode-true](benchmark-json-decode-micro.jsonl) | 0.695 | 0.654 | 5.24% | 4/5 |
| [json-decode-true-boolean-schema](benchmark-json-decode-micro.jsonl) | 0.936 | 0.923 | 2.69% | 3/5 |
| [json-decode-notification](benchmark-json-decode.jsonl) | 7.479 | 6.329 | 12.49% | 5/5 |
| [decode-three-digits](decode-scaling.jsonl) | 4.934 | 5.085 | -2.65% | 0/5 |
| [control-check](string-costs.jsonl) | 0.007 | 0.007 | -4.56% | 2/5 |
| [control-prefix](string-costs.jsonl) | 0.088 | 0.084 | 6.86% | 3/5 |
| [codex-thread-start-decode-plain](thread-start-plain.jsonl) | 168.376 | 144.430 | 15.56% | 5/5 |
| [codex-thread-start-decode](confirm.jsonl) | 167.688 | 141.809 | 15.96% | 10/10 |

## Verification

The candidate passed 87 focused Rust tests, 4 tests with compilation disabled, 29 examples, 35 native command comparisons, 11 terminal submissions and 65 three-way checks including Wasm.

All 130 workloads have five samples. No target was lost. The full correctness run passed in 87.46 s (-1.64%).
Initial slowdowns above 10% were public-get-first-id (25.09%), scope-overflow-miss-prepared (16.67%).
Ten fresh pairs per affected document covered 27 cases. All timing signals cleared the applicable material regression checks.

[Repository CI](https://github.com/getworkloop/coworker-protocol/actions/runs/49050287790) passed on the same commit.

Verified Git tree `aa11cf642018863aca3eee1a5d60f6f5198fd61c`. Full suite SHA-256 `3f687266cc4bb5c63ab4ccb88c211ffd132f6d514de70fa1f909de9d7673c61a`.

The reader paste took 0.4347 ms vs 0.4532 ms, and bootstrap closure calls took 150.0 ns vs 153.0 ns.

Paired time changes for the original suite flags were public-get-first-id (+17.45%), scope-overflow-miss-prepared (-0.00%). Negative means faster.

decode-one was 10.80% slower in the initial comparison. The repeat found a -1.21% change in time and 4 slower pairs out of ten.

The suite and at least eight of ten new pairs showed smaller slowdowns on exact-compact-integer-predicate (+1.94%), public-get-first-id (+17.45%), runtime-append-eight (+4.25%).

JSON inputs with slower times in at least four fifths of pairs include decode-false-schema (5.76% across 5/5 slower pairs), decode-string-0 (8.26% across 5/5 slower pairs), decode-string-1 (8.26% across 5/5 slower pairs), decode-three-digits (2.65% across 5/5 slower pairs), decode-three-digits-schema (5.04% across 4/5 slower pairs), decode-true (4.83% across 5/5 slower pairs), decode-unicode (5.78% across 4/5 slower pairs).

## Drift since #213

Frozen main `31fdaf439` used the same toolchain. Its original 130 comparisons and focused inputs remain in scope. No previously attained target was lost.

Against current main, 27 cases from 2 affected documents received ten fresh pairs each.
- public-get-first-id slowed 17.45% with 146.00 ns per operation added.

Against frozen #213, 22 cases from 1 affected documents received ten fresh pairs each.
- public-get-first-id slowed 10.03% with 83.00 ns per operation added.

Against ca404a11 public-get-first-id slowed 17.45% or 146 ns per lookup on repeat. Against frozen 31fdaf43 it slowed 10.03% or 83 ns. Ten fresh paired replays of 8,000 first-row lookups improved by 1.93% or 5 ns per call against main and 16.64% or 52 ns per call against the frozen build. The loaded sequential-write caller, with 128 repetitions including both lookups, gained 0.77% and 20.71% respectively. The prepared scope miss was unchanged on repeat and decode-one gained 1.21%. None of the 13 callers on either reference showed material harm or a new target miss. The largest caller slowdown was 3.40%. Exact production frequencies are unknown. Raw replays and counts are under tmp/rapid/verify219-callers-base218 and tmp/rapid/verify219-callers-base213.

## Additional checks

These additional examples agreed across the baseline, the candidate and Wasm.

| Expression | Result |
| --- | --- |
| `(withs (rows (list (list "ab" 'first) (list "ab" 'ignored) (list "cd" 'last)) index nil history nil) (let visits (each row rows (if (no (get (car row) index)) (do (set index (cons row index)) (set history (cons index history))))) (list (id (car rows) (cadr index)) (id (car visits) (cdr history)) (cadr visits) (id (caddr visits) history) (id (car history) index) (id (cadr history) (cdr index)))))` | `(t t nil t t t)` |
| `(let out nil (list (onerr 'caught (each row '((a) bad) (if row (set out (join (car row) out))))) out))` | `(caught (a))` |
| `(let out nil (list (catch (each item '(a nil) (if t (set out (if item (join item out) (throw 'stop)))))) out))` | `(stop (a))` |

## Material regression review

Against ca404a11, five control pairs and five screening pairs preceded ten fresh pairs with swapped paths. Each workload times the full loop. The table shows paired changes for the last ten pairs. Positive values mean slower.

| Caller | Calls | Time change | ns per call | ms per loop | Slower pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| bel-append-eight | 8,000 | +0.61% | +4.5 | +0.0360 | 5/10 |
| bel-list-traversal-16 | 1,000 | -0.46% | -28.5 | -0.0285 | 4/10 |
| bel-list-traversal-32 | 1,000 | -0.46% | -53.5 | -0.0535 | 4/10 |
| bel-list-traversal-8 | 1,000 | -1.26% | -43.0 | -0.0430 | 3/10 |
| bel-nof-rand-ten | 128 | -0.96% | -689.0 | -0.0882 | 4/10 |
| bel-two-parameter-call | 8,000 | -1.31% | -7.5 | -0.0600 | 2/10 |
| bootstrap-reduce-join-two | 8,000 | +3.40% | +7.0 | +0.0560 | 8/10 |
| launch-apply-or | 8,000 | -0.62% | -1.0 | -0.0080 | 4/10 |
| len-eight-symbols-dynamic | 128 | -0.97% | -264.5 | -0.0339 | 4/10 |
| loaded-sequential-writes | 128 | -0.77% | -1,152.0 | -0.1475 | 4/10 |
| public-get-first-id | 8,000 | -1.93% | -5.0 | -0.0400 | 3/10 |
| runtime-append-eight | 8,000 | +1.55% | +10.5 | +0.0840 | 6/10 |
| scope-overflow-miss-prepared | 8,000 | +0.00% | +0.0 | +0.0000 | 2/10 |

Against 31fdaf43, five control pairs and five screening pairs preceded ten fresh pairs with swapped paths. Each workload times the full loop. The table shows paired changes for the last ten pairs. Positive values mean slower.

| Caller | Calls | Time change | ns per call | ms per loop | Slower pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| bel-append-eight | 8,000 | -6.00% | -49.0 | -0.3920 | 2/10 |
| bel-list-traversal-16 | 1,000 | +2.11% | +126.5 | +0.1265 | 8/10 |
| bel-list-traversal-32 | 1,000 | +3.18% | +362.5 | +0.3625 | 9/10 |
| bel-list-traversal-8 | 1,000 | +2.12% | +68.5 | +0.0685 | 8/10 |
| bel-nof-rand-ten | 128 | -0.20% | -146.5 | -0.0188 | 5/10 |
| bel-two-parameter-call | 8,000 | +2.90% | +16.0 | +0.1280 | 10/10 |
| bootstrap-reduce-join-two | 8,000 | -4.39% | -10.0 | -0.0800 | 0/10 |
| launch-apply-or | 8,000 | +1.55% | +2.5 | +0.0200 | 7/10 |
| len-eight-symbols-dynamic | 128 | -59.88% | -40,550.0 | -5.1904 | 0/10 |
| loaded-sequential-writes | 128 | -20.71% | -38,798.0 | -4.9661 | 0/10 |
| public-get-first-id | 8,000 | -16.64% | -52.0 | -0.4160 | 0/10 |
| runtime-append-eight | 8,000 | +0.68% | +4.5 | +0.0360 | 5/10 |
| scope-overflow-miss-prepared | 8,000 | -83.72% | -35.0 | -0.2800 | 0/10 |

## Additional shared-template check

The Studio confirmed all ten traversal controls on this revision and matched 245 cache inventories with main. A separate while-loop probe reproduced an older issue on both builds. After two loop iterations, the existing compiler can advance the revision twice when ordinary execution would advance it four times. This can change the next shared primitive call. A separate change to that loop restored both peer results in testing. It is outside this map change.

## Merged main

Rebuilt `69f518f3` and checked 305 [fresh samples](main/baseline.json) across 61 cases. The Git tree matched the verified commit, so the [complete suite](suite.txt) remains valid.

| Input | Prior main ms | Merged ms | Merged range ms |
| --- | ---: | ---: | ---: |
| [json-decode-empty-object](main/benchmark-json-decode-micro.txt) | 0.281 | 0.279 | 0.272–0.284 |
| [json-decode-empty-object-schema](main/benchmark-json-decode-micro.txt) | 0.755 | 0.735 | 0.714–0.766 |
| [json-decode-one-field](main/benchmark-json-decode-micro.txt) | 3.058 | 2.539 | 2.534–2.702 |
| [json-decode-one-field-object-schema](main/benchmark-json-decode-micro.txt) | 3.296 | 2.922 | 2.832–2.976 |
| [json-decode-one-field-property-schema](main/benchmark-json-decode-micro.txt) | 3.938 | 3.466 | 3.443–4.044 |
| [json-decode-string-1](main/benchmark-json-decode-micro.txt) | 0.810 | 0.831 | 0.784–0.855 |
| [json-decode-string-8](main/benchmark-json-decode-micro.txt) | 0.827 | 0.835 | 0.826–0.865 |
| [json-decode-true](main/benchmark-json-decode-micro.txt) | 0.677 | 0.647 | 0.639–0.685 |
| [json-decode-true-boolean-schema](main/benchmark-json-decode-micro.txt) | 0.948 | 0.899 | 0.884–0.940 |
| [json-decode-notification](main/benchmark-json-decode.txt) | 7.377 | 6.238 | 6.043–6.856 |
| [control-check](main/string-costs.txt) | 0.007 | 0.007 | 0.007–0.008 |
| [control-prefix](main/string-costs.txt) | 0.081 | 0.100 | 0.080–0.110 |
| [codex-thread-start-decode-plain](main/thread-start-plain.txt) | 169.697 | 141.105 | 139.749–144.711 |
| [codex-thread-start-decode](main/thread-start.txt) | 170.744 | 141.649 | 140.660–148.094 |

[Three further comparisons](supplemental-parity.jsonl) used
the baseline native, candidate native and Wasm executables.
All three returned the same expected result for each expression.

The initial median of control-prefix shifted +19.01%
from the verified build. In [ten fresh pairs](main/recheck-strings.jsonl)
of the same code rebuilt on main, the change in time was -1.69%,
with 3 slower pairs. The largest paired slowdown among
5 cases in this document was 2.86%. The initial shift did
not repeat.

Three scaling cases also moved by more than 10% between the
verified build and the rebuild. In [ten new pairs](main/scaling-initial.jsonl)
the empty object with schema, false and the empty string were
within 10%. True slowed 11.12%. Keep these pairs and repeat
all 44 cases in groups of three. Use five groups of
[identical copies](main/scaling-control.jsonl) and ten groups
each at [the original paths](main/scaling-direct.jsonl) and
[the swapped paths](main/scaling-swapped.jsonl). True gained
1.90% overall. The largest absolute change across all cases
was 3.69%. The initial shifts did not persist.

[Repeated caller evidence](callers/README.md) covers both
the prior main and frozen #213. The original first-row lookup
added 146 ns and 83 ns respectively in its individual rechecks.
At 8,000 calls, first-row lookup gained 1.93% and 16.64%
respectively. Loaded sequential writes improved on both.
No caller met the material slowdown threshold.
