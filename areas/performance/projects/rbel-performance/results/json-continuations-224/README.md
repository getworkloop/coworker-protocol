# Following live Bel calls on clean #224

The [verified improvement](https://github.com/getworkloop/coworker-protocol/pull/224)
landed as `def60fb29ff2bc1619bc176a73989346b754afc2`. Its tree
`bc5be15b685cb5268eb814b75bdd2e906502e8fb` matches the accepted
`7a44ef06` exactly. [Source and digests](m4-main-224/source.json)
link the reused [suite](m4-main-224/suite.txt) to
[verification](verified-224/summary.json). The archived JSONL files
retain alternating order and the actual measurements for both arms.
Control rows compare two copies of the reference. See the
[caller inputs](verified-224/callers/workloads.rbel.md),
[branch replays](verified-224/choicecall/workloads.rbel.md) and
[extra micro repeats](verified-224/micro-locations/).

## Fresh M4 Max measurements

The AC-powered M4 Max used the pinned PGO build. These are five fresh
samples per case. The full response is unchanged including its LF,
the original schema argument and the complete expected result. All six
documents have [raw measurements](m4-main-224/). We also keep the
empty object, width, depth, number and string controls.

| Public call | Median in ms | Range in ms |
| --- | ---: | ---: |
| `codex-thread-start-decode` | 47.066666 | 46.346625–47.320167 |
| `codex-thread-start-decode-plain` | 46.850625 | 46.618125–50.387708 |
| `json-decode-empty-object-schema` | 0.563279 | 0.531271–0.568663 |
| `json-decode-one-field` | 1.686621 | 1.665329–1.883708 |
| `json-decode-one-field-object-schema` | 1.938754 | 1.874158–2.241996 |
| `json-decode-one-field-property-schema` | 2.517808 | 2.396342–2.696246 |
| `json-decode-string-1` | 0.440387 | 0.437392–0.452200 |
| `json-decode-string-8` | 0.457371 | 0.439608–0.493317 |
| `json-decode-true` | 0.419462 | 0.401708–0.617792 |
| `json-decode-true-boolean-schema` | 0.635058 | 0.620779–0.710788 |
| `json-decode-notification` | 2.607000 | 2.593875–2.633584 |

The [profile](m4-main-224/profile.txt) used 79 additional checked
calls with [the sample window inside evaluation](m4-main-224/meta.json).
The 1,422 samples include 274 exclusive in evaluator dispatch, 105
in free and 77 in tiny allocation. The library appears in 422 stacks.
Time in symbol lookup, literal calls and the library overlaps.

## Independent Studio exploration

The [fresh Studio measurements](studio-224.tsv) used `no-pgo` builds
on the same tree. Only compare arms within each machine and build
configuration. `no-pgo` builds inform discovery.

Before the refresh, the [separate and incremental results](discovery/arc98-summary.tsv)
used #223. The final [linked build](discovery/arc100-summary.tsv)
improved the complete response 45.85% against that baseline, with
214 targeted tests. The guard repair alone improved it 0.84%.
[Lookup and callback diagnostics](arc99-traces.txt) show the
difference between a counted event and a measurable time saving.
They are independent of the acceptance run.

## First combined trial

The [three Studio builds](discovery/arc104-builds.tsv) have the same
runtime trees as the M4 exploratory builds. The table reports
[paired medians](discovery/arc104-summary.tsv) from [five alternating
pairs](discovery/arc104-pairs.tsv) on the Studio against clean #224.

| Change | Focused tests | Full decode | Gain |
| --- | ---: | ---: | ---: |
| One-list callback, membership, selector and scan changes | 28 | 64.422 ms | 9.78% |
| Cold expansion, paired arguments and local lowering reuse | 18 | 69.869 ms | 2.73% |
| Combined | 46 | 62.450 ms | 12.88% |

The combined build won all five pairs against each component alone.
Adding the call changes to traversal saved 2.89%. Adding traversal to
call changes saved 10.71%. The A/A difference was −0.47%. Notification
improved 7.34%, one field 5.87% and plain 12.96%.

On the M4, the [PGO location controls](w225a/summary.tsv) replayed
65 cases under the two original path lengths against #224. Each arm
and length had five A/A, five screening and ten fresh swapped pairs.
All three arms cleared the material thresholds on repeat. The combined
32-item list walk added 604.5 ns (5.24%) and 569.5 ns (4.94%). The
single traversal arm had two percentage flags at length 40, eight-cell
append (+251 ns) and last-row lookup (+84 ns). Repeat their callers
in acceptance. No discovery measurement counts toward acceptance.

The [callback checks](w225a/checkMap.jsonl) store the initial expectations
and all four outputs in order, clean main, traversal only, calls only and
combined. Two initial expected strings printed repeated tails twice.
All four builds printed the same sharing labels for these aliases.
Keep that stronger output check in native and Wasm parity.

## Smaller trial after isolation

The [first M4 review](first-225/review.md) explains why the larger
trial was rejected, including the timing failure and caller flags.
The [fresh Studio comparisons](discovery/arc109-summary.tsv)
use the same runtime sources as the M4 isolation. The traversal
plus tail recurrence variant (walktail) passed 39 focused checks,
saved 10.35% on full decode and 90.90% on the 32-item walk in five
alternating pairs. Keep cold constructors and expression reuse out
of this version. Check native and Wasm again on the exact commit.
