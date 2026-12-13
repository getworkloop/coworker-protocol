# RBel experiment

Guard all exposed assignment and traversal routes against shared private expansions. Bind atom results without a new evaluator and preserve live nested branch operands. Aim for at least 10 percent lower latency on the full public schema decode, prechecking all prior signals.

Baseline `305a843f2a2f0576801d1a3e961a62547f79231e`, candidate `5657b32c01c1669556a02bf6c5803b08c9cee656`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 2.76% | 13.03% (5/5) | 11.61% (10/10) | 11.5054 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 95.6 |
| Parallel preparation | 89.8 |
| Prior regression precheck | 3.0 |
| Parallel native and Wasm checks | 65.0 |
| Primary measurements | 59.8 |
| Secondary measurements | 24.6 |
| Correctness and five benchmark samples | 215.1 |
| Comparison and rechecks | 12.5 |
| **Total elapsed** | **565.3** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 89.8 |
| Native checks | 25.7 |
| Rust preparation | 82.3 |
| Wasm verification | 65.0 |

One full correctness run took 89.01 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Frozen precheck · `public-get-first-id` · 26.31% slower · 187.000 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 23.83% slower · 188.500 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 3.83% paired gain
- `codex-thread-start-decode` · 11.61% paired gain
- `codex-thread-start-decode-plain` · 12.18% paired gain

Local checks passed. CI verification is separate.
