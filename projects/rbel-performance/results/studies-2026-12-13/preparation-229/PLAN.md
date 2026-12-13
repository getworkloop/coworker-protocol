## December 13 · Repeated preparation and validation on clean #229

M2 Max Studio discovery by the RBel performance worker. Live main
`b6f76fd2` and its runtime tree `57344257` verified. Leave M4 and shared
main free. Exclude #227 and the withheld core. Keep all earlier failures.

Hypothesis for a diagnostic only. Redundant lowering and repeated pure
layout validation of identical protected inputs, if also responsible for
disjoint construction costs, might save at least 10% of the complete
1,785-byte checked schema call. Contrast default-node-value with an
existing reuse path. Preserve effects, live syntax checks, captures,
context, edits and fallback. Only count genuine repeats when the
required inputs match. Retain first preparations and necessary checks.
Use fresh Studio standard builds, five clean samples, five A/A pairs,
five alternating observer pairs and ten swapped pairs. Keep schema,
plain, one-field and notification outputs checked. One non-overlapping
cost partition per estimate. Charge lookup, invalidation and exit
costs. Stop when a conservative ceiling suffices. No implementation or
acceptance. Evidence in `tmp/preparation-229/`.
