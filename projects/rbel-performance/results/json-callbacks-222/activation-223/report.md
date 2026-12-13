# RBel experiment

Guard shared macro expansions, defer the private source index, compile callback and reversal work and return bound atoms without a machine. Expect at least 10 percent lower latency on full schema decode. Precheck the deduplication and closure signals.

Baseline `305a843f2a2f0576801d1a3e961a62547f79231e`, candidate `9e791c8a3e26845b8bb113ec46b4e46ec4d33be9`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 3.13% | 11.73% (5/5) | 11.92% (10/10) | 11.7697 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 96.0 |
| Parallel preparation | 89.4 |
| Prior regression precheck | 14.3 |
| Parallel native and Wasm checks | 65.3 |
| Primary measurements | 60.5 |
| Secondary measurements | 24.7 |
| Correctness and five benchmark samples | 217.7 |
| Comparison and rechecks | 30.2 |
| **Total elapsed** | **598.2** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 89.4 |
| Native checks | 25.8 |
| Rust preparation | 84.9 |
| Wasm verification | 65.3 |

One full correctness run took 92.43 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Precheck · `bel-continuation-dynamic-abort` · 11.74% slower · 42.000 ns/op added · review caller impact
- Frozen precheck · `private-branch-operands-true` · 12.92% slower · 19.500 ns/op added · review caller impact
- Frozen precheck · `public-get-first-id` · 13.13% slower · 103.500 ns/op added · review caller impact
- Frozen #213 · `private-branch-operands-true` · 13.07% slower · 20.000 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 14.36% slower · 104.000 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 1.72% paired gain
- `codex-thread-start-decode` · 11.92% paired gain
- `codex-thread-start-decode-plain` · 9.99% paired gain

Local checks passed. CI verification is separate.
