# Full response after #226 and the next compiler trial

The M4 Max on AC measured the optimized native executable on clean
[main after #226](https://github.com/getworkloop/coworker-protocol/commit/0894e64784a8951dc9c5096879be98a4f31fe994).
The caller is public `std/json/decode`. Keep the 1,785 bytes, final LF,
`codex-app-server/response-schema` and complete expected result. The
plain control omits the schema. Each row uses five fresh checked warm
samples. The full goal is 1 ms. The 100 ms checkpoint passed on #223.
Five of the nine smaller cases meet 1 ms.

| Public call | Median in ms | Range in ms |
| --- | ---: | ---: |
| `codex-thread-start-decode` | 31.199625 | 30.710458–33.098875 |
| `codex-thread-start-decode-plain` | 32.045250 | 30.348250–35.140167 |
| `json-decode-empty-object-schema` | 0.510533 | 0.504558–0.553825 |
| `json-decode-one-field` | 1.454112 | 1.420012–1.560421 |
| `json-decode-one-field-object-schema` | 1.680846 | 1.638092–1.818917 |
| `json-decode-one-field-property-schema` | 2.189792 | 2.132838–2.273129 |
| `json-decode-string-1` | 0.404529 | 0.394254–0.425704 |
| `json-decode-string-8` | 0.390529 | 0.387996–0.421400 |
| `json-decode-true` | 0.361308 | 0.356392–0.366792 |
| `json-decode-true-boolean-schema` | 0.586333 | 0.561208–0.649958 |
| `json-decode-notification` | 2.253166 | 2.202125–2.856375 |

[Source and report hashes](m4-main-226/source.json) tie the merged tree
to the [accepted candidate](verified-226/acceptance.md). The tree matched
exactly. We reused its [five-sample suite](m4-main-226/suite.txt) and
rebuilt the executable for all 61 affected workloads. The six documents
yielded 305 separate checked observations. The [raw comparison](verified-226/)
includes both the previous and fixed references, including repeats, path
controls and caller checks. The fixed reference remains #213. See the
[interrupted run](verified-226/interrupted.md) for the incomplete Rust
transcript before the successful rerun. The earlier withheld implementation
and its live conditional issue were addressed before #226 merged.

## Independent review and rebuild check

After merges #222 through #226 an independent reviewer checked the
revisions, CI, pairing, thresholds, caller interpretation and sampled
live state. The reviewer confirmed the performance evidence and identified
[drift in the first readings](rebuild/initial.tsv). All 61 clean medians
were slower than the prior candidate readings. Four scaling cases differed
by more than 10%. Width two with properties was also 11.39% slower than
the previous clean baseline.

Compare the two executables from the same Git tree on each document.
Use verified copies at matched paths, five A/A pairs, ten alternating
pairs and ten more after swapping paths. Repeat the full scaling document
against #225 as well. Keep the original measurements. The [paired
results](rebuild/summary.tsv) report positive values for slower trials.
Across both placements the full case moved +2.33% and plain moved +0.44%.
No same-tree case moved even 5% in absolute value across both placements.
Width two with properties improved by 5.34% against #225. The broad drift
did not recur. The original clean measurements above remain the reference.

The [sampled profile](m4-main-226/counts.json) covers 1,546 samples,
1,534 inside evaluation. Of those, 501 include `symbol_call_prefix`,
458 include `fast_library` and 422 include `dispatch_applylit`. These
stacks overlap. The unobserved control was 31.326 ms. Sampling raised it
to 36.479 ms. Prioritize work across calls, including private returns,
parameter binding, and validating the live sources once per guarded use.

## Discovery on the Studio

