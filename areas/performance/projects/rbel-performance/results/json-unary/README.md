# Whole-number addition during JSON decoding

The [Bel definition of subtraction](../../../../../rbel/bel.rbel.md)
adds the remaining operands, negates the sum and adds it to the first
operand. In `(- n 1)` the inner addition is `(+ 1)`. Since the addition
fold ends in zero, that step constructs a fresh number. Extend the
[existing compiled addition](../../../../../../coworkers/rbel-bootstrap/aot.rs)
to accept a single nonnegative whole number using the same representation
check, 4,096-cell limit, dependency checks and result constructor.
Noncanonical inputs still take the reference path.

The JSON reader continues to call the original `first`. It decrements the
count once for each of the 32 control rows, and also runs for literals.
The earlier [reader rewrite](../json-regions/README.md) failed on
mutation. A [VM scan experiment](../json-scans/screen.jsonl) gained
1.63% against a 4% threshold. Both were discarded.

## Paired results

Baseline 9e40623fa64a72d990ce1eb71cbbf8c885b9bd88, Apple arm64,
Rust 1.100.0, default native profile-guided builds. Five [A/A pairs](noise.jsonl)
showed 1.37% median absolute variation on the one-character decode.
The 6% threshold held. All five [screening pairs](screen.jsonl) improved
with 42.97% median gain. All ten [fresh pairs](confirm.jsonl) improved
with 43.08% median gain, saving about 6.94 ms per call.

The table reports independently calculated medians in milliseconds.
Percentages are medians of within-pair changes. Positive percentages
mean less time. All cases check the full expected result before timing.
The [counter comparison](../json-scans/counter.rbel.md) includes the
equality test, so its cost overlaps with the prefix and decode cases.

| Case | Pairs | Main ms | Trial ms | Gain |
| --- | ---: | ---: | ---: | ---: |
| [Checked subtraction](counter.jsonl) | 5 | 0.2502 | 0.0455 | 81.69% |
| [32 rows from the full table](counter.jsonl) | 5 | 12.406 | 5.906 | 52.77% |
| Empty object | 10 | 0.593 | 0.582 | 1.69% |
| Empty object with schema | 10 | 1.540 | 1.520 | 2.00% |
| True | 10 | 2.987 | 2.102 | 30.39% |
| True with schema | 10 | 3.322 | 2.437 | 26.40% |
| One-character string | 10 | 16.194 | 9.252 | 43.08% |
| Eight-character string | 10 | 24.272 | 17.195 | 30.03% |
| One Boolean field | 10 | 22.573 | 14.220 | 35.79% |
| One field with object schema | 10 | 22.366 | 14.942 | 33.90% |
| One field with property schema | 10 | 23.418 | 15.494 | 33.77% |
| [Notification](notification.jsonl) | 5 | 136.832 | 100.899 | 26.15% |
| [Response with schema](response.jsonl) | 5 | 3,602.648 | 2,933.760 | 18.41% |
| [Response without schema](plain.jsonl) | 5 | 3,597.034 | 2,947.524 | 18.36% |

In the [44 additional probes](scaling.jsonl), one, two, four and eight
Boolean fields took 13.88, 25.88, 50.87 and 98.48 ms. Each additional
field still costs about 12 ms. The scale probes measure their own
prepared inputs. The empty object with schema slowed by 6.38% there,
while the original suite's ten pairs showed a 2.00% improvement.
The full response remains above the 100 ms intermediate milestone.

## Reproduction

Use the [paired runner](../json-regions/pairs.py) from the trial checkout
with the baseline and trial built separately. Make the new project
fixtures available at the same relative paths in the baseline tree.
Use a fresh output path for each run. For the original screen use five
pairs. For A/A supply the baseline binary and tree for both arms.

