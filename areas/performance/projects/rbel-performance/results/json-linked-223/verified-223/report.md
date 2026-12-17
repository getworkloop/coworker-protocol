# RBel experiment

Preserve the last public call when a live private constructor has changed, and compile captured callback expressions, linear reversal and nested branch operands. Target at least 10 percent on the complete checked response with caller and past signal checks.

Baseline `305a843f2a2f0576801d1a3e961a62547f79231e`, candidate `2b787beb47c74bdf1a4fa7542a66aa239fffadcc`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 3.92% | 13.95% (5/5) | 11.58% (10/10) | 11.7800 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 96.0 |
| Parallel preparation | 89.7 |
| Prior regression precheck | 11.2 |
| Parallel native and Wasm checks | 65.6 |
| Primary measurements | 60.0 |
| Secondary measurements | 24.8 |
| Correctness and five benchmark samples | 214.7 |
| Comparison and rechecks | 29.2 |
| **Total elapsed** | **591.2** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 89.7 |
| Native checks | 25.8 |
| Rust preparation | 82.6 |
| Wasm verification | 65.6 |

One full correctness run took 89.40 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Precheck · `bel-append-eight` · 10.95% slower · 146.000 ns/op added · review caller impact
- Frozen precheck · `bel-continuation-dynamic-abort` · 13.33% slower · 41.500 ns/op added · review caller impact
- Frozen precheck · `public-get-first-id` · 18.89% slower · 145.000 ns/op added · review caller impact
- Current main · `bel-continuation-dynamic-abort` · 12.44% slower · 42.000 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 13.13% slower · 104.000 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · -1.13% paired gain
- `codex-thread-start-decode` · 11.58% paired gain
- `codex-thread-start-decode-plain` · 10.48% paired gain

Local checks passed. CI verification is separate.
