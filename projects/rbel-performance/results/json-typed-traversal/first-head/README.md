# Earlier revision held for two repeated regressions

The [report](report.md) for 24816827 records the verification failure.
No new target miss appeared in the [suite](suite.txt). The runner
flagged five comparisons. Two still showed more than 10% slowdown
on their original documents in ten fresh pairs.

| Workload | Initial slowdown | Repeat slowdown | Slower pairs | Additional grouped change in time |
| --- | ---: | ---: | ---: | ---: |
| public-get-last-id | 10.08% | [21.62%](micro-repeat.jsonl) | 8/10 | [+2.34%](micro-diagnostic-ab.jsonl) |
| bel-catch-throw | 14.43% | [14.21%](nano-repeat.jsonl) | 8/10 | [0%](nano-diagnostic-ab.jsonl) |

For diagnosis on the original equal-length paths use the same two
executables on the reference M4 Max. Alternate fresh processes and
take the median within every group of three pairs. Five baseline-only
groups gave 8.95% [micro](micro-diagnostic-aa.jsonl) and 0.30%
[nano](nano-diagnostic-aa.jsonl) median absolute variation. Compare
the two builds in ten groups of three. The short calls are sensitive
to timer granularity, including tied observations. This diagnosis
left the first failure in place. The next revision changed dispatch
for guarded static expansions and started verification from scratch.
