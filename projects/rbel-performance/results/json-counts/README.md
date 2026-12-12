# Validate unary counts during JSON decoding

The JSON reader calls `first` to prepare 32 control rows for each
string. Each recursive call checks that the remaining count is a
whole number. The [merged baseline](main/string-costs.txt) spent
5.49 ms on this prefix. In [separate checks](main/counters.txt)
the counter's type check took 28.99 µs at 32.

## Change

The private [whole-number check](../../../../areas/rbel/bootstrap-numeric.bel)
already rules out a cyclic numerator. It then checks for a nil-terminated
list and calls a predicate on every cell. Reuse the existing Bel
[unary count check](../../../../areas/rbel/bootstrap-arithmetic.bel)
to check both properties in one pass. It accepts nil immediately.
Each subsequent step requires a pair headed by `t` and advances by
one cell. Once the list is known to be finite it can supply its own
fuel without introducing a length limit. Keep the original list and
the live denominator and imaginary checks.

The [source digest](../../../../coworkers/rbel-bootstrap/compile_bel.py)
covers this private file as part of the printer image. Review the helper
and check printer behavior alongside the numeric tests. No new compiler
rule or public Bel definition is needed.

## Measurements

Use a0d10cf84b9fb5b2f31f3b0648e443bac03f9478, Apple arm64 and Rust
1.100.0. Both builds use the default native profile-guided toolchain.
Run the entire original [micro document](../../../../areas/rbel/benchmark-json-decode-micro.rbel.md)
in each fresh process. Alternate process order continuously. Use
the median within-pair gain in each group of three, then the median
across groups. The [five A/A groups](unary/grouped-noise.jsonl)
varied by 0.78% in absolute median. Require 2% improvement.

All five [screen groups](unary/screen.jsonl) improved with a 4.09%
median gain. Eight of ten [fresh groups](unary/confirm.jsonl) improved
with a median gain of 4.02%, saving about 0.36 ms on the one-character
decode. The individual results were 24 of 30 pairs faster with 4.02%
median gain. The table uses independent medians in milliseconds and
grouped gains.

| Input | Main ms | Trial ms | Gain | Groups faster |
| --- | ---: | ---: | ---: | ---: |
| Empty object | 0.511 | 0.508 | 0.51% | 5/10 |
| Empty object with schema | 1.423 | 1.401 | 0.48% | 6/10 |
| True | 2.043 | 2.000 | 2.58% | 7/10 |
| True with schema | 2.404 | 2.366 | 2.74% | 9/10 |
| One-character string | 8.713 | 8.349 | 4.02% | 8/10 |
| Eight-character string | 15.635 | 15.090 | 2.73% | 8/10 |
| One Boolean field | 13.493 | 13.037 | 3.29% | 8/10 |
| One field with object schema | 14.000 | 13.779 | −0.61% | 5/10 |
| One field with property schema | 14.946 | 14.395 | 3.99% | 8/10 |

The [counter check](unary/counter.jsonl) at 32 fell from 28.4 to
14.2 µs. Taking the prefix on the full table fell from 5.496 to
5.080 ms. Each improved in all five pairs. The prefix and type check
overlap with the decode timings.

## Reproduction

Build main and trial separately with the repository build script.
Set `base` and `trial` to the native binary paths, then use a fresh
output file for each stage. For A/A use main twice. Use 15 pairs for
A/A and screening and 30 for confirmation. Both binaries read the
same documents. The private Bel implementation is embedded at build
time.

```sh
r=projects/rbel-performance/results
python3 "$r/json-regions/pairs.py" "$base" "$trial" 30 \
    areas/rbel/benchmark-json-decode-micro.rbel.md json-decode-string-1 confirm.jsonl
python3 "$r/json-callbacks/group.py" confirm.jsonl json-decode-string-1 3
```

## Larger workloads

Use five alternating pairs with the same binaries and original
checked inputs. Gains are medians of paired percentages. None
of these larger workloads independently cleared the 2% threshold.

| Input | Main ms | Trial ms | Gain | Pairs faster |
| --- | ---: | ---: | ---: | ---: |
| [Notification](unary/notification.jsonl) | 91.814 | 91.528 | 0.33% | 3/5 |
| [1,785-byte response with schema](unary/response.jsonl) | 2,700.171 | 2,678.435 | 0.65% | 5/5 |
| [Response without schema](unary/plain.jsonl) | 2,697.928 | 2,685.703 | 0.45% | 4/5 |

