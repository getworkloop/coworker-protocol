# Guard and key lookup experiments

Use separate `no-pgo` builds on the M2 Max with the pinned compiler.
Control links contain five A/A pairs. Trial links give five alternating
pairs in seconds on the same host. Keep the greater of twice the observed
variation or 10% as the discovery threshold and require four wins.
The full response always includes the original schema. In the table it
is the primary wherever the benchmark is codex-thread-start-decode.

| Trial | Primary | Threshold | Paired gain and wins | Secondary full response |
| --- | --- | ---: | ---: | ---: |
| Data scan before branches | codex-thread-start-decode | [10.00%](early-control.jsonl) | [13.06% in 5/5](early-trial.jsonl) | — |
| Data scan | codex-thread-start-decode | [10.00%](scan-control.jsonl) | [16.61% in 5/5](scan-trial.jsonl) | — |
| Closed branch with an unread tail | json-decode-true | [10.00%](closed-control.jsonl) | [0.31% in 3/5](closed-trial.jsonl) | [0.80% in 3/3](closed-response.jsonl) |
| Opaque payloads | codex-thread-start-decode | [10.00%](keys-control.jsonl) | [24.13% in 5/5](keys-trial.jsonl) | — |
| Lexical projection | codex-thread-start-decode | [10.00%](reach-control.jsonl) | [9.90% in 5/5](reach-trial.jsonl) | — |
| Data scan and opaque payloads | codex-thread-start-decode | [10.00%](payload-control.jsonl) | [32.37% in 5/5](payload-trial.jsonl) | — |
| Bounded keys | codex-thread-start-decode | [10.00%](bounded-control.jsonl) | [24.29% in 5/5](bounded-trial.jsonl) | — |
| Data scan and bounded keys | codex-thread-start-decode | [10.00%](final-control.jsonl) | [33.43% in 5/5](final-trial.jsonl) | — |
| Bel suffix helpers | string | [10.00%](suffix-control.jsonl) | [22.27% in 5/5](suffix-trial.jsonl) | [9.76% in 3/3](suffix-response.jsonl) |
| Inline unary forwarders after the helpers | string | [10.00%](forward-control.jsonl) | [0.22% in 4/5](forward-trial.jsonl) | [-0.25% in 1/3](forward-response.jsonl) |
| Scans, bounded keys and suffix helpers | codex-thread-start-decode | [10.00%](combined-control.jsonl) | [40.83% in 5/5](combined-trial.jsonl) | — |

The first data scan used the scope and guard changes. The rest
use the combined branch and operand code from the same pinned
compiler tree. The closed branch change and lexical projection
both fell short. Omit them.

An untimed instrumented replay with branch evaluation showed
637 callbacks inspecting 1,574,960 values in a character-table
lookup guard. The capture contained a large table, even for
comparisons that only read the first key. The [first profile](before.json)
used the improved data scan. The private Bel change allows
a comparison of eligible keys without reading the values.
Compare the combination to the key change alone [11.02% in 5/5](after-keys.jsonl)
and the data scan alone [19.72% in 5/5](after-scan.jsonl). These overlapping gains do
not add. The [second profile](after.json) found 221 of 1,465
samples under the read-only loop callback. Both profiles use
a separate 15-call diagnostic replay. The files give inclusive
counts on the main thread, once per sample, for selected functions.

Review identified a possible cost for repeated aliases of the
same long key. Decline before walking a pair key if an atom is
requested and bound text checks to 64 characters. Keep longer
or unfamiliar inputs on the ordinary path. Check both sides of
the bound and ensure a cyclic table declines even when the
first row looks like a hit. The revised keys-only trial passed
81 focused tests. The bounded combination passed 85, the compiler
fingerprint and both decoder regression documents.

The bounded combination improved the original checked response
from 498.218 to 331.231 ms. The gain over bounded keys
alone was [12.17% in 5/5](after-bounded.jsonl). Adding bounded keys after the scan saved
[20.15% in 5/5](bounded-after-scan.jsonl). A [secondary comparison](final-small.jsonl) found
little movement on small inputs.

## Returning the original suffix

A separate experiment replaced a general predicate call inside a
read-only loop with tail recursion in the private Bel library. Use
the [replay generator](reproduce-strings.py) from the repository
root to reconstruct 89 calls with their original remaining input,
including the expected suffixes. On the common branch and operand
build the suffix helpers improved that replay by 22.27%. The
additional compiler change to inline forwarders had little effect.
Omit it. The separate secondary result uses three pairs.

Combining all three changes took the checked response from
576.683 to 341.203 ms in the five discovery pairs. The baseline and
candidate ranges were 536.238–623.096 and 310.281–440.183 ms.
To check the incremental benefit despite that wide range,
compare to the bounded combination [15.91% in 5/5](after-both.jsonl) and to the suffix
helpers alone [36.91% in 5/5](after-suffix.jsonl). Keep all three and repeat acceptance on
the complete checked response after rebasing. The combined
build passed 87 focused tests, the compiler checks and both
JSON regression documents. Its [small cases](combined-small.jsonl)
include the one-character string, one field and true.

## Other experiments

The earlier suffix experiment ran before the combined branch
and operand changes. It missed the 10% threshold on a single
repeated character. The actual strings justified another trial
on the newer base. The other trials below use the common branch
and operand build and did not advance.

| Trial | Primary | Threshold | Paired gain and wins | Secondary full response |
| --- | --- | ---: | ---: | ---: |
| Repeated ordinary character | ordinary-string-113 | [10.00%](repeated-control.jsonl) | [2.23% in 5/5](repeated-trial.jsonl) | — |
| First replay of the original strings | string | [10.00%](actual-control.jsonl) | [19.88% in 5/5](actual-trial.jsonl) | [7.78% in 3/3](actual-response.jsonl) |
| Borrowed dynamic stack traversal | codex-thread-start-decode | [10.00%](stack-control.jsonl) | [8.78% in 5/5](stack-trial.jsonl) | — |
| Pure initializers | json-decode-one-field-property-schema | [10.00%](initializer-control.jsonl) | [2.48% in 5/5](initializer-trial.jsonl) | [2.37% in 3/3](initializer-response.jsonl) |
| Live associations | json-decode-true-boolean-schema | [10.00%](forms-control.jsonl) | [0.26% in 4/5](forms-trial.jsonl) | [-1.04% in 0/3](forms-response.jsonl) |
| Primitive result handoff | json-decode-notification | [10.00%](call-control.jsonl) | [1.57% in 4/5](call-trial.jsonl) | [-1.58% in 0/3](call-response.jsonl) |
| Register instructions | codex-thread-start-decode | [10.00%](registers-control.jsonl) | [0.12% in 3/5](registers-trial.jsonl) | — |

Three earlier builds stopped before timing. Correcting the
cycle fixture let the borrowed traversal test both a finite
spine and a cycle. The primitive result test needed a stack
containing a location frame. The first register trial hit
an invalid dynamic binding in the new test and then exposed
a real difference on an aliased decimal during a separate
comparison. The revision used weak references and matched
the original on that comparison. It gained too little to
pursue. Separate mixed notification checks are available for
the [borrowed traversal](stack-notification.jsonl) and
[register implementation](registers-notification.jsonl).
