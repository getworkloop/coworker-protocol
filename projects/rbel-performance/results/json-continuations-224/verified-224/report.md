# RBel experiment

Check live dispatch through a second evaluator. Preserve actual backquote and helper publications, changes by a second evaluator, observation and rollback. Check the earlier micro and nano documents including narration, push and prefix append first. Compile across Bel calls using actual argument futures and live local writes. Lower unary and case operands, transfer between guarded evaluator entries, and fold only warm interior recursion. Expect over 25 percent on the full response and 10 percent on one field. Check reentry, caller scopes and interactive changes.

Baseline `fe5ba05dced1c7e3d9faa74497c41e31658a145a`, candidate `7a44ef06b981e4282a37eed86e53b6c3ad7980e9`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 3.16% | 46.24% (5/5) | 44.85% (10/10) | 40.2334 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 100.7 |
| Parallel preparation | 94.9 |
| Prior regression precheck | 13.5 |
| Parallel native and Wasm checks | 62.6 |
| Primary measurements | 58.9 |
| Secondary measurements | 23.6 |
| Correctness and five benchmark samples | 218.2 |
| Comparison and rechecks | 19.7 |
| **Total elapsed** | **592.2** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 94.9 |
| Native checks | 24.4 |
| Rust preparation | 85.9 |
| Wasm verification | 62.6 |

One full correctness run took 95.55 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Precheck · `bel-catch-throw` · 14.41% slower · 42.000 ns/op added · review caller impact
- Precheck · `public-get-first-id` · 20.60% slower · 187.500 ns/op added · review caller impact
- Frozen precheck · `public-get-first-id` · 33.33% slower · 250.000 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 25.62% slower · 208.000 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 47.18% paired gain
- `codex-thread-start-decode` · 44.85% paired gain
- `codex-thread-start-decode-plain` · 45.13% paired gain

Local checks passed. CI verification is separate.
