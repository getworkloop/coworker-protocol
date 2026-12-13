# RBel experiment

Compile closed helpers through indexed cursor calls and terminal assignments when preparation is current. Decline short text early. Target 10 percent lower full response time with exact cold and warm primitive resolutions.

Baseline `9dbe072e09d4d820859f6b215cf9cac0b2d6fa32`, candidate `a20927c7282972bcd9839751567fef0c668b8c89`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 5.30% | 16.70% (5/5) | 16.16% (10/10) | 18.8501 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 94.9 |
| Parallel preparation | 87.4 |
| Prior regression precheck | 11.7 |
| Parallel native and Wasm checks | 64.6 |
| Primary measurements | 60.8 |
| Secondary measurements | 25.1 |
| Correctness and five benchmark samples | 213.9 |
| Comparison and rechecks | 21.5 |
| **Total elapsed** | **580.0** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 87.4 |
| Native checks | 25.5 |
| Rust preparation | 82.3 |
| Wasm verification | 64.6 |

One full correctness run took 88.52 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Frozen precheck · `bel-continuation-dynamic-abort` · 12.61% slower · 42.000 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 14.27% slower · 104.500 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 12.87% paired gain
- `codex-thread-start-decode` · 16.16% paired gain
- `codex-thread-start-decode-plain` · 13.67% paired gain

Local checks passed. CI verification is separate.