In the [44 scaling probes](unary/scaling.jsonl), one, two, four and
eight Boolean fields took 12.53, 23.96, 45.08 and 89.34 ms. The
increment was about 11 ms per field. The largest slowdowns were
5.28% for an empty object with schema, 4.32% for two property checks
and 3.47% for a list of objects. The latter was slower in all five
pairs. In a [separate prefix comparison](unary/prefix.jsonl), the
prefix gained 3.54% and the control check slowed 0.11%.

## Behavior

The numeric and library filter passed 55 tests. The printer filter
passed 14 tests. The new test for malformed counts, mutable digits,
cycles and identity also passed with compilation disabled. The six
compiler and ten source comparison tests, published source, public
bindings, library, streams, 16 decoder examples and two reader
rebinding cases all passed.

The [JSON checks](unary/json-parity.jsonl), [arithmetic and mutation
checks](unary/behavior.jsonl) and [count and printing checks](unary/counts.jsonl)
matched on native main, native trial and Wasm trial. Run
[JSON](../json-regions/parity.py), [arithmetic](../json-unary/parity.py)
and [counts](unary/parity.py) with those three binary paths in order.
The ten count cases also returned identical transcripts on the two
native builds through a PTY. The [known delay](../json-unary/README.md)
printing a bare symbol after editing addition remains a separate issue.

| Build | SHA-256 |
| --- | --- |
| Main native | `2dae9d33622b8edd55eb067f8299896bef9aec86d637dbe85f2aa0a588343230` |
| Trial native | `7b8253974d6ed69818b42682afbca58829acf49aab9382cd10139235622a4f55` |
| Trial Wasm | `f599dac755213789bf4742e13faee1e68e849c8ac4e2b330fa0b7d4d4f00d855` |

## Full suite and regression checks

The [trial](unary/suite.txt) and [main](main/suite.txt) have the
same classifications on all 130 workloads. 107 met target, three
used buffers and 20 exceeded their limits including buffers. All
five correctness runs passed. The full suite's one-character decode
fell from 8.618 to 8.270 ms.

| Guardrail | Main | Trial |
| --- | ---: | ---: |
| Correctness median | 85.93 s | 85.38 s |
| Reader paste | 0.420 ms | 0.419 ms |
| Bootstrap closure | 148 ns | 148 ns |
| Checked submission | 8.236 ms | 8.309 ms |
| Dungeon examine | 45 ms | 45 ms |
| Dungeon leave | 51 ms | 51 ms |

Three cases rose by more than 10% in the separate suite runs.
In [ten fresh pairs](unary/micro-repeat.jsonl) decimal reading also
slowed by 10.24%. Deduplication and reading had median absolute
changes above 10%. Repeat the original document with groups of ten
fresh alternating pairs. Use five [A/A groups](unary/micro-grouped-noise.jsonl)
and ten [A/B groups](unary/micro-grouped-repeat.jsonl). Positive
values in the change columns indicate a slowdown.

| Workload | Suite | Ten pairs | Grouped A/A variation | Grouped change |
| --- | ---: | ---: | ---: | ---: |
| Integer comparison | +13.56% | −2.88% | 2.85% | −0.67% |
| Character deduplication | +18.57% | +18.24% | 1.70% | −0.60% |
| Word tokenization | +23.95% | +8.35% | 1.85% | −0.12% |
| Decimal reading | +2.54% | +10.24% | 0.49% | +1.88% |

The largest grouped slowdown was 4.36% for eight-item append.
Destructuring slowed 3.89%. Dynamic increments at 31 and 7 slowed
2.80% and 2.56%. The dynamic `withs` case slowed 2.08%. Decimal
reading was slower in nine groups. Integer formatting slowed 8.49%
in separate suites and improved 2.61% in the initial ten pairs.
Other separate-suite increases included dynamic record lookup
(6.88%), stdin character reads (6.14%) and integer printing from a
fresh CLI (5.67%). The list of objects from the scaling document
improved 1.88% in [ten fresh pairs](unary/scaling-repeat.jsonl).
No slowdown above 10% repeated in the grouped comparisons.
