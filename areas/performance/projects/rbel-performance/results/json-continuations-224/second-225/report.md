# RBel experiment

Check the smaller live traversal batch after separating the call and constructor changes. Use three fresh pairs per group to account for observed identical-binary variation. Keep the real terminal pair, callback future, observers and error paths. Expect 8 to 10 percent on the full response, 3 percent on one field and over 50 percent on the 32-item traversal. Check prior integer and list flags, random calls, multi-list map, peer edits and all existing cases.

Baseline `def60fb29ff2bc1619bc176a73989346b754afc2`, candidate `1095e6782c450dd55cb5287415e561094acd8d40`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 3.01% | 9.79% (5/5) | 10.11% (10/10) | 4.5930 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 37.1 |
| Parallel preparation | 93.8 |
| Parallel native and Wasm checks | 48.5 |
| Primary measurements | 164.1 |
| Secondary measurements | 21.6 |
| Correctness and five benchmark samples | 208.9 |
| Comparison and rechecks | 5.3 |
| **Total elapsed** | **579.2** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 93.8 |
| Native checks | 23.0 |
| Rust preparation | 86.0 |
| Wasm build | 12.3 |
| Wasm verification | 48.5 |

One full correctness run took 89.18 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Frozen #213 · `public-get-first-id` · 21.69% slower · 167.000 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 4.06% paired gain
- `codex-thread-start-decode` · 10.11% paired gain
- `codex-thread-start-decode-plain` · 4.93% paired gain

Do not merge. startup, Frozen #213: startup
