# RBel experiment

Keep the complete 7fc9e3b4 trial unchanged. The three-pair control showed 9.14 percent apparent gain between identical programs during background indexing and a threshold of 18.29 percent. Preserve that failure. Use seven fresh alternating pairs per primary group, five A/A, five screening and ten swapped confirmation groups, threshold at least 2 percent and twice measured variation, require 4 and 8 wins. Expect 8 to 11 percent on full, 3 percent on one field and over 50 percent on list traversal. Repeat flagged workloads and all gates.

Baseline `def60fb29ff2bc1619bc176a73989346b754afc2`, candidate `7fc9e3b4fb3fc90942ece04dc189b33182e0f88b`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 2.00% | 10.28% (5/5) | 10.50% (10/10) | 4.7329 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 35.6 |
| Parallel preparation | 92.2 |
| Prior regression precheck | 2.9 |
| Parallel native and Wasm checks | 59.6 |
| Primary measurements | 381.0 |
| Secondary measurements | 21.3 |
| Correctness and five benchmark samples | 206.0 |
| Comparison and rechecks | 12.9 |
| **Total elapsed** | **811.5** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 92.2 |
| Native checks | 23.3 |
| Rust preparation | 84.9 |
| Wasm verification | 59.6 |

One full correctness run took 86.94 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Frozen precheck · `bootstrap-some-no-one` · 10.16% slower · 14.500 ns/op added · review caller impact
- Frozen precheck · `public-get-first-id` · 42.99% slower · 312.500 ns/op added · review caller impact
- Current main · `bel-sort-by-length` · 10.50% slower · 187.500 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 27.73% slower · 209.000 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 5.56% paired gain
- `codex-thread-start-decode` · 10.50% paired gain
- `codex-thread-start-decode-plain` · 10.12% paired gain

Local checks passed. CI verification is separate.
