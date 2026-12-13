# RBel experiment

Verify live private expansion contents while compiling closed row callbacks and one-pass reverse insertion. Expect at least 10 percent lower latency for the complete checked response.

Baseline `305a843f2a2f0576801d1a3e961a62547f79231e`, candidate `37ab7d13bd5d9f602a241c719b514016a843b32e`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 4.92% | 12.95% (5/5) | 13.65% (10/10) | 13.7621 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 95.2 |
| Parallel preparation | 89.1 |
| Prior regression precheck | 11.7 |
| Parallel native and Wasm checks | 65.1 |
| Primary measurements | 60.2 |
| Secondary measurements | 24.7 |
| Correctness and five benchmark samples | 214.8 |
| Comparison and rechecks | 23.6 |
| **Total elapsed** | **584.6** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 89.1 |
| Native checks | 25.6 |
| Rust preparation | 81.5 |
| Wasm verification | 65.1 |

One full correctness run took 89.38 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Frozen precheck · `public-get-first-id` · 23.59% slower · 188.000 ns/op added · review caller impact

Local checks passed. CI verification is separate.
