# RBel experiment

Keep caller-visible frames on the original machine, preserve shared private list and control reads, and compile captured callback projections, linear reversal and nested branch operands. Target a 10 percent reduction in complete schema decode with prior signal prechecks.

Baseline `305a843f2a2f0576801d1a3e961a62547f79231e`, candidate `6f8373a0320679727417ea73f9e350acf91d356f`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 8.67% | 11.23% (5/5) | 9.76% (10/10) | 10.2878 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 95.9 |
| Parallel preparation | 89.9 |
| Prior regression precheck | 2.9 |
| Parallel native and Wasm checks | 65.7 |
| Primary measurements | 59.8 |
| Secondary measurements | 24.6 |
| Correctness and five benchmark samples | 214.7 |
| Comparison and rechecks | 13.9 |
| **Total elapsed** | **567.5** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 89.9 |
| Native checks | 25.7 |
| Rust preparation | 81.5 |
| Wasm verification | 65.7 |

One full correctness run took 89.54 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Frozen precheck · `public-get-first-id` · 22.20% slower · 166.500 ns/op added · review caller impact
- Current main · `public-get-last-id` · 11.86% slower · 83.500 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 19.03% slower · 146.000 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · -0.26% paired gain
- `codex-thread-start-decode` · 9.76% paired gain
- `codex-thread-start-decode-plain` · 10.30% paired gain

Local checks passed. CI verification is separate.
