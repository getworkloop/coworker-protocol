# Reduce repeated data scans and preserve live lookup suffixes

[PR #217](https://github.com/getworkloop/coworker-protocol/pull/217) compares `07ff4846` and `fe7fd51e` on an M4 Max on AC with the pinned profile-guided toolchain. The [record](verification-summary.json) identifies the revisions, build hashes, timings and checks. Follow the [experiment procedure](../../pipeline/README.md) with the inputs and timing boundaries in the original documents.

## Paired comparisons

Use 1 alternating pair per group for `codex-thread-start-decode`. The [A/A samples](noise.jsonl) set a 2.00% threshold. The [screen](screen.jsonl) gained 34.90% with 5/5 wins. Swap the executable locations for [ten fresh pairs](confirm.jsonl). The confirmation gained 34.94% with 10/10 wins and a median saving of 130.2210 ms.

Times below are independent medians in milliseconds. Gains are medians of within-pair percentages. Each measurement checks its complete result.

| Workload | Before | Candidate | Gain | Wins |
| --- | ---: | ---: | ---: | ---: |
| [json-decode-empty-object](benchmark-json-decode-micro.jsonl) | 0.311 | 0.311 | -1.88% | 1/5 |
| [json-decode-empty-object-schema](benchmark-json-decode-micro.jsonl) | 0.897 | 0.870 | 2.81% | 3/5 |
| [json-decode-one-field](benchmark-json-decode-micro.jsonl) | 3.516 | 3.401 | 3.45% | 4/5 |
| [json-decode-one-field-object-schema](benchmark-json-decode-micro.jsonl) | 3.882 | 3.716 | 3.25% | 4/5 |
| [json-decode-one-field-property-schema](benchmark-json-decode-micro.jsonl) | 4.678 | 4.746 | -0.62% | 2/5 |
| [json-decode-string-1](benchmark-json-decode-micro.jsonl) | 0.985 | 0.883 | 10.37% | 4/5 |
| [json-decode-string-8](benchmark-json-decode-micro.jsonl) | 1.332 | 0.929 | 29.68% | 5/5 |
| [json-decode-true](benchmark-json-decode-micro.jsonl) | 0.782 | 0.799 | -2.08% | 2/5 |
| [json-decode-true-boolean-schema](benchmark-json-decode-micro.jsonl) | 1.138 | 1.147 | 0.97% | 3/5 |
| [json-decode-notification](benchmark-json-decode.jsonl) | 10.498 | 8.389 | 20.09% | 5/5 |
| [decode-three-digits](decode-scaling.jsonl) | 5.885 | 5.862 | -1.27% | 2/5 |
| [control-check](string-costs.jsonl) | 0.072 | 0.007 | 89.79% | 5/5 |
| [control-prefix](string-costs.jsonl) | 0.084 | 0.084 | 0.92% | 4/5 |
| [codex-thread-start-decode-plain](thread-start-plain.jsonl) | 374.907 | 242.191 | 35.33% | 5/5 |
| [codex-thread-start-decode](confirm.jsonl) | 372.492 | 242.145 | 34.94% | 10/10 |

## Verification

The candidate passed 86 focused Rust tests, 4 tests with compilation disabled, 29 examples, 35 native command comparisons, 11 terminal submissions and 65 three-way checks including Wasm.

All 130 workloads have five samples. No target was lost. The full correctness run passed in 89.10 s (-3.83%).
Initial slowdowns above 10% were bel-add-integers (13.02%), bel-continuation-dynamic-abort (12.61%), bel-string-concatenation-25 (21.93%), dungeon-prs-roller-request-id (13.66%), public-get-first-id (22.68%).
Ten fresh pairs per affected document covered 87 cases. All timing signals cleared the applicable material regression checks.

[Repository CI](https://github.com/getworkloop/coworker-protocol/actions/runs/49043843942) passed on the same commit.

Verified Git tree `303543cff6ae4970c4110c7586d373c5acd00dff`. Full suite SHA-256 `dd9d13cc9551bb7b47d123bfedbfa7437ef39677246bc3f874f5b8668512aa02`.

The reader paste took 0.4298 ms vs 0.4306 ms, and bootstrap closure calls took 154.0 ns vs 155.0 ns.

Paired time changes for the original suite flags were bel-add-integers (+5.80%), bel-string-concatenation-25 (-0.55%), dungeon-prs-roller-request-id (-6.24%), bel-continuation-dynamic-abort (-0.00%), public-get-first-id (-5.56%). Negative means faster.

The suite and at least eight of ten new pairs showed smaller slowdowns on exact-compact-integer-predicate (+2.85%).

JSON inputs with slower times in at least four fifths of pairs include json-decode-empty-object (1.88% across 4/5 slower pairs), decode-deeper-schema (0.90% across 4/5 slower pairs), decode-empty-object (2.14% across 5/5 slower pairs), decode-string-0 (5.44% across 4/5 slower pairs), decode-true (3.43% across 5/5 slower pairs), decode-width-1 (0.58% across 4/5 slower pairs), decode-width-1-schema (9.64% across 4/5 slower pairs).

## Drift since #213

Frozen main `31fdaf439` used the same toolchain. Its original 130 comparisons and focused inputs remain in scope. No previously attained target was lost.

Against current main, 87 cases from 2 affected documents received ten fresh pairs each.
- public-get-last-id slowed 12.57% with 83.50 ns per operation added.

Against frozen #213, 87 cases from 2 affected documents received ten fresh pairs each.
- bel-sort-integers slowed 17.16% with 396.00 ns per operation added.
- public-get-first-id slowed 17.15% with 125.00 ns per operation added.

Against current main 07ff4846, public-get-last-id added 83.5 ns per operation at +12.57%. In 8,000 repeated calls it added 9 ns per call, 0.072 ms total at +3.18%. Against frozen 31fdaf43, the retry precheck found bel-append-eight at +16.58% and +228.5 ns. The suite rechecks found bel-sort-integers at +17.16% and +396 ns and public-get-first-id at +17.15% and +125 ns. In matched 8,000-call replays against that build, append improved 4.09%, integer sort improved 3.72% and first-row lookup improved 20.09%. A loaded two-write caller with two lookups gained 1.84% against main and 15.72% against #213. I found no material caller harm or lost target across 15 replays against each anchor. Actual traffic frequencies are unknown. The first run that failed the frozen concatenation check remains blocked. Raw ten-pair repeats are under tmp/rapid/verify217c-callers-base215, tmp/rapid/verify217c-callers-base213, tmp/rapid/verify217c-sortcheck-base215 and tmp/rapid/verify217c-sortcheck-base213.

## Additional checks

These additional examples agreed across the baseline, the candidate and Wasm.

| Expression | Result |
| --- | --- |
| `(let row (cons 'a (rbel/decimal/from-text "0.5")) (let rows (list row) (let lookup get (list (let get (fn args 'local) (get 'a rows)) (let = (fn args nil) (id row (lookup 'a rows))) (dyn = (fn args nil) (lookup 'a rows)) (dyn find (fn args 'changed) (lookup 'a rows))))))` | `(local t nil changed)` |
| `(let row (list (rbel/decimal/from-text "0.5")) (id row (get (/ 1 2) (list row))))` | `t` |
| `(let row (list 'a) (let rows (list row (list 'b (rbel/decimal/from-text "0.5"))) (do (xdr row rows) (id row (get 'a rows)))))` | `t` |

## Material regression review

Against 07ff4846, five control pairs and five screening pairs preceded ten fresh pairs with swapped paths. Each workload times the full loop. The table shows paired changes for the last ten pairs. Positive values mean slower.

| Caller | Calls | Time change | ns per call | ms per loop | Slower pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| bel-append-eight | 8,000 | +3.28% | +24.5 | +0.1960 | 7/10 |
| bel-list-traversal-16 | 1,000 | +0.04% | +2.5 | +0.0025 | 5/10 |
| bel-list-traversal-32 | 1,000 | -2.05% | -253.5 | -0.2535 | 3/10 |
| bel-list-traversal-8 | 1,000 | +0.03% | +1.0 | +0.0010 | 5/10 |
| bel-nof-rand-ten | 128 | -0.20% | -142.0 | -0.0182 | 5/10 |
| bel-two-parameter-call | 8,000 | -1.02% | -6.0 | -0.0480 | 3/10 |
| bootstrap-reduce-join-two | 8,000 | -3.57% | -8.5 | -0.0680 | 2/10 |
| launch-apply-or | 8,000 | +1.23% | +2.0 | +0.0160 | 6/10 |
| len-eight-symbols-dynamic | 128 | -0.48% | -342.0 | -0.0438 | 5/10 |
| loaded-sequential-writes | 128 | -1.84% | -3,104.5 | -0.3974 | 2/10 |
| public-get-first-id | 8,000 | -0.55% | -1.5 | -0.0120 | 3/10 |
| runtime-append-eight | 8,000 | +6.55% | +46.0 | +0.3680 | 7/10 |
| scope-overflow-miss-prepared | 8,000 | +0.00% | +0.0 | +0.0000 | 4/10 |

Against 31fdaf43, five control pairs and five screening pairs preceded ten fresh pairs with swapped paths. Each workload times the full loop. The table shows paired changes for the last ten pairs. Positive values mean slower.

| Caller | Calls | Time change | ns per call | ms per loop | Slower pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| bel-append-eight | 8,000 | -4.09% | -36.0 | -0.2880 | 1/10 |
| bel-list-traversal-16 | 1,000 | +3.10% | +190.5 | +0.1905 | 8/10 |
| bel-list-traversal-32 | 1,000 | +3.10% | +359.0 | +0.3590 | 9/10 |
| bel-list-traversal-8 | 1,000 | +4.31% | +141.5 | +0.1415 | 9/10 |
| bel-nof-rand-ten | 128 | +2.93% | +2,081.5 | +0.2664 | 8/10 |
| bel-two-parameter-call | 8,000 | +3.20% | +18.0 | +0.1440 | 7/10 |
| bootstrap-reduce-join-two | 8,000 | +3.71% | +8.5 | +0.0680 | 8/10 |
| launch-apply-or | 8,000 | +1.85% | +3.0 | +0.0240 | 7/10 |
| len-eight-symbols-dynamic | 128 | +2.40% | +1,660.0 | +0.2125 | 9/10 |
| loaded-sequential-writes | 128 | -15.72% | -30,526.5 | -3.9074 | 0/10 |
| public-get-first-id | 8,000 | -20.09% | -67.5 | -0.5400 | 0/10 |
| runtime-append-eight | 8,000 | +5.32% | +37.0 | +0.2960 | 8/10 |
| scope-overflow-miss-prepared | 8,000 | -83.33% | -35.0 | -0.2800 | 0/10 |

## Last-row lookup and sort review

Against 07ff4846, five control pairs and five screening pairs preceded ten fresh pairs with swapped paths. Each workload times the full loop. The table shows paired changes for the last ten pairs. Positive values mean slower.

| Caller | Calls | Time change | ns per call | ms per loop | Slower pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| bel-sort-integers | 8,000 | -1.32% | -21.0 | -0.1680 | 1/10 |
| public-get-last-id | 8,000 | +3.18% | +9.0 | +0.0720 | 7/10 |

Against 31fdaf43, five control pairs and five screening pairs preceded ten fresh pairs with swapped paths. Each workload times the full loop. The table shows paired changes for the last ten pairs. Positive values mean slower.

| Caller | Calls | Time change | ns per call | ms per loop | Slower pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| bel-sort-integers | 8,000 | -3.72% | -61.0 | -0.4880 | 1/10 |
| public-get-last-id | 8,000 | -16.44% | -59.5 | -0.4760 | 0/10 |

## Merged main

Rebuilt `d04264b5` and checked 305 [fresh samples](main/baseline.json) across 61 cases. The Git tree matched the verified commit, so the [complete suite](suite.txt) remains valid.

| Input | Prior main ms | Merged ms | Merged range ms |
| --- | ---: | ---: | ---: |
| [json-decode-empty-object](main/benchmark-json-decode-micro.txt) | 0.304 | 0.312 | 0.308–0.316 |
| [json-decode-empty-object-schema](main/benchmark-json-decode-micro.txt) | 0.843 | 0.844 | 0.834–0.876 |
| [json-decode-one-field](main/benchmark-json-decode-micro.txt) | 3.422 | 3.410 | 3.342–3.433 |
| [json-decode-one-field-object-schema](main/benchmark-json-decode-micro.txt) | 3.756 | 3.764 | 3.695–3.796 |
| [json-decode-one-field-property-schema](main/benchmark-json-decode-micro.txt) | 4.520 | 4.574 | 4.445–4.756 |
| [json-decode-string-1](main/benchmark-json-decode-micro.txt) | 0.947 | 0.885 | 0.867–0.899 |
| [json-decode-string-8](main/benchmark-json-decode-micro.txt) | 1.317 | 0.912 | 0.888–0.961 |
| [json-decode-true](main/benchmark-json-decode-micro.txt) | 0.774 | 0.768 | 0.748–0.796 |
| [json-decode-true-boolean-schema](main/benchmark-json-decode-micro.txt) | 1.092 | 1.097 | 1.071–1.121 |
| [json-decode-notification](main/benchmark-json-decode.txt) | 10.358 | 8.435 | 8.090–8.637 |
| [control-check](main/string-costs.txt) | 0.070 | 0.007 | 0.007–0.009 |
| [control-prefix](main/string-costs.txt) | 0.084 | 0.086 | 0.085–0.097 |
| [codex-thread-start-decode-plain](main/thread-start-plain.txt) | 371.156 | 244.192 | 241.224–245.561 |
| [codex-thread-start-decode](main/thread-start.txt) | 366.950 | 242.042 | 239.168–246.276 |

[Three further comparisons](supplemental-parity.jsonl) used
the baseline native, candidate native and Wasm executables.
All three returned the same expected result for each expression.

## Rebuild checks

Two medians on the rebuilt main shifted more than 10% from
the verified build. On [ten fresh pairs](main/recheck-scaling.jsonl)
the time changes were +0.60% for decode-empty-array-schema
and −5.27% for decode-zero-schema. A different sibling,
decode-empty-object-schema, then showed +13.42%.

Keep those readings. Compare the same two binaries again in
groups of three, with five [control groups](main/scaling-control.jsonl)
then ten groups each in the [original](main/scaling-direct.jsonl)
and [swapped](main/scaling-swapped.jsonl) positions. The
control showed 11.94% variation on the eight-character
schema case. The unschematized empty array slowed 10.33%
in the first placement. Across both assignments the largest
absolute shift of the 44 siblings was 3.62%. The three cases
above changed +2.84%, −2.02% and +0.38% respectively. The
initial signals did not persist. Keep the five fresh samples
as the main baseline.

[Repeated public caller measurements](callers/README.md)
and [last-row lookup and sort](sorting/README.md) cover
15 checked inputs against both anchors. The diagnostic
[component and lookup comparisons](../json-payload-isolation/README.md)
include the earlier blocked commit.
