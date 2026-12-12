# Public predicates and nested arguments

The M2 Max ran serial comparisons of pinned standard builds. Each
primary used five A/A control pairs, then five A/B pairs, with at
least four wins required at 10% or twice the observed A/A variation,
whichever was greater. Gains are medians of paired changes. Follow
the links for all times in seconds. The complete response includes
the original schema and uses three additional pairs. Both combined
primaries refer to the same micro document.

| Change | Primary | Threshold | Gain and wins | Complete response |
| --- | --- | ---: | ---: | ---: |
| Branch without arithmetic or scopes | json-decode-true | [10.00%](first-control.jsonl) | [21.77% in 5/5](first-trial.jsonl) | [7.49% in 3/3](first-response.jsonl) |
| Branch after scopes | json-decode-true | [10.00%](predicate-control.jsonl) | [39.64% in 5/5](predicate-trial.jsonl) | [16.91% in 3/3](predicate-response.jsonl) |
| Nested operands after scopes | json-decode-one-field | [10.00%](operand-control.jsonl) | [11.85% in 5/5](operand-trial.jsonl) | [9.81% in 3/3](operand-response.jsonl) |
| Combined | json-decode-true | [10.00%](both-control.jsonl) | [40.38% in 5/5](both-trial.jsonl) | [20.48% in 3/3](both-response.jsonl) |
| Combined | json-decode-one-field | [10.00%](both-control.jsonl) | [35.56% in 5/5](both-trial.jsonl) | Same three pairs |

A preliminary branch trial failed an assertion on a symbol in
a pending expression. After the fix, 49 focused tests passed on
the compiler with the lookup repair and no subsequent arithmetic
changes. On a common base with arithmetic, scope and guard work,
the predicate and nested operand tests each passed 55 checks.
The combined trial passed 58. The compiler fingerprint and both
decoder regression documents passed before timing.

The combined code cut the full response from 603.019 to 479.622 ms.
Against branch evaluation alone, nested operands still helped
in [three of three pairs](increment.jsonl) with a median paired
gain of 3.63%. The one-field gain of 11.85% for operands alone was
below the 15% prediction but above the calibrated floor. The two
separate gains overlap. Keep both improvements and use both micro
primaries for fresh verification on the reference M4 Max.
