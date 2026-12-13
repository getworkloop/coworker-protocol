# RBel experiment

Target 25% on one-field decode and 25% on the checked response by fusing lexical scope handoffs, reusing read-only loop answers and reducing guard scans. Keep lexical scopes compact, read nullary atomic bodies in their captured scope and recover at least 20% on the prepared global read. Share operator lookups within a prepared public call with immediate operands to target 15% on first association lookup.

Baseline `31fdaf4391196f55c854ac314e8bf0b8275a8462`, candidate `6680cb8d0ee749ee70375bf990d802b4606b4b51`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `json-decode-one-field` | 5.08% | 33.67% (5/5) | 34.42% (10/10) | 1.8777 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and focused Rust checks | 166.6 |
| Native build | 152.2 |
| Native checks | 28.1 |
| Primary measurements | 19.1 |
| Secondary measurements | 60.2 |
| Wasm build and checks | 143.6 |
| Correctness and five benchmark samples | 228.3 |
| Comparison and rechecks | 13.0 |

One full correctness run took 91.02 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Do not merge. areas/rbel/benchmark-0-nano.rbel.md / public-get-first-id
