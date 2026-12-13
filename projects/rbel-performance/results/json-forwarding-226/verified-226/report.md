# RBel experiment

Restore the actual protected conditional future on every compiler attachment. Keep real frames through initializers and assignments while sharing checked stack suffixes. Decline closed predicate callbacks before the capture-dependent scan. Expect 15 to 25 percent faster full decode and 0 to 8 percent faster one field. Require at least 2 percent and twice noise, seven pairs per group, four of five screening and eight of ten swapped confirmation wins. Recheck all costs on both references and locations.

Baseline `5a6a409d6f8260f34880e630ec2b98c9e29b64db`, candidate `96415523b46a5fbcf2953cbdf698386d8c7a5f5d`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 2.00% | 24.59% (5/5) | 24.07% (10/10) | 9.2151 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 39.9 |
| Parallel preparation | 101.8 |
| Prior regression precheck | 2.8 |
| Parallel native and Wasm checks | 60.5 |
| Primary measurements | 362.2 |
| Secondary measurements | 20.1 |
| Correctness and five benchmark samples | 203.1 |
| Comparison and rechecks | 10.1 |
| **Total elapsed** | **800.5** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 101.8 |
| Native checks | 23.0 |
| Rust preparation | 85.5 |
| Wasm verification | 60.5 |

One full correctness run took 86.52 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Frozen precheck · `bel-continuation-dynamic-abort` · 11.74% slower · 41.500 ns/op added · review caller impact
- Frozen precheck · `bootstrap-closure-calls` · 11.31% slower · 15.500 ns/op added · review caller impact
- Frozen precheck · `public-get-first-id` · 41.54% slower · 312.500 ns/op added · review caller impact
- Current main · `bel-append-eight` · 10.55% slower · 145.500 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 49.97% slower · 375.500 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 3.52% paired gain
- `codex-thread-start-decode` · 24.07% paired gain
- `codex-thread-start-decode-plain` · 22.77% paired gain

Local checks passed. CI verification is separate.
