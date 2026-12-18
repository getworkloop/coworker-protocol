# RBel experiment

Compile through pending initializers and assignments while retaining real continuation state. Share checked stack suffixes and join guarded returns across calls. Expect 15 to 25 percent faster full decode and 0 to 8 percent faster one field. Seven pairs per group, 4/5 screen and 8/10 fresh swapped confirmation at the larger of 2 percent and twice calibrated noise. Recheck cumulative and current costs plus both executable locations and full caller impact.

Baseline `5a6a409d6f8260f34880e630ec2b98c9e29b64db`, candidate `f8f9b1422be045205a8d857e35ada3c82f507310`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 2.68% | 24.75% (5/5) | 24.19% (10/10) | 9.3101 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 38.9 |
| Parallel preparation | 102.2 |
| Parallel native and Wasm checks | 48.6 |
| Primary measurements | 361.9 |
| Secondary measurements | 20.3 |
| Correctness and five benchmark samples | 203.3 |
| Comparison and rechecks | 2.9 |
| **Total elapsed** | **778.1** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 102.2 |
| Native checks | 22.6 |
| Rust preparation | 84.8 |
| Wasm build | 12.5 |
| Wasm verification | 48.6 |

One full correctness run took 86.13 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Frozen #213 · `bootstrap-some-no-one` · 11.43% slower · 16.000 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 26.46% slower · 187.500 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 4.57% paired gain
- `codex-thread-start-decode` · 24.19% paired gain
- `codex-thread-start-decode-plain` · 24.31% paired gain

Local checks passed. CI verification is separate.
