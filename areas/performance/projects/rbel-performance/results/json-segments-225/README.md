# Full decode after #225

[PR #225](https://github.com/getworkloop/coworker-protocol/pull/225) verified
`56ce59ec23308267c8e51d9c62b440ccb628daf1`. Main merged as `5a6a409d6f8260f34880e630ec2b98c9e29b64db`. Both have tree
`ab1bfcaefd70a6b8c51524a50da8d4007575c464`, so the clean refresh reused the verified 130-workload
suite with SHA-256 `b22b7ec9d4d029780cd1110bf393541eb6894e5acfdbc36d7e536c433dfc920a`. See the [verification manifest](verified-225/summary.json),
[paired results](verified-225/report.md) and [clean source record](m4-main-225/source.json).
The M4 Max on AC measured a 14.78% gain and 6.713 ms paired saving in
confirmation. Review the [earlier attempts and repairs](../json-continuations-224/README.md)
alongside the [experiment log](../../experiment-log.md).

## Clean M4 Max measurements

Each row shows five checked samples from a fresh optimized build. The primary
is the full public decode with the original 1,785 bytes including LF,
the response schema and the exact complete result. The plain input
and nine smaller cases retain their original expectations and thresholds.

| Public call | Median in ms | Range in ms |
| --- | ---: | ---: |
| `codex-thread-start-decode` | 39.057458 | 38.326375–40.129417 |
| `codex-thread-start-decode-plain` | 38.250583 | 37.937250–43.723791 |
| `json-decode-empty-object-schema` | 0.491992 | 0.485904–0.499817 |
| `json-decode-one-field` | 1.407867 | 1.395904–1.510967 |
| `json-decode-one-field-object-schema` | 1.646012 | 1.607071–1.671625 |
| `json-decode-one-field-property-schema` | 2.106546 | 2.059537–2.119721 |
| `json-decode-string-1` | 0.388254 | 0.386742–0.390296 |
| `json-decode-string-8` | 0.391146 | 0.388412–0.397367 |
| `json-decode-true` | 0.357142 | 0.353971–0.363125 |
| `json-decode-true-boolean-schema` | 0.560046 | 0.554033–0.563012 |
| `json-decode-notification` | 2.307125 | 2.232000–2.824083 |

From #219 to #225, median full response time fell by 102.592 ms (72.43%). That is a 3.63× speedup on this input. The 100 ms checkpoint first passed at #223.
The [clean series](clean-m4.md) and [individual samples](clean-samples.tsv)
use comparable builds on the same machine. The [full suite](verified-225/suite.txt),
[screening](verified-225/primary/screen.jsonl) and
[confirmation](verified-225/primary/confirm.jsonl) use the verified revision.
Review the [caller checks](verified-225/summary.json) for the present and frozen
references before interpreting small changes in isolation. The [one-byte read](verified-225/one-byte/summary.tsv)
was repeated at two executable path lengths against both baselines.
See the [alternating pairs](verified-225/one-byte/pairs.tsv).

The [direct end-test stress loop](verified-225/somecall/base213/repeat-totals.json)
retains its aggregate flag against frozen #213. It repeats the identical
primitive expression 8,000 times and added 16 ns per call, or 128 µs in all
(+11.64%). Public map on one and eight items added 6.66% and 6.31% versus
#213. Both [public folds](verified-225/lengthcall/base213/repeat-totals.json)
improved by more than 23%. Against #224, [public map](verified-225/somecall/base224/repeat-totals.json)
and [both folds](verified-225/lengthcall/base224/repeat-totals.json) improved.
No public caller crossed both regression thresholds. The [certification record](verified-225/summary.json)
includes the other cumulative and location checks.

After timing, a [separate replay](m4-main-225/profile.txt) sampled the checked
call 1450 times. Inclusive counts include run step (1437), fast library (463), enter known (439), dispatch applylit (394), symbol call prefix (454), execute (288), invoke (228), selected (168), fold activation (82).
One sample can contain several of these functions. The counts identify
where to look and cannot be summed to estimate savings.

## Compiling through the caller

The [286 focused M4 checks](checks-225/m4-accepted.txt) cover the accepted
runtime, including live callbacks and shared binding state. The follow-up
compiler passed [59 focused tests on the Studio](checks-225/studio-next.txt).
The earlier [268 M4 checks](checks-225/m4-standard.txt) and
[300 M4 compiler checks](checks-225/m4-linked.txt) used the sixth revision,
which failed on one-byte reads. Those checks document the experiment's history.

The compiler can stop a region after a committed assignment, resume a caller with
its actual argument future and preserve a captured location through
subsequent calls. Guarded returns can finish without constructing an
intermediate evaluator step. Stack lookups share the checked portion
of a live stack between adjacent calls. Every pair write invalidates
the index, including edits from another evaluator. A selective predicate
scan checks its live operators, the prefix and the remaining suffix.

Keep the [diagnostics including failures](checks-225/tests.tsv) and
[operator and template tests](controls-225/tests.tsv) separate from timings.
The failed disjunction, forwarding and alias probes stopped their specific
variants. The source alias repair landed in #225. The earlier frame diagnostic
also observed different allocation totals across identical results.
A follow-up compared all 24 initializer schedules on three builds with
the compiler enabled and disabled. Compare [ordinary](checks-225/124-old.txt)
and [forwarded](checks-225/124-forward.txt) traces. The [stack and lookup
counts](checks-225/127-linked.txt) motivate avoiding repeated validation.

## Studio discovery

The Studio experiments began on clean #224 with the traversal and
binding variants applied in isolated `no-pgo` builds. Keep the local
reference of each row. Percentages are paired gains and do not add.

| Change | Reference | Candidate | Full decode gain |
| --- | --- | --- | ---: |
| [Writing prefix with the real pending caller](discovery/arc119-summary.tsv) | active | segment | 11.86% |
| [Function with a pending initializer](discovery/arc119-summary.tsv) | active | wrapper | 4.31% |
| [Both call boundaries](discovery/arc119-summary.tsv) | active | joint | 15.40% |
| [Share a checked stack suffix](discovery/arc129-summary.tsv) | both | stacked | 4.41% |
| [Link literal operands](discovery/arc129-summary.tsv) | stacked | lit | 1.44% |
| [Split predicate traversal](discovery/arc133-summary.tsv) | regions | split | 3.36% |
| [Separate cold setup experiment](discovery/arc145-summary.tsv) | split | both | 1.13% |
| [Linked compiler on the earlier binding fix](discovery/arc154-summary.tsv) | storage | linked | 23.18% |
| [Accepted revision](discovery/arc172-summary.tsv) | main | hotcold | 16.17% |
| [Linked compiler on the accepted revision](discovery/arc172-summary.tsv) | hotcold | next | 22.98% |

The earlier comparison used [the Studio storage experiment](discovery/arc150-builds.tsv)
`2a98d359fafb23f45e4156b3b319f29088078914` and the tested linked subtree
`40d6bc06f9f8623f673c77038d7974412beabefa`. The sixth M4 trial used a different subtree, `0bc1ce9909ffe3d462a7bce695eccb03c69e36ee`.
In the Studio experiment, full decode went from
63.257 to 48.559 ms and plain decode from 62.978 to 48.050 ms, with
five wins each. One field improved 4.82% and the notification 6.23%.
See [builds](discovery/arc154-builds.tsv) and [pairs](discovery/arc154-pairs.tsv).
Two further arms used a test filter from the forwarded scan experiment,
so neither received a timing. A [fresh run](discovery/arc157-summary.tsv)
used the correct tests. Keep its timings separate from acceptance.


The last two rows use the [accepted subtree and its extension](discovery/arc172-builds.tsv).
The runtime in #225 was `4741161e04d4d6f5dadb5dc9640dc9e09e3f73f7`.
The linked compiler trial used `f5e89a223d6e127379c56914a5207ae6b542081b`.
It reduced full decode from 60.776 to 46.711 ms, winning all
[five pairs](discovery/arc172-pairs.tsv). The paired median saving was
13.965 ms. The one-byte read took 2.950 and 2.965 ms respectively.
Only a fresh run on the M4 Max against clean #225 can qualify this extension.