```sh
r=projects/rbel-performance/results
python3 "$r/json-regions/pairs.py" "$BASE" "$TRIAL" 10 \
  areas/rbel/benchmark-json-decode-micro.rbel.md json-decode-string-1 \
  "$OUT/confirm.jsonl" --baseline-root "$BASE_ROOT"
python3 "$r/json-regions/pairs.py" "$BASE" "$TRIAL" 5 \
  projects/rbel-performance/benchmarks/thread-start.rbel.md codex-thread-start-decode \
  "$OUT/response.jsonl" --baseline-root "$BASE_ROOT"
python3 "$r/json-unary/parity.py" "$BASE" "$TRIAL" "$WASM"
python3 "$r/json-regions/parity.py" "$BASE" "$TRIAL" "$WASM"
```

## Validation

The native plan test compares syntax and sharing with the reference fold
and checks fallback on negative, oversized, malformed and unsupported
calls. Six compiler checks, ten source comparison tests, 353 published
forms, 295 public names, library and stream checks passed locally.
The 16 JSON correctness and two reader rebinding probes also passed.

The [12 JSON checks](json-parity.jsonl) and [18 additional checks](behavior.jsonl)
matched byte for byte on the original native binary, revised native
binary and Wasm. These include updating the body of `first`, replacing
numeric helpers, shared cells, negative values, fractions, complex numbers,
errors and saved aliases.

**Separate CLI observation.** The [in-place addition edit](mutation.py)
timed out under `--eval` on [all three binaries](mutation.jsonl) within
a 60 s window. A separate attempt on the baseline also exceeded 420 s.
Those observations do not establish the eventual CLI result. Even writing
the unchanged body back exceeded 20 s on the baseline. To check evaluation
without relying on CLI rendering, the [benchmark document](mutate.rbel.md)
prepares the same value of one and checks for the symbol `replaced`. This
passed on all three builds. [One diagnostic run](mutation-check.txt) records
the native baseline, native trial and Wasm trial in order. These single runs
during compilation are correctness evidence only.

A 12 s diagnostic replay called `std/trace/start` before the exact
expression in `mutation.py`. The outer `let` returned successfully after
474 ms on [main](main-eval.tsv) and 477 ms on the [trial](trial-eval.tsv).
Only the trace-start command printed a result. The [CLI](../../../../../../coworkers/rbel-bootstrap/bootstrap.rs)
calls `print_result` after evaluation. Editing compiled syntax invalidates
the [fast spelling check](../../../../../../coworkers/rbel-bootstrap/eval.rs)
used by the [symbol printer](../../../../../rbel/bootstrap-assignment.bel).
Wrapping that expression with `nom` returned the expected text
`"replaced"` on all three builds. Keep the bare symbol printing delay
open. The trace durations are diagnostic and excluded from the paired
timings.

| Build | SHA-256 |
| --- | --- |
| Main native | `f84df9106b2a64a8db88c7148608f6747d90b26943392722a441b549ba149325` |
| Trial native | `5910201d2834fb883de6650ea09dc66b55deffdfc808964c5a6931f6cd1166ab` |
| Trial Wasm | `d5f1d2a60ab889e2d405a97db627f4ea2334243d28eecb77105406dde58c1cf3` |

## Full suite

All five optimized native correctness runs passed. The [trial](suite.txt)
and [main](../9e40623-suite.txt) report the same 130 IDs and identical
target classifications. 107 met their targets, three were inside the
buffer and 20 exceeded their limit including any buffer. No workload
slowed by more than 10%.

| Guardrail | Main | Trial |
| --- | ---: | ---: |
| Correctness median | 86.99 s | 86.57 s |
| Reader paste | 0.436 ms | 0.426 ms |
| Bootstrap closure | 150 ns | 151 ns |
| Dungeon examine | 47 ms | 47 ms |
| Dungeon leave | 52 ms | 52 ms |

The largest separate-run slowdowns were 9.59% on the compact decimal
predicate and 6.64% on the integer predicate. In [ten fresh alternating
pairs](nano-repeat.jsonl) the decimal predicate was 0.26% slower with
five wins. The integer predicate was 1.40% faster. Other observed
slowdowns included ratio comparison (6.38%), printing a 64-character
string (4.17%) and checked REPL submission (2.51%). These comparisons
come from separate suite runs.
