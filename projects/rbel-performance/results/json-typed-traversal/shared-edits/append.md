# Check the disagreement on eight-item append

The five-sample suite improved 5.38%. A separate comparison of
ten pairs for earlier signals found an unconfirmed 12.64% slowdown
on the same workload. Keep both. The verification runner passed.
Use the same document, same warmup and timed call and verified
binaries. Run five groups of three A/A pairs. Use ten groups of
three in each equal-length path assignment and keep both results.
Use the median paired time change per group. Investigate a path
dependence or repeated slowdown over 10% before merging. Report
any smaller cost. Do not revise the runner outcome or rerun any
failed gate. Keep this separate from the two string primaries.

| Groups | Pairs | Time change | Slower groups |
| --- | ---: | ---: | ---: |
| [aa](append-aa.jsonl) | 15 | -0.00% | 2/5 |
| [original](append-original.jsonl) | 30 | +9.58% | 7/10 |
| [reversed](append-reversed.jsonl) | 30 | +4.63% | 6/10 |
| Both locations | 60 | +6.43% | 13/20 |
