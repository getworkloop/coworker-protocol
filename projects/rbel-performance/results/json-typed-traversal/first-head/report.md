# RBel experiment

Compile checked list traversals and bind second operands to reduce one-character decode by 30% and the complete schema response by 15%.

Baseline `371ce04599e2d7a8662f4a07510f904280469096`, candidate `24816827fd7979c9f7739792f16bc4cbffbdf8cf`.

| Primary | Floor | Screen | Confirmation | Median saving |
| --- | ---: | ---: | ---: | ---: |
| `json-decode-string-1` | 5.23% | 34.29% (5/5) | 33.19% (10/10) | 2.1418 ms |

## Local verification time

| Stage | Seconds |
| --- | ---: |
| Test build and focused Rust checks | 166.1 |
| Native build | 143.4 |
| Native checks | 32.8 |
| Primary measurements | 33.9 |
| Secondary measurements | 137.2 |
| Wasm build and checks | 143.3 |
| Correctness and five benchmark samples | 234.3 |
| Comparison and rechecks | 25.5 |

One full correctness run took 91.71 s.

## Full suite

See `suite.txt` for all medians and ranges.
See `local.json` for slower workloads and paired rechecks.

Do not merge. areas/rbel/benchmark-0-micro.rbel.md / public-get-last-id, areas/rbel/benchmark-0-nano.rbel.md / bel-catch-throw
