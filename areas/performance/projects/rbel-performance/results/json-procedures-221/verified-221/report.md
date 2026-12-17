# RBel experiment

Keep ordered cursor writes, live form lookup and private source edits while reducing predicate and loop dispatch by at least 10 percent of the complete checked response.

Baseline `88ef48746a49c5f5963466d7daa7fadf50b230a0`, candidate `fd6f7c5ea2d32861cec70b3ba0a0b4617aa74832`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 6.93% | 15.95% (5/5) | 14.04% (10/10) | 19.5944 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 94.2 |
| Parallel preparation | 86.2 |
| Prior regression precheck | 14.8 |
| Parallel native and Wasm checks | 65.0 |
| Primary measurements | 62.8 |
| Secondary measurements | 25.8 |
| Correctness and five benchmark samples | 210.2 |
| Comparison and rechecks | 14.2 |
| **Total elapsed** | **573.4** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 86.2 |
| Native checks | 25.7 |
| Rust preparation | 83.0 |
| Wasm verification | 65.0 |

One full correctness run took 85.65 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Precheck · `scope-overflow-miss-prepared` · 21.43% slower · 1.500 ns/op added · review caller impact
- Current main · `scope-overflow-miss-prepared` · 50.00% slower · 3.000 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 27.08% slower · 208.500 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · -1.55% paired gain
- `codex-thread-start-decode` · 14.04% paired gain
- `codex-thread-start-decode-plain` · 12.58% paired gain

Local checks passed. CI verification is separate.
