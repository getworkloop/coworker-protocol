# RBel experiment

Keep closed row callbacks in compiled slots and build recursive reverse-by-insertion with one fresh spine. Expect at least 10 percent less total time on the full response under the existing timing and semantics checks.

Baseline `305a843f2a2f0576801d1a3e961a62547f79231e`, candidate `1dc812a062716e34ebbe6a754fd0d1d89509ee89`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 2.00% | 13.06% (5/5) | 11.26% (10/10) | 11.3071 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 94.5 |
| Parallel preparation | 90.1 |
| Parallel native and Wasm checks | 54.1 |
| Primary measurements | 59.4 |
| Secondary measurements | 24.6 |
| Correctness and five benchmark samples | 214.5 |
| Comparison and rechecks | 20.4 |
| **Total elapsed** | **557.5** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 90.1 |
| Native checks | 25.4 |
| Rust preparation | 81.9 |
| Wasm build | 11.9 |
| Wasm verification | 54.1 |

One full correctness run took 88.91 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Current main · `bel-sort-integers` · 10.26% slower · 229.000 ns/op added · review caller impact
- Frozen #213 · `private-branch-operands-true` · 10.13% slower · 15.500 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 27.15% slower · 208.000 ns/op added · review caller impact
- Frozen #213 · `vm-captured-fixed-one` · 11.11% slower · 8.000 ns/op added · review caller impact
- Frozen #213 · `vm-captured-rest-three` · 14.16% slower · 20.500 ns/op added · review caller impact
- Frozen #213 · `vm-captured-rest-two` · 10.77% slower · 12.000 ns/op added · review caller impact
- Frozen #213 · `vm-uncaptured-rest-two` · 10.44% slower · 9.500 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 5.92% paired gain
- `codex-thread-start-decode` · 11.26% paired gain
- `codex-thread-start-decode-plain` · 11.08% paired gain

Local checks passed. CI verification is separate.
