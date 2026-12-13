# RBel experiment

Follow the real callback and tail return, preserve live VM operands and prepare the same constructor dependencies. Expect 8 to 11 percent less time on public full decode, 3 percent on one field, and more than 50 percent on 32-cell traversals. Keep seven pairs per primary group with five A/A, five screening and ten fresh swapped confirmation groups, requiring 4/5 and 8/10 wins above the calibrated floor. Retain all prior cohorts, precheck earlier flags and compare cumulative caller costs against frozen 213.

Baseline `def60fb29ff2bc1619bc176a73989346b754afc2`, candidate `d761cf83c591c106f6b96d1b64c61c148761e92b`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 2.00% | 10.29% (5/5) | 10.60% (10/10) | 4.7694 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 96.7 |
| Parallel preparation | 93.8 |
| Prior regression precheck | 10.5 |
| Parallel native and Wasm checks | 60.0 |
| Primary measurements | 384.6 |
| Secondary measurements | 21.7 |
| Correctness and five benchmark samples | 206.8 |
| Comparison and rechecks | 5.3 |
| **Total elapsed** | **879.4** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 93.8 |
| Native checks | 23.4 |
| Rust preparation | 84.7 |
| Wasm verification | 60.0 |

One full correctness run took 87.98 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Frozen precheck · `bel-catch-throw` · 14.24% slower · 41.500 ns/op added · review caller impact
- Frozen precheck · `bootstrap-some-no-one` · 10.76% slower · 15.000 ns/op added · review caller impact
- Frozen precheck · `public-get-first-id` · 49.89% slower · 353.500 ns/op added · review caller impact
- Current main · `bel-catch-throw` · 14.04% slower · 41.000 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 34.32% slower · 250.000 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 6.10% paired gain
- `codex-thread-start-decode` · 10.60% paired gain
- `codex-thread-start-decode-plain` · 12.15% paired gain

Local checks passed. CI verification is separate.
