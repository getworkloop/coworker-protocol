# RBel experiment

Target 30% on true, 20% on one field and 20% on the original checked response by compiling bounded conditions and nested pure primitive arguments. Keep cold dispatch and cache behavior across shared edits.

Baseline `07ff48465ba41c16d76a93c12b19eb176e47c2af`, candidate `37ae742aab50ee920b417e21325559bb873d3a63`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `json-decode-true` | 8.85% | 38.19% (5/5) | 38.79% (10/10) | 0.3006 ms |
| `json-decode-one-field` | 5.06% | 36.55% (5/5) | 31.42% (10/10) | 1.0684 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and focused Rust checks | 163.6 |
| Native build | 151.7 |
| Prior regression precheck | 6.8 |
| Native checks | 24.0 |
| Primary measurements | 15.4 |
| Secondary measurements | 49.2 |
| Wasm build and checks | 135.5 |
| Correctness and five benchmark samples | 215.9 |
| Comparison and rechecks | 25.1 |

One full correctness run took 88.69 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Regression policy `material-v1`. Frozen reference `31fdaf4391196f55c854ac314e8bf0b8275a8462`.
- Precheck · `public-get-first-id` · 13.10% slower · 124.500 ns/op added · review caller impact
- Frozen #213 · `dungeon-prs-roller-request-id` · 10.68% slower · 7875.000 ns/op added · block

Check affected callers before certification. Measured JSON callers
- `json-decode-notification` · 24.74% paired gain
- `codex-thread-start-decode` · 18.15% paired gain
- `codex-thread-start-decode-plain` · 18.15% paired gain

Do not merge. Frozen #213: areas/rbel/benchmark-0-micro.rbel.md / dungeon-prs-roller-request-id
