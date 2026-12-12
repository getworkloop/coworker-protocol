# RBel experiment

Compile checked traversals and pure local loops with shared predicate invalidation, targeting 40% on one character, 75% on 113 characters and 40% on the complete checked response.

Baseline `371ce04599e2d7a8662f4a07510f904280469096`, candidate `ab53d8b35ffb6d808e712d7f60313c6cb53366dc`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `ordinary-string-1` | 4.40% | 52.11% (5/5) | 51.57% (10/10) | 3.3029 ms |
| `ordinary-string-113` | 3.47% | 91.16% (5/5) | 91.08% (10/10) | 91.1825 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and focused Rust checks | 164.8 |
| Native build | 148.1 |
| Native checks | 32.3 |
| Primary measurements | 34.0 |
| Secondary measurements | 121.8 |
| Wasm build and checks | 144.8 |
| Correctness and five benchmark samples | 231.0 |
| Comparison and rechecks | 13.8 |

One full correctness run took 90.42 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Do not merge. areas/rbel/benchmark-0-micro.rbel.md / public-get-last-id
