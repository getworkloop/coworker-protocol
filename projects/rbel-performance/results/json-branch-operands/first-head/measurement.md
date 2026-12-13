# RBel experiment

Target 30% on true, 20% on one field and 20% on the original checked response by compiling bounded conditions and nested pure primitive arguments.

Baseline `07ff48465ba41c16d76a93c12b19eb176e47c2af`, candidate `83bc3b64508dc8386f20b0de2a826e897af61ae9`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `json-decode-true` | 9.89% | 36.18% (5/5) | 39.62% (10/10) | 0.3095 ms |
| `json-decode-one-field` | 4.05% | 32.98% (5/5) | 35.31% (10/10) | 1.2442 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and focused Rust checks | 164.6 |
| Native build | 153.4 |
| Native checks | 23.7 |
| Primary measurements | 15.3 |
| Secondary measurements | 48.9 |
| Wasm build and checks | 136.1 |
| Correctness and five benchmark samples | 217.7 |
| Comparison and rechecks | 26.0 |

One full correctness run took 90.86 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Current main · `launch-apply-or` · 13.11% slower · 25.000 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 28.92% slower · 229.000 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 29.47% paired gain
- `codex-thread-start-decode` · 19.11% paired gain
- `codex-thread-start-decode-plain` · 20.08% paired gain

Local checks passed. CI verification is separate.
