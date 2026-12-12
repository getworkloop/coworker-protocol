# Hand off typed arguments without reconstructing the call

[PR #211](https://github.com/getworkloop/coworker-protocol/pull/211)
enters the live predicate with the original continuations and passes
simple trailing parameters to the existing bounded binder. The arity
test caught a case that should stay on the evaluator path. The final
version checks the length first. Neither the JSON reader nor the
benchmark changed.

## Reference comparison

Use the pinned default profile-guided build on an M4 Max on AC. The
[record](verification-summary.json) identifies both revisions, build
hashes and timings. Run the [verification procedure](../../pipeline/README.md)
on 2128b04e and c3e9261a with one pair per group. Separate processes
use equal-length executable paths and alternate order. Prepare the
input and schema before the timed call to `std/json/decode`.

The [five A/A pairs](noise.jsonl) set a 3.08% floor for the one-character
case. It gained 11.60% in [five screening wins](screen.jsonl), then
14.09% in [ten fresh wins](confirm.jsonl) after swapping execution paths.
The paired median saving was 1.0741 ms. That document includes the
eight other micro cases. The remaining comparisons use five pairs.
Times are independent medians in milliseconds. Percentages are medians
of within-pair savings.

| Input | Before | After | Gain | Wins |
| --- | ---: | ---: | ---: | ---: |
| [One character](confirm.jsonl) | 7.628 | 6.603 | 14.09% | 10/10 |
| [One field](confirm.jsonl) | 12.484 | 11.357 | 8.20% | 10/10 |
| [Control prefix](string-costs.jsonl) | 4.581 | 3.561 | 21.06% | 5/5 |
| [Notification](benchmark-json-decode.jsonl) | 82.145 | 77.360 | 5.60% | 5/5 |
| [Response without schema](thread-start-plain.jsonl) | 2,484.241 | 2,368.733 | 4.47% | 5/5 |
| [Response with schema](thread-start.jsonl) | 2,474.182 | 2,367.664 | 4.32% | 5/5 |

The [scaling cases](decode-scaling.jsonl) and other JSON checks had
no median paired slowdown above 10%. The [full suite](suite.txt)
took 90.90 s for correctness versus 95.36 s at baseline. All 130
workloads had five samples, and 107 met their target in each build.
The reader paste measured 0.434 ms, and the closure call took 152 ns.
Two suite flags cleared with ten fresh pairs. Tokenizing words gained
5.65% in the [micro repeat](repeat-benchmark-0-micro.jsonl), and
public-get-first-id gained 7.39% in the [nano repeat](repeat-benchmark-0-nano.jsonl).

The smaller paired slowdowns were 1.71% for loaded-two-writes-withs-dynamic
(8 of 10), 2.35% for scope-overflow-miss-prepared (8 of 10), 2.30% for
vm-uncaptured-fixed-two (7 of 10 with one tie) and 2.58% for
vm-uncaptured-rest-two (9 of 10). The first case improved in the original
suite. The other three slowed down. The [repository checks](https://github.com/getworkloop/coworker-protocol/actions/runs/49012961175),
native checks and Wasm checks passed on c3e9261a.

## Merged main

The [clean rebuild](main/baseline.json) of 371ce045 matched the
verified tree and suite. Five fresh samples on each of 61 cases gave
2,372.256 ms with schema (2,354.902–2,381.985 ms) and 2,362.279 ms
without it. The one-character case took 6.408 ms, and the notification
took 75.497 ms. The first independent scaling medians for
decode-empty-object-schema and decode-true rose by 10.5% and 11.2%
from their pre-merge values. In [ten fresh pairs](main/recheck-scaling.jsonl)
of the two binaries, merged main was 6.59% and 1.56% faster respectively.
Each won seven pairs. Among the 44 cases the largest paired slowdown
was 4.01%. The initial signal did not repeat.
