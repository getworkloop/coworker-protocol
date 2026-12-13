# RBel experiment

Preserve real public callback and primitive history with a guarded binding plan and exclusive private wrappers. Expect 8 to 12 percent faster full decode, 3 to 5 percent on one field and over 50 percent on 32-cell walks versus 224. Seven pairs per group at the larger of 2 percent and twice calibrated noise, with 4/5 screening and 8/10 fresh swapped confirmation wins. Check both location lengths and caller impact against current and frozen references.

Baseline `def60fb29ff2bc1619bc176a73989346b754afc2`, candidate `8bee610e79f798b0088f5f4a26186e555b3c0ec0`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 2.20% | 11.51% (5/5) | 10.88% (10/10) | 4.9372 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 37.0 |
| Parallel preparation | 94.7 |
| Prior regression precheck | 5.3 |
| Parallel native and Wasm checks | 59.7 |
| Primary measurements | 396.6 |
| Secondary measurements | 22.3 |
| Correctness and five benchmark samples | 208.6 |
| Comparison and rechecks | 6.7 |
| **Total elapsed** | **831.1** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 94.7 |
| Native checks | 23.3 |
| Rust preparation | 85.0 |
| Wasm verification | 59.7 |

One full correctness run took 87.88 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Frozen precheck · `public-get-first-id` · 23.60% slower · 187.500 ns/op added · review caller impact
- Current main · `read-text-single-byte` · 31.87% slower · 543875.000 ns/op added · block
- Frozen #213 · `public-get-first-id` · 36.63% slower · 291.500 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 3.99% paired gain
- `codex-thread-start-decode` · 10.88% paired gain
- `codex-thread-start-decode-plain` · 11.34% paired gain

Do not merge. areas/rbel/benchmark-read-text-one.rbel.md / read-text-single-byte
