# Echo baseline · December 15, 2026

Native PGO on Apple M4 Max, Rust 1.100.0, evaluator at `f61c2c61` with
local benchmark additions. The [runner](../benchmarks/echo-probe/README.md)
checked 60 workloads over five passes. [Raw milliseconds, medians and
ranges](echo-f61c2c61.csv) exclude builds and fixture setup.

## Standard searches and packing

| Workload | Median ms | Range ms |
| --- | ---: | ---: |
| echo-rev-5500 | 0.140 | 0.133–0.156 |
| echo-pack-ref | 0.855 | 0.840–1.017 |
| echo-find-last-256 | 273.065 | 270.121–284.133 |
| echo-find-missing-256 | 267.849 | 266.067–283.807 |
| echo-pack-turn-1 | 124.944 | 119.952–126.247 |
| echo-pack-turn-20 | 191.642 | 185.551–197.072 |
| echo-find-first-256 | 1.161 | 1.120–1.274 |
| echo-find-last-32 | 1.602 | 1.590–1.719 |

A separate run of the standard 1 ms bucket measured 270.70 ms for the
last row and 269.79 ms for a miss. Both exceed budget. Packing measures
three captured writes per turn without JSON or SQLite. All six records
also passed a separate unpack-after-pack equality check.

## Scaling within one document

Use only the scale and fixed-miss cases below for length comparisons.
All times are median milliseconds except the per-row column.

| Rows | First | Last | Miss | Fixed miss | Miss µs/row | Miss vs half |
| ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 8 | 0.052 | 0.202 | 0.181 | 0.173 | 22.57 | — |
| 16 | 0.047 | 0.388 | 0.369 | 0.330 | 23.05 | 2.04× |
| 32 | 0.060 | 0.864 | 0.859 | 0.626 | 26.83 | 2.33× |
| 64 | 0.073 | 2.059 | 2.002 | 1.316 | 31.27 | 2.33× |
| 128 | 0.104 | 5.733 | 5.524 | 2.599 | 43.16 | 2.76× |
| 256 | 0.116 | 13.731 | 12.243 | 5.300 | 47.83 | 2.22× |
| 512 | 0.057 | 29.489 | 22.964 | 11.373 | 44.85 | 1.88× |

## Next experiment

The original last-row search took 273.07 ms versus 13.73 ms in the
scaling document, a 20× difference on the same build. The two documents
differ in row construction, live bindings, call counts and earlier
operations. Keep both baselines separate. No evaluator change occurred.

Within the sweep, holding the key at 1 reduced the 256-row miss from
12.24 to 5.30 ms. Reusing 256 took 6.21 ms. Comparing isolated integers
against zero took 3.1–3.2 µs across the tested sizes. A trivial false
predicate scanned 256 rows in 0.118 ms. Captured and global keys took
11.85 and 11.38 ms. Integer magnitude alone looks unlikely to explain
the gap between documents.

Start from the standard search and vary one setup detail at a time.
First match the iteration counts, then substitute the row builder, add
the other prepared lists and replay the preceding calls separately.
Profile the first pair that diverges. Keep the application unchanged.
