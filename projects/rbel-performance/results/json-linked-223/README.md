# Full decoding on merged #223 and trials across calls

[PR #223](https://github.com/getworkloop/coworker-protocol/pull/223)
merged as `fe5ba05dced1c7e3d9faa74497c41e31658a145a`. Its
[tree and build record](m4-main-223/source.json) match verified head
`2b787beb47c74bdf1a4fa7542a66aa239fffadcc` on the same source tree.
The [suite](m4-main-223/suite.txt) with five samples per workload is
the verified candidate suite. The following medians use the new
[clean main build](m4-main-223/). Each row has five fresh checked
samples on the M4 Max on AC.

| Public call | Median in ms | Range in ms |
| --- | ---: | ---: |
| `codex-thread-start-decode` | 88.078334 | 85.944875–90.304125 |
| `codex-thread-start-decode-plain` | 86.704541 | 85.931750–86.909166 |
| `json-decode-empty-object-schema` | 0.744317 | 0.713279–0.823146 |
| `json-decode-one-field` | 2.435708 | 2.323792–2.551154 |
| `json-decode-one-field-object-schema` | 2.743421 | 2.651171–2.802267 |
| `json-decode-one-field-property-schema` | 3.478158 | 3.380396–3.605954 |
| `json-decode-string-1` | 0.727792 | 0.686996–0.732292 |
| `json-decode-string-8` | 0.691567 | 0.667617–0.695846 |
| `json-decode-true` | 0.667429 | 0.634846–0.709717 |
| `json-decode-true-boolean-schema` | 0.927363 | 0.887775–1.009588 |
| `json-decode-notification` | 5.264375 | 5.090708–5.318458 |

This crosses the 100 ms checkpoint. The full median is 53.571 ms
below the 141.649 ms starting point. Five original small inputs now
meet the strict target. The next checkpoint is 10 ms. The
[profile](m4-main-223/profile.txt) has 398 exclusive dispatch
samples out of 1,428. The two leading allocator routines have
another 187. Its 41 checked calls are separate from timing.

## Acceptance against #222 and frozen #213

The M4 Max on AC measured 105.388 ms on #222 and 93.428 ms on the candidate during ten fresh alternating pairs. All ten favored the candidate. The paired saving was 11.780 ms (11.58%), above the predeclared 3.92% floor. Screening had five wins and a paired 13.95% gain. Plain decoding gained 10.48% and the notification lost 1.13%. The one-field case went from 2.348 to 2.300 ms. Correctness took 89.40 s compared with 88.52 s for #222 and 96.58 s for #213.

See [verification](verified-223/summary.json), the
[runner report](verified-223/report.md) and the [raw pairs](verified-223/primary/).
No newly missed targets. All required checks passed for the verified
commit. Each caller directory contains inputs, call counts, raw
readings and paired results for both references.

Checked 34 caller replays per reference with five alternating A/A pairs, five screening pairs and ten fresh pairs with locations exchanged. No previously met target was lost and no actual caller crossed both thresholds or breached a budget.

The #222 precheck for bel-append-eight added 146 ns (10.95%). The document repeat added 145.5 ns (9.26%). Across 8,000 calls the public append added 148 µs (2.35%) against #222 and saved 228 µs against #213. The runtime variant added 244 and 132 µs (4.46% and 2.51%). Across 128 long appends the changes were −33.6 and +255.36 µs (−0.88% and +6.73%).

The frozen precheck for bel-continuation-dynamic-abort added 41.5 ns (13.33%). Repeats added 42 ns (12.44%) against #222 and 20.5 ns (5.47%) against #213. The 8,000-call replay saved 32 µs on #222 and added 56 µs on #213 (4.29%). Frozen public-get-first-id added 145 ns (18.89%) in precheck and 104 ns (13.13%) on repeat, but 8,000 calls saved 364 µs. Against #222 those calls added 88 µs (4.30%). The last id and last default added 24 and 36 µs against #222 and saved 348 µs and 6.836 ms against #213.

Retain the aggregate flag on the synthetic 8,000 prepared scope misses. The loop added 8 µs (11.11%, 1 ns per miss) against #222 and saved 244 µs against #213. The owner accepted this synthetic tradeoff. The populated caller added 36 and 80 µs (2.91% and 6.85%). The #222 document repeat was +0.5 ns per miss. The separate cold CLI and text signals fell below 10% on document repeats. The branch return and fallback replays saved 164–296 µs at the usual paths and 172–264 µs with location controls of length 8 and 40 across both references.

The complete checked response gained 11.58% and plain gained 10.48%. Notification lost 1.13%. All 48 supplemental expressions agreed on both native builds and candidate Wasm. The complete response and schema passed on Wasm as well.

[General callers](verified-223/callers/), [higher-order calls](verified-223/sortcall/),
[text and control operations](verified-223/textcall/), [branch operations](verified-223/choicecall/)
and [path-length controls](verified-223/locations/) are separate sets.
The synthetic miss loop is the only flagged aggregate. Preserve its
flag in the raw totals.

## Scope of the measurements

The public decode reads all 1,785 bytes, including LF, with the original
response schema. Input and schema preparation stay outside timing.
The warmup and exact result check are unchanged. M4 Max runs on AC use
profile-guided builds. Studio comparisons each use matching standard
builds on that host and are for discovery only. CPU samples and
diagnostic counters come from separate passes.

### Private expansion checks and atomic closures

The [first comparison](discovery/owner42-summary.tsv) separates the cost
of tracking protected pairs from that of the two compiler changes.
The [next comparison](discovery/owner44-summary.tsv) checks deferring
the index, observing macro changes in direct and generated code, and
the cost of binding a closure that returns an atom.

| Relative to | Change | Full response before / after in ms | Paired gain | Wins |
| --- | --- | ---: | ---: | ---: |
| #222 | Track the owner | 150.934 / 147.967 | 1.49% | 5/5 |
| Owner check | Compile callbacks and linear reversal | 147.778 / 131.103 | 11.33% | 5/5 |
| #222 | Third runtime | 150.138 / 131.314 | 12.63% | 5/5 |
| #222 | Return atoms alone | 150.666 / 149.627 | 0.39% | 3/5 |
| Third runtime | Defer the index and check older handlers | 131.826 / 130.664 | 0.57% | 4/5 |
| Deferral and handler checks | Return atoms | 130.350 / 131.658 | −1.02% | 0/5 |
| #222 | Fourth runtime | 150.496 / 131.166 | 12.74% | 5/5 |

The [third head failed on character deduplication](../json-callbacks-222/owner-223/review.md).
The fourth avoids allocating a machine when the body is a single
atom. Its main benefit was the two closure workloads that had shown
cumulative regressions. Both saved 55 ns per call on the Studio.
The cost on character deduplication was 126 ns per call, 1.54%.
The [first](discovery/owner42-pairs.tsv) and
[second](discovery/owner44-pairs.tsv) sets of pairs retain all timings.
The fourth revision used the same production code for discovery and reference checks.
We added test coverage of an alias for disjunction and an active observer.


### Repairs and rejected heads

Keep all [six rejected revisions](../json-callbacks-222/) separate from
the accepted measurements. The [two checks for generated constructors](discovery/arc52-summary.tsv)
cost little in isolation and helped preserve macro expansion at the next
revision. The [caller-scope fix](discovery/arc70-summary.tsv) cost 3.07%
versus the preceding revision. In the [last comparison](discovery/arc73-summary.tsv)
the guard before dispatch cost another 0.58% in the full call. The complete
runtime still measured 133.576 vs 149.698 ms on the Studio, a 10.75% paired
gain over #222 with five wins. The public return must use the active
constructor when the shared conditional has been displaced. The added
tests check one library entry and one write with changes before, inside
or after the call. [Replayed histories](box-recheck.tsv) cover 648
assignment cases, 648 with optional arguments and 18 clean cases.

### Which calls to compile next

Use these as discovery evidence only. Some exploratory pairs show
substantial drift. Compare each change again on the clean baseline.

- [Linking](discovery/arc26-summary.tsv) adjacent routines alone lost
  2.09% and won one pair. A separate [bounded compiler](discovery/arc33-summary.tsv)
  improved the full response by 32.69% with five wins. Retain explicit
  checks for the bounds and unsupported cases.
- [Separate builds](discovery/arc43-summary.tsv) attributed a 33.01%
  gain to bounded calls and 10.82% to dispatch. The combination won
  all five against each component. [Recursive arithmetic](discovery/arc46-summary.tsv)
  saved 3.98% on top of the combination. The additional
  [path experiment](discovery/arc47-summary.tsv) saved 1.48%.
- Keep the [writer and nested branch controls](discovery/arc49-summary.tsv)
  and the [follow-up](discovery/arc50-summary.tsv). Two overlays
  failed to build after the branch changes and received no timings.
  With an adapter, the [combined build](discovery/arc51-summary.tsv)
  gained 42.07% over its control. Both arms got much slower during
  the intermediate comparison. Do not infer a standalone gain from that run.
- The [countdown trial](discovery/arc71-summary.tsv) by itself saved
  6.52% in four pairs. Eight optimized tests then failed on the linked
  builds. The dispatcher compared against the inner function even when
  compilation had installed an outer function to check the list controls.
  Sharing a constant closure passed an unoptimized test but still failed
  eight optimized tests in each of [three builds](discovery/rejected.tsv).
  None of those builds was timed.
- Naming the generated guarded entry restored all eight tests. Compare
  [before](tally76-breakdown.tsv) and [after](tally80-breakdown.tsv).
  Full response steps fell from 346,881 to 303,534, calls from 120,801
  to 78,437 and allocated pairs from 295,936 to 278,917. Writes stayed
  at 3,066 and futures at 645. Inclusive counts overlap. The exclusive
  counts partition the work. The top-level call still accounted for
  131,588 steps, 39,887 calls and 159,116 pairs outside its children.


### Optimized linked calls before the new reference

The [linked comparison](discovery/arc81-summary.tsv) on the corrected
#223 runtime measured 133.295 to 77.477 ms for the full response
without counted recursion. With that recursion active, a separate
comparison measured 134.348 to 71.598 ms, a 46.96% paired gain. Both
won all five pairs. Direct comparison gave 7.86% for counted recursion
and 6.08% on notification. The additional traversal validation change
saved 0.54% in four of five pairs. Leave it out. Keep these samples
separate from the refresh and reference acceptance.

The [interaction comparisons](interaction.tsv) have identical outputs,
including visible writes, observed calls and displaced controls.
The [map and membership diagnostic](diagnostic-223.txt) first failed
one instrumentation check. The public membership function had no
private target. Its three callbacks correctly left private visits at
zero. The revised check preserved the shared-suffix assertions, added
a direct control, then verified one, three and three visits inside
three mapped calls with the installed target. All 25 tests passed.
The two experiments reduced the total from 303,534 to 266,823 steps.
They are separate from the linked acceptance candidate.

## Discovery on clean merged #223

The [four builds](discovery/arc44-builds.tsv) used the same fresh #223 Studio standard baseline. Separate five-pair comparisons gained 33.14% with bounded calls and 9.63% with dispatch alone. Dispatch alone fell short of the 10% discovery target. Together they gained 39.97%, winning all five pairs against each component. Adding recursive returns saved another 12.15% relative to the combination. The complete build improved from 133.797 to 71.613 ms (46.56%, five wins). The one-field case improved 27.23% and notification improved 46.98%. See [all controls and comparisons](discovery/arc44-summary.tsv) and the [raw pairs](discovery/arc44-pairs.tsv).

The complete build passed 196 targeted tests on the Studio. A separate M4 run matched 1,742 outputs in eleven groups. The 14 new three-way parity inputs include a print check that preserves the two shared tails after a mutation. Hold separate map and membership trials for a fresh baseline.
