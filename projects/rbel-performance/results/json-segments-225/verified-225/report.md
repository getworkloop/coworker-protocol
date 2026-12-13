# RBel experiment

Retain exact optional validation and real primitive order, link checked literal and control transfers, and reduce temporary constructor work. Expect 11 to 17 percent on full decode and 2 to 7 percent on one field. Recheck the failed public one byte read first. Seven pairs per group with 4/5 screening and 8/10 fresh swapped confirmation wins at the larger of 2 percent and twice the measured noise. Check both locations and caller impact on current and frozen references.

Baseline `def60fb29ff2bc1619bc176a73989346b754afc2`, candidate `56ce59ec23308267c8e51d9c62b440ccb628daf1`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 2.00% | 14.55% (5/5) | 14.78% (10/10) | 6.7134 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 39.0 |
| Parallel preparation | 94.2 |
| Prior regression precheck | 3.6 |
| Parallel native and Wasm checks | 60.1 |
| Primary measurements | 377.8 |
| Secondary measurements | 21.1 |
| Correctness and five benchmark samples | 207.3 |
| Comparison and rechecks | 2.9 |
| **Total elapsed** | **805.9** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 94.2 |
| Native checks | 23.2 |
| Rust preparation | 85.6 |
| Wasm verification | 60.1 |

One full correctness run took 89.31 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Frozen precheck · `public-get-first-id` · 52.75% slower · 395.500 ns/op added · review caller impact
- Frozen #213 · `bootstrap-some-no-one` · 12.15% slower · 17.000 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 45.78% slower · 333.500 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 9.77% paired gain
- `codex-thread-start-decode` · 14.78% paired gain
- `codex-thread-start-decode-plain` · 14.20% paired gain

Local checks passed. CI verification is separate.
