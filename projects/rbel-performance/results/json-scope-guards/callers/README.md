# Repeated call evidence

[Checked examples and counts](repeated-calls.rbel.md)

[original](original.md) · [reassessment](reassessment.md) · [base213 control](base213/control.jsonl) · [base213 repeat](base213/repeat.jsonl) · [base213 screen](base213/screen.jsonl)

## Material regression review

The percentage-only runner blocked this exact commit on public-get-first-id. Its ten fresh pairs added 103.5 ns per operation (+13.36%). The separate material-v1 assessment checked the original files against their hashes and reviewed every sibling. The slowdown meets the investigation threshold and falls below the 500 ns threshold. The fixed and moving references both point to 31fdaf43. The original decision stands in its own report.

Sixteen additional scope, lookup and continuation tests passed. With grouped samples, lookup slowed 18.04% at the original paths and 7.13% after swapping. Control variation was 31.13%. The longer 8,000-call replay and the loaded caller below check the cost of repeated use.

Against 31fdaf43, five control pairs and five screening pairs preceded ten fresh pairs with swapped paths. Each workload times the full loop. The table shows paired changes for the last ten pairs. Positive values mean slower.

| Caller | Calls | Time change | ns per call | ms per loop | Slower pairs |
| --- | ---: | ---: | ---: | ---: | ---: |
| bel-append-eight | 8,000 | -8.73% | -74.5 | -0.5960 | 0/10 |
| bel-list-traversal-16 | 1,000 | +5.53% | +339.5 | +0.3395 | 8/10 |
| bootstrap-reduce-join-two | 8,000 | +0.71% | +1.5 | +0.0120 | 5/10 |
| loaded-sequential-writes | 128 | -14.21% | -27,896.0 | -3.5707 | 0/10 |
| public-get-first-id | 8,000 | -19.79% | -67.0 | -0.5360 | 0/10 |
| runtime-append-eight | 8,000 | +0.88% | +6.0 | +0.0480 | 6/10 |
| scope-overflow-miss-prepared | 8,000 | -83.32% | -35.0 | -0.2800 | 0/10 |

The 128 two-write calls include 256 lookups with reads and mutation. They improved in all ten pairs, as did the repeated first-row lookup. Traversal added 0.34 ms for 1,000 calls. The 5.53% change agrees with the separate grouped check. No measured caller lost a target or met both blocking thresholds. The stress counts cover repeated use. Actual production frequencies are unknown. Retain the traversal signal for cumulative review.
