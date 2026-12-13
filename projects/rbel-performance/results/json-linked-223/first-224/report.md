# RBel experiment

Compile across Bel calls using actual argument futures and live local writes. Lower unary and case operands, transfer between guarded evaluator entries, and fold only warm interior recursion. Expect over 25 percent on the full response and 10 percent on one field. Check reentry, caller scopes and interactive changes.

Baseline `fe5ba05dced1c7e3d9faa74497c41e31658a145a`, candidate `2814b0b6877f5a4995de2d704e1863df230b3c80`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 2.86% | 45.70% (5/5) | 47.21% (10/10) | 41.9534 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 98.1 |
| Parallel preparation | 95.5 |
| Parallel native and Wasm checks | 51.3 |
| Primary measurements | 58.5 |
| Secondary measurements | 23.6 |
| Correctness and five benchmark samples | 213.7 |
| Comparison and rechecks | 22.1 |
| **Total elapsed** | **562.9** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 95.5 |
| Native checks | 24.1 |
| Rust preparation | 87.4 |
| Wasm build | 12.3 |
| Wasm verification | 51.3 |

One full correctness run took 91.68 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Current main · `bel-append-eight` · 11.72% slower · 167.500 ns/op added · review caller impact
- Current main · `dungeon-format-multiline-narration` · 15.60% slower · 4375.000 ns/op added · block
- Current main · `runtime-append-eight` · 22.76% slower · 145.500 ns/op added · review caller impact
- Frozen #213 · `runtime-append-eight` · 14.38% slower · 98.500 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 46.33% paired gain
- `codex-thread-start-decode` · 47.21% paired gain
- `codex-thread-start-decode-plain` · 47.24% paired gain

Do not merge. areas/rbel/benchmark-0-micro.rbel.md / dungeon-format-multiline-narration
