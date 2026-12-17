# RBel experiment

Preserve private cache changes across evaluators and compile row callbacks plus one-pass reverse insertion. Expect at least 10 percent lower latency for full public decode.

Baseline `305a843f2a2f0576801d1a3e961a62547f79231e`, candidate `5135e1a31176680e36dbeeaf9013969560fe9cbd`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 4.70% | 9.58% (5/5) | 12.68% (10/10) | 12.5978 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 95.7 |
| Parallel preparation | 89.5 |
| Prior regression precheck | 0.0 |
| Parallel native and Wasm checks | 65.4 |
| Primary measurements | 60.1 |
| Secondary measurements | 24.7 |
| Correctness and five benchmark samples | 214.4 |
| Comparison and rechecks | 22.0 |
| **Total elapsed** | **571.9** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 89.5 |
| Native checks | 25.8 |
| Rust preparation | 81.6 |
| Wasm verification | 65.4 |

One full correctness run took 88.67 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Current main · `bel-append-eight` · 12.15% slower · 167.000 ns/op added · review caller impact
- Current main · `bel-compare-integers` · 11.68% slower · 146.000 ns/op added · review caller impact
- Current main · `bel-dedup-characters` · 11.28% slower · 583.000 ns/op added · block
- Current main · `public-get-last-default` · 10.48% slower · 83.000 ns/op added · review caller impact
- Current main · `bel-continuation-dynamic-abort` · 12.28% slower · 41.000 ns/op added · review caller impact
- Current main · `public-get-first-id` · 10.22% slower · 83.000 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 13.13% slower · 104.000 ns/op added · review caller impact
- Frozen #213 · `vm-uncaptured-rest-two` · 11.11% slower · 10.000 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 10.22% paired gain
- `codex-thread-start-decode` · 12.68% paired gain
- `codex-thread-start-decode-plain` · 12.54% paired gain

Do not merge. areas/rbel/benchmark-0-micro.rbel.md / bel-dedup-characters
