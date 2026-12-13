# RBel experiment

Expect 10 to 22 percent on full schema decode and 8 to 20 percent on one-field by keeping fresh rest and expansion operands through calls, linking live predicates and eliminating repeated source walks. Use seven pairs per group, five A/A groups and a floor of at least 2 percent and twice measured noise. Require at least four of five and eight of ten groups, native and Wasm parity, both references, target retention, caller review and CI.

Baseline `0894e64784a8951dc9c5096879be98a4f31fe994`, candidate `6916a219160eec2412504462a5e911dad016d35b`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `codex-thread-start-decode` | 4.36% | 17.67% (5/5) | 16.29% (10/10) | 5.3882 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and targeted Rust checks | 45.7 |
| Parallel preparation | 117.0 |
| Parallel native and Wasm checks | 48.4 |
| Primary measurements | 380.0 |
| Secondary measurements | 20.9 |
| Correctness and five benchmark samples | 225.7 |
| Comparison and rechecks | 32.3 |
| **Total elapsed** | **869.9** |

Up to 3 jobs ran before timing. Individual task durations overlap.

| Parallel task | Seconds |
| --- | ---: |
| Native build | 117.0 |
| Native checks | 24.4 |
| Rust preparation | 88.5 |
| Wasm build | 13.7 |
| Wasm verification | 48.4 |

One full correctness run took 105.93 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Current main · `bel-string-concatenation-25` · 11.35% slower · 3854.500 ns/op added · block
- Current main · `launch-destructure` · 10.13% slower · 196.000 ns/op added · review caller impact
- Current main · `public-get-last-id` · 12.06% slower · 104.000 ns/op added · review caller impact
- Current main · `bootstrap-reduce-join-two` · 10.80% slower · 23.000 ns/op added · review caller impact
- Current main · `scope-overflow-miss-prepared` · 16.67% slower · 1.000 ns/op added · review caller impact
- Frozen #213 · `bel-append-eight` · 11.18% slower · 166.000 ns/op added · review caller impact
- Frozen #213 · `bel-string-concatenation-25` · 13.54% slower · 4416.500 ns/op added · block
- Frozen #213 · `bel-string-concatenation-5` · 11.33% slower · 1041.500 ns/op added · block
- Frozen #213 · `private-and-transformer-two` · 10.71% slower · 20.000 ns/op added · review caller impact
- Frozen #213 · `public-get-last-id` · 11.49% slower · 104.000 ns/op added · review caller impact
- Frozen #213 · `bel-continuation-dynamic-abort` · 11.07% slower · 41.500 ns/op added · review caller impact
- Frozen #213 · `bel-list-allocation` · 16.88% slower · 179.000 ns/op added · review caller impact
- Frozen #213 · `bootstrap-closure-calls` · 12.06% slower · 17.000 ns/op added · review caller impact
- Frozen #213 · `bootstrap-some-no-one` · 12.93% slower · 18.500 ns/op added · review caller impact
- Frozen #213 · `public-get-first-id` · 48.77% slower · 395.500 ns/op added · review caller impact

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 24.31% paired gain
- `codex-thread-start-decode` · 16.29% paired gain
- `codex-thread-start-decode-plain` · 11.18% paired gain

Do not merge. examine_bell, leave_crypt, correctness, examine_bell, leave_crypt, areas/rbel/benchmark-0-micro.rbel.md / bel-string-concatenation-25, Frozen #213: areas/rbel/benchmark-0-micro.rbel.md / bel-string-concatenation-25, Frozen #213: areas/rbel/benchmark-0-micro.rbel.md / bel-string-concatenation-5
