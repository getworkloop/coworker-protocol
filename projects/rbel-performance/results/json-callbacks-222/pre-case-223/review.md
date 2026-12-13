# Second measurement on #222

37ab7d1 passed the original confirmation, suite and continuous
integration checks. Reject this candidate. Another private evaluator
using the same quote descriptor and revision but a different expansion
could replace the quote of `alternatives` inside the `case` transformer.
The callback returned `(a v)` instead of raising
`expected a callable value`. The complete result, error and cache
behavior all matter.

See the direct regression in `projection_rechecks_private_case_quote_at_same_revision`.
The original same-revision conditional now matches ordinary evaluation.
The common issue with shared private expansions also affects existing
case selection on #222. Isolate and measure its repair independently.
The CI digest in the summary identifies the head that ran. It does
not qualify this build for merging.

## Comparing the two paths

The per-site JSON lines record the operation, changed target, observed
shortcut and ordinary result. All checks used separate untimed builds.

| Runtime | Comparisons | Different answers |
| --- | ---: | ---: |
| [Unmodified #222](original-222.jsonl) | 23 | 20 |
| [Second callback build](second-head.jsonl) | 33 | 21 |
| [Owner check and callback](owner-check.jsonl) | 34 | 0 |

The second head included 22 plain cases and 11 callback cases. The
other two runs include the implicit-default case. The last run also
includes the 11 callback cases. Both paths must return the original
value or raise the same error. The first attempt at a repair checked
three sites directly. It cleared six failures but missed changes to
template leaves. Retire that guard.
