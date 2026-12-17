# RBel experiment

Compile closed RBel helpers and indexed cursor operands through a terminal writing call to save at least 10 percent on the complete checked response while preserving live source and ordered expansion history.

Baseline `9dbe072e09d4d820859f6b215cf9cac0b2d6fa32`, candidate `5f2e7d1b81bb0fbb6a996cd1c3f7107114f5ff10`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 5.31% | 15.02% (5/5) | 15.57% (10/10) | 18.1250 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 94.1 |
| Parallel preparation | 88.4 |
| Parallel native and Wasm checks | 54.1 |
| Primary measurements | 61.0 |
| Secondary measurements | 25.1 |
| Correctness and five benchmark samples | 211.6 |
| Comparison and rechecks | 14.8 |
| **Total elapsed** | **549.2** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 88.4 |
| Native checks | 25.4 |
| Rust preparation | 82.8 |
| Wasm build | 11.7 |
| Wasm verification | 54.1 |

One full correctness run took 87.20 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Current main · `decode-string-0` · 13.51% slower · 90354.000 ns/op added · block
- Current main · `decode-string-0-schema` · 10.37% slower · 105228.500 ns/op added · block
- Current main · `read-empty` · 32.64% slower · 77108.500 ns/op added · block
- Frozen #213 · `public-get-first-id` · 11.13% slower · 83.500 ns/op added · review caller impact
- Frozen #213 · `vm-captured-fixed-one` · 12.06% slower · 8.500 ns/op added · review caller impact
- Frozen #213 · `vm-uncaptured-fixed-two` · 11.07% slower · 9.000 ns/op added · review caller impact
- Frozen #213 · `vm-uncaptured-rest-two` · 12.92% slower · 11.500 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 15.16% paired gain
- `codex-thread-start-decode` · 15.57% paired gain
- `codex-thread-start-decode-plain` · 17.16% paired gain

Do not merge. projects/rbel-performance/benchmarks/decode-scaling.rbel.md / decode-string-0, projects/rbel-performance/benchmarks/decode-scaling.rbel.md / decode-string-0-schema, projects/rbel-performance/benchmarks/string-costs.rbel.md / read-empty
