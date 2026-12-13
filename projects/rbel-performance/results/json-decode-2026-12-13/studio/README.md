# Studio diagnostics alongside draft #227

These experiments were queued on clean #226 plus the recorded overlays while #227 was under review. They are unmerged. Use their counts to pick a question for a future assignment. Only the [standard-build comparison](arc211-summary.tsv) measures elapsed time. No result in this directory contributes to M4 acceptance.

[Check outcomes](checks.tsv) give the actual test counts, runtime tree and missing filters. The [ordered patch manifest](patches.tsv) identifies the scratch variants by filename and SHA-256. Run numbers here identify local trials on one Studio. Each probe used the original input and an independent build. Differences of a few pair allocations between builds can reflect which live weak references prevent storage reuse.

| Run | Observation | Disposition |
| --- | --- | --- |
| 204–205 | [Direct delivery](arc204-joined.txt) reduced evaluator transitions from 78,175 to 77,730. The [site probe](arc205-sites.txt) removed 7,014 current-expression links and 890 machine links. Some conditional and function wrapper allocations varied. | Keep the strong and weak ownership tests. |
| 206, 208, 210 | [Return routing](arc210-fwd.txt) lowered scheduler visits from 78,175 to 33,522 while retaining 35,698 evaluations. [Scope counts](arc208-scope.txt) found 8,044 fallback bindings, including 4,335 plain empty captures. | The first test took one extra cdr and wrote to nil. After correcting the test, both controls passed and both experiments passed 38/38. Park the scheduler change. Reuse of 1,289 lexical allocations is a hypothesis. |
| 207, 211 | [Pending bindings](arc207-bindings.txt) passed 53 tests. The standard build saved 1.91% on the response, 1.47% on one field and 2.41% on a one-byte read against the #227 runtime. | Below the 10% discovery aim. The handoff-only build lacked the requested `group_scope::current_tests` filter. No result from that arm was accepted. See [builds](arc211-builds.tsv) and [pairs](arc211-pairs.tsv). |
| 209, 213 | Immediate operand and child transfers passed 30 enabled and seven disabled checks in each instrumented arm. The two stripped versions passed 29 and 32 enabled checks plus seven disabled each. | A separate source-marker experiment failed `source_delivery_retains_distinct_caller_frames_and_real_initializer_marks` at `handoff.rs:1011`, observing zero instead of one. It must remain out. That overlay is absent from #227. |
| 212 | The [field count](arc212-fields.txt) measured 706,776 new-pair reads, 1,223,193 restored-pair reads and 145,421 new pairs on warm full decode. Plain used 1,923,594 reads and 144,158 pairs. | This counter collapsed locations into its observer. Use it only for totals. The [separate span probe](arc212-spans.txt) attributes visits by location. |
| 214 | [Private selector and stack returns](arc214-linked.txt) reduced evaluations to 33,933 and private frames to 13,198, with 3,066 writes. The combined diagnostic passed 15 tests. | No wall-time evidence. The base comparison missed `nested_rest_`, and the independent retirement variant missed `direct_delivery_counts`. Treat both check sets as incomplete. |

## What the pair reads mean

Of 57,972 reads on original input cells, 50,348 repeated at the same site and 25,834 occurred within a single syntax revision. Compact checks accounted for 40,227 reads, including 38,442 repeats. Six numeric suffix walks accounted for 6,726. Separate sites accounted for 197,512 handler key reads and 131,669 form-list link reads. Categories can overlap. Neither the counts nor the difference between plain and schema attribute elapsed time.

The main risk in caching a scan is invalidation through a different evaluator or alias. Preserve the exact bound, first match, unknown tail, dynamic shadows, partial writes and any visible expansion. An input-dependent shortcut or cached decoded value would invalidate the experiment.
