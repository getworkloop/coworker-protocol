# RBel experiment

Guard ordered updates and follow checked predicate and loop prefixes in live Bel to save 10 percent on the complete schema-checked response.

Baseline `88ef48746a49c5f5963466d7daa7fadf50b230a0`, candidate `f8ff8378a92baf92cbace5a7b2ae5b24d9f14bde`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 10.87% | 13.19% (5/5) | 14.10% (10/10) | 19.5182 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 33.1 |
| Parallel preparation | 86.5 |
| Parallel native and Wasm checks | 54.0 |
| Primary measurements | 62.6 |
| Secondary measurements | 25.7 |
| Correctness and five benchmark samples | 212.5 |
| Comparison and rechecks | 48.1 |
| **Total elapsed** | **522.4** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 86.5 |
| Native checks | 25.2 |
| Rust preparation | 83.5 |
| Wasm build | 11.5 |
| Wasm verification | 54.0 |

One full correctness run took 86.32 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Current main · `public-get-last-id` · 12.86% slower · 83.000 ns/op added · review caller impact
- Current main · `scope-overflow-miss-prepared` · 28.57% slower · 2.000 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 20.13% slower · 146.000 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · -2.64% paired gain
- `codex-thread-start-decode` · 14.10% paired gain
- `codex-thread-start-decode-plain` · 15.55% paired gain

Local checks passed. CI verification is separate.
