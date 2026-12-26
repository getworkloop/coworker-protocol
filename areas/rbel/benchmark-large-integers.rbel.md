# Large integer interchange benchmarks

These cases measure signed decimal interchange at the compact representation
boundary, for values beyond 64 bits and for list lengths. Each case checks
the exact output before timing. Run this document with an optimized RBel
binary using `rbel --benchmark areas/rbel/benchmark-large-integers.rbel.md`.

## Boundary values

The constructor uses the ordinary representation for 999 and the compact
representation for 1,000. These cases include construction and extraction.

```rbel id=integer-roundtrip-999 example
(rbel/integer/to-text (rbel/integer/from-text "999"))
=> "999"
```

```rbel id=integer-roundtrip-1000 example
(rbel/integer/to-text (rbel/integer/from-text "1000"))
=> "1000"
```

## Large signed values

These values exercise exact positive and negative conversion beyond the range
of a 64-bit integer.

```rbel id=integer-roundtrip-positive example
(rbel/integer/to-text (rbel/integer/from-text "18446744073709551616000000000000000000"))
=> "18446744073709551616000000000000000000"
```

```rbel id=integer-roundtrip-negative example
(rbel/integer/to-text (rbel/integer/from-text "-18446744073709551616000000000000000000"))
=> "-18446744073709551616000000000000000000"
```

## Print a count

A length can have the same value as a compact integer but store one list
cell per unit. Use the numerator of 65,536 as a list of that many items.
Prepare it before timing. The first case counts the items and converts the
result to text. The second converts a count prepared in advance.

```rbel code
(set bench/count-input (second (bel/numr (rbel/integer/from-text "65536"))))
(set bench/count-value (length bench/count-input))
```

```rbel id=integer-count-and-print example
(rbel/integer/to-text (length bench/count-input))
=> "65536"
```

```rbel id=integer-print-count example
(rbel/integer/to-text bench/count-value)
=> "65536"
```

## Use a count

Compare the first case with `integer-count-and-print` to see how adding one
affects the cost of reporting a count. The second checks the length against
a limit prepared before timing and returns a boolean, so it skips decimal
output.

```rbel code
(set bench/count-step (rbel/integer/from-text "1"))
(set bench/count-limit (rbel/integer/from-text "65537"))
```

```rbel id=integer-count-next example
(rbel/integer/to-text (+ bench/count-step (length bench/count-input)))
=> "65537"
```

```rbel id=integer-count-limit example
(<= (length bench/count-input) bench/count-limit)
=> t
```

## Sample results

On macOS 27.2.1 arm64, five samples of the optimized build at `42c2c58`
gave these per-operation times. Each sample runs the benchmark document
independently; ranges show the smallest and largest sample.

| Case | Median | Range |
| --- | ---: | ---: |
| Round trip 999 | 153 ms | 144–211 ms |
| Round trip 1000 | 0.66 ms | 0.60–0.74 ms |
| Positive 38-digit round trip | 2.69 ms | 2.46–4.01 ms |
| Negative 38-digit round trip | 2.65 ms | 2.53–3.49 ms |

The boundary difference reflects the cost of the ordinary unary representation.
These are measurements on one machine, not latency guarantees.

For ordinary workloads, five fresh CLI invocations per build gave the following
medians, including process startup. The baseline binary is the pre-change
optimized build used in review; the candidate is `42c2c58`. Both returned the
same results for every case. These samples were taken sequentially, not in
alternating order, so normal machine load can affect the comparison.

| Workload | Baseline median (range) | Candidate median (range) |
| --- | ---: | ---: |
| Map 1,000 JSON array elements | 49.8 ms (45.9–59.7) | 41.1 ms (38.9–53.9) |
| Membership over shared list data | 43.9 ms (42.1–68.3) | 68.5 ms (62.8–71.2) |
| `(+ 40 2)` | 15.7 ms (15.2–16.3) | 15.3 ms (14.8–15.3) |

The membership case maps `(in x 'foo)` over 1,024 references to the same
500-element JSON array. The map case maps an identity function over 1,000
JSON zeroes. Both include JSON parsing and setup in their elapsed time.
