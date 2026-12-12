# Reference after the runner changed

The new full [suite](suite.txt) and [305 focused samples](baseline.json)
were taken after rebuilding 07ff4846. The previous clean build
a3f7b9a9 has identical runtime code. Both builds are profile-guided.
No project target was lost. The checked response had a median of
366.950 ms over [five complete calls](thread-start.txt). Assign no
performance gain to the tooling change.

## Initial investigation

Ten fresh pairs per affected document included every sibling.
Show every initial flag and every repeat above 10%. Positive time
changes mean slower. Three siblings exceeded both thresholds in
this reading, including decode-false between the two builds with
identical runtime sources.

| Reference | Case | Time change | Added ns/op | Slower |
| --- | --- | ---: | ---: | ---: |
| base214 | bel-two-parameter-call | -0.79% | -4.5 | 5/10 |
| base214 | decode-false | +16.05% | +110,980.0 | 7/10 |
| base214 | decode-string-1 | -3.58% | -35,062.0 | 3/10 |
| base213 | bel-list-traversal-8 | +15.27% | +521.5 | 9/10 |
| base213 | bel-nof-rand-ten | +11.26% | +7,583.0 | 7/10 |
| base213 | len-eight-symbols-dynamic | +1.66% | +1,116.5 | 6/10 |
| base213 | bel-two-parameter-call | +2.57% | +16.5 | 6/10 |
| base213 | public-get-first-id | +4.54% | +42.0 | 7/10 |

## Separate diagnosis

The [design](plan.json) retained those signals, repeated control
and measured the same documents in both executable locations.
Take five A/A groups, then ten groups per path assignment,
three process pairs per group. Include every measured group.
The 20-group median was within 10% for every case in both
documents. The eight-item traversal slowed in all twenty groups.
Retain it in subsequent caller and frozen comparisons. These
are baseline diagnostics. Each candidate requires a fresh
verification against both 07ff4846 and 31fdaf43.

| Reference | Case | Time change | Added ns/op | Slower |
| --- | --- | ---: | ---: | ---: |
| base214 | decode-false | -2.61% | -18,583.0 | 6/20 |
| base214 | decode-string-1 | +2.87% | +27,000.0 | 11/20 |
| base213 | bel-list-traversal-8 | +6.48% | +222.0 | 20/20 |
| base213 | bel-list-traversal-16 | +3.77% | +222.5 | 17/20 |
| base213 | bel-nof-rand-ten | +4.72% | +3,416.0 | 15/20 |

[base214 benchmark-0-nano.rbel](base214-benchmark-0-nano.jsonl) · [base214 decode-scaling.rbel](base214-decode-scaling.jsonl) · [scaling control](scaling-control.jsonl) · [scaling direct](scaling-direct.jsonl) · [scaling swapped](scaling-swapped.jsonl) · [base213 benchmark-0-micro.rbel](base213-benchmark-0-micro.jsonl) · [base213 benchmark-0-nano.rbel](base213-benchmark-0-nano.jsonl) · [micro control](micro-control.jsonl) · [micro direct](micro-direct.jsonl) · [micro swapped](micro-swapped.jsonl)
