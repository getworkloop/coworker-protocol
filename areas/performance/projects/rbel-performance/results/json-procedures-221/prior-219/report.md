# RBel experiment

Preparing a whole traversal with ordered private writes avoids repeated evaluator entry and speeds full checked response decoding.

Baseline `ca404a115e25f514a502b73cf5f392ef013c8d5b`, candidate `cd03200726b390ef9a19c57475c8b7d7956d59d1`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 2.00% | 15.90% (5/5) | 15.96% (10/10) | 26.7188 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and focused Rust checks | 162.4 |
| Native build | 148.5 |
| Native checks | 28.2 |
| Primary measurements | 65.7 |
| Secondary measurements | 27.2 |
| Wasm build and checks | 126.5 |
| Correctness and five benchmark samples | 215.4 |
| Comparison and rechecks | 7.5 |

One full correctness run took 87.46 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Current main · `public-get-first-id` · 17.45% slower · 146.000 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 10.03% slower · 83.000 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 12.49% paired gain
- `codex-thread-start-decode` · 15.96% paired gain
- `codex-thread-start-decode-plain` · 15.56% paired gain

Local checks passed. CI verification is separate.
