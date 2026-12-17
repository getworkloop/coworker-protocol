# RBel experiment

Check shared macro template edits and recheck narration at the first opportunity. Compile across Bel calls using actual argument futures and live local writes. Lower unary and case operands, transfer between guarded evaluator entries, and fold only warm interior recursion. Expect over 25 percent on the full response and 10 percent on one field. Check reentry, caller scopes and interactive changes.

Baseline `fe5ba05dced1c7e3d9faa74497c41e31658a145a`, candidate `be468d713265a58d595956fd6a03a32e829fa236`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 5.77% | 46.88% (5/5) | 47.24% (10/10) | 42.2911 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 97.8 |
| Parallel preparation | 94.7 |
| Prior regression precheck | 13.6 |
| Parallel native and Wasm checks | 63.5 |
| Primary measurements | 58.8 |
| Secondary measurements | 23.3 |
| Correctness and five benchmark samples | 212.1 |
| Comparison and rechecks | 13.4 |
| **Total elapsed** | **577.3** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 94.7 |
| Native checks | 24.5 |
| Rust preparation | 85.1 |
| Wasm verification | 63.5 |

One full correctness run took 89.93 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Frozen precheck · `public-get-first-id` · 24.34% slower · 188.000 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 26.55% slower · 188.000 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 47.87% paired gain
- `codex-thread-start-decode` · 47.24% paired gain
- `codex-thread-start-decode-plain` · 46.72% paired gain

Local checks passed. CI verification is separate.