The Studio runs standard builds in its own queue. Its [#225](studio-225.tsv)
and [#226](studio-226.tsv) samples are independent of M4 timing. Tables in
[discovery](discovery/) use positive values for speedups. Each comparison
here has five pairs. Use the build manifests to identify shared source.

- **arc195** used #225 as the base. The guard variant carries the #226
  runtime. Just joining warm query calls added little. Including cold
  entry and the source and literal reads improved full decode by about
  5% over that guard. Keep these changes together for the next comparison.
- **arc198** measured fresh rest calls, constructor splices and retained
  quote arguments. Rest alone saved 0.87% on the full caller. Constructors
  with quote arguments saved 10.87%. Together they saved 11.93% on the
  full caller and 16.15% on one field. Compare the complete arms directly
  because they overlap.
- **arc203** pinned clean #226. The guard repair alone cost 0.57% on
  the full response with zero wins in five. Against that repair, the
  constructor arm improved 11.66% and the full combination improved
  17.63% on that response and 19.04% on one field. The latter saved
  7.97% on the response over the constructor arm directly. All four
  comparisons against repaired or constructor builds won five of five.

## Live behavior and operation counts

The [focused checks](checks/runs.tsv) and [named tests](checks/focused.tsv)
include separate instrumented builds. The counters describe work on the
original input. They do not measure time.

- Check the finite source spine before walking the unmatched part of a
  helper or marker body on reattachment. The probe reproduced extra visits
  on #225 and #226 for `rbel/builtin-applylit`, `bqthru`, `bqexpair`,
  `rbel/source-mark` and `smark`. The finite edits retained visible
  behavior. Compare normal execution, the disabled compiler and a control
  without the frame plan. Each revision exercised two markers, three edit
  shapes and five states. Verify refusal and restoration before timing
  the repair alone. No crash was used as a timing input.
- Compare the exact expansion graph, including aliasing, for 19 shapes
  under three histories. Recheck real binding and constructor effects.
  Preserve the shared operand if the caller can still reach it. Rest and
  quote paths can reuse a spine only under the ownership checks.
- Link membership and lookup through the live predicate searches. Check
  private publication and fallback order, including first entry and edits
  in flight. The suffix probe counted 88 complete misses covering 2,816
  rows and 437 subsequent skips covering 13,984 rows. It avoided 525
  callback machines and 2,100 evaluator steps.
- A row-link probe cut link reads from 141,640 to 70,820. A separate
  source and expansion probe went from 65,445 + 63,567 reads to 4,200 +
  25,326. These counts overlap. A combined diagnostic counted 78,175
  evaluator transitions and 145,415 pairs. Additional return-path and
  delivery probes remain separate.

The compiler-disabled rest census in arc192 exceeded its time limit.
That run also lacked the intended cold diagnostic filter. The focused
arc194 runs supersede those checks. The arc196 diagnostic for consecutive
forms could not move a value with a destructor and was replaced in arc199.
The first arc200 late-publication test needed an explicit Boolean type
for its closure parameter. The corrected arc201 combined build passed 100
focused Rust checks, 19 disabled checks and 23 compiler tests. These
discovery results do not count toward acceptance.

## Isolated optimized comparisons on the M4 Max

The [plan](separate/plan.json) records the patch order. In [these
tables](separate/summary.tsv) positive changes mean slower. Use five
A/A pairs, five screening pairs and ten new pairs after swapping paths.
The table below gives median paired savings in the last ten pairs.

| Change | Full response | Wins | One field | Wins |
| --- | ---: | ---: | ---: | ---: |
| #226 to finite guard repair | 0.22% | 5 | 3.04% | 7 |
| Repair to constructor and rest | 7.57% | 10 | 16.20% | 10 |
| Repair to combined | 16.26% | 10 | 20.43% | 10 |
| Constructor and rest to combined | 4.84% | 10 | 0.66% | 6 |

The guard repair lost its first full screen by 7.23%. Its repeat
split five each. Keep it for correctness and make no speed claim.
The combined build saved 23.13% on notification against the repair.
One-byte reads were noisy and 2.12% slower in the same comparison.
Recheck the real read and caller paths during acceptance. The extra
search and traversal work earns its place primarily on the complete
response. The predeclared primary is the original schema-checked input.
Start fresh on the exact proposed commit against clean #226 and fixed
#213 before considering any merge.
