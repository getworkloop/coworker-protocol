# RBel experiment

Target 25% on one-field decode and 25% on the checked response by fusing lexical scope handoffs, reusing read-only loop answers and reducing guard scans. Keep lexical scopes compact, read nullary atomic bodies in their captured scope and recover at least 20% on the prepared global read. Share operator lookups within a prepared public call with immediate operands to target 15% on first association lookup.

Baseline `31fdaf4391196f55c854ac314e8bf0b8275a8462`, candidate `6680cb8d0ee749ee70375bf990d802b4606b4b51`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `json-decode-one-field` | 5.08% | 33.67% (5/5) | 34.42% (10/10) | 1.8777 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Comparison and rechecks | 13.0 |
| Correctness and five benchmark samples | 228.3 |
| Native build | 152.2 |
| Native checks | 28.1 |
| Primary measurements | 19.1 |
| Secondary measurements | 60.2 |
| Test build and focused Rust checks | 166.6 |
| Wasm build and checks | 143.6 |

One full correctness run took 91.02 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Current main · `public-get-first-id` · 13.36% slower · 103.500 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 32.89% paired gain
- `codex-thread-start-decode` · 39.86% paired gain
- `codex-thread-start-decode-plain` · 40.82% paired gain

Local checks passed. CI verification is separate.
