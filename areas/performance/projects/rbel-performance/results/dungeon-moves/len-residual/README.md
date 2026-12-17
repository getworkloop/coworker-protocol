# Len residual arithmetic probes: measured baseline

Runtime: /tmp/rbel-len-source-replay/rbel, equivalent to merged main 2b1c4f6. All runs used the trusted checkout's `direnv exec .` environment. No production code, build, optimization, global binding, or mutable workload state was introduced. The CPU slot was released at 04:43:18 UTC after all requested measurements.

## Fixtures, corrections and timing boundary

original/ preserves both supplied fixtures, generator and README before normalization. Each original fixture's first-case preflight failed before timing with `unbound symbol: 0`; private-preflight.txt and public-preflight.txt retain the complete errors. The existing benchmark's Rust reader does not parse numeric shorthand. The corrected generator therefore emits full canonical public number forms for both inputs and expected results. This is syntax normalization, not an equality wrapper or a runtime change. The public handler was also aligned, with parent authorization, to the exact returning-caught descriptor used by the official Dungeon-style lock/error wrapper.

The ordinary timing=closure harness evaluates the callable and every argument before timing, checks the complete expected value once outside timing, then invokes the prepared callable 100 times. All fixtures use that unmodified path. Numeric operands, quoted unary lists/ratios, composed closures, captured public descriptors, argument spines, dynamic frames and machines are prepared outside the timer unless the probe explicitly measures construction.

The prepared public probes reuse the original applyf/applylit path with err bound to `(lit clo nil (message) (quote caught))`, lock bound to t, no queued process, and the original globe. This excludes constructing dynamic frames or evaluating public source on each operation. The identity control retains all ordinary dispatch/guard and possible region-admission behavior; it does not force interpreter-only parameter binding. It returns the complete numeric argument. It is consequently a prepared public-call control, not a measurement solely of parameter binding.

## First screen: increment versus composition

private-inc-compose.rbel.md has 16 cases; public-inc-locked.rbel.md has six. All 22 complete expected results passed in each of three serial samples. Raw outputs are private-N.stdout/stderr.txt and public-N.stdout/stderr.txt. summary.tsv provides all medians and ranges; samples.json preserves every observation. metadata.json records executable digest, fixture digests, invocation and environment.

Median milliseconds per call:

| Probe | Input 0 | Input 7 | Input 31 |
|---|---:|---:|---:|
| Private inc | 0.966667 | 0.947581 | 1.038742 |
| Prepared scalar composition | 0.969953 | 0.951378 | 1.043726 |
| Construct and invoke scalar composition | 0.974835 | 0.967663 | 1.048909 |
| Prepared public inc under lock/err | 0.995987 | 0.975436 | 1.058488 |
| Prepared public identity control | 0.028929 | 0.027993 | 0.028211 |

Constructing `(compose inc len cdr)` and testing its truth value costs 0.006366 ms, including the wrapper call and two no calls. The prepared len composition costs 7.692007 ms for eight items and 31.511291 ms for 32. The equivalent direct step `(inc (len (cdr xs)))` costs 7.637425 and 31.430241 ms. Those operations retain recursive PG len at deeper levels.

These results point to increment arithmetic rather than composition construction as the remaining major cost. They are independent inclusive measurements; subtraction is not exact self-time attribution.

## Addition pipeline decomposition

prepare-arithmetic.py generates private-arithmetic.rbel.md: 48 cases, 100 calls each. All 48 complete expectations passed in each of three serial samples. arithmetic-N.stdout/stderr.txt are the raw results. arithmetic-summary.tsv includes every median/range; arithmetic-samples.json retains all samples; arithmetic-metadata.json records provenance. run-arithmetic.py is the exact runner.

Notation: U_n is a prepared unary list of n t values; Q_n is unsigned ratio `(U_n (t))`; R_n is signed ratio `(+ U_n (t))`; C_n is the pair `(R_n R_0)`; L_n is the canonical number `(lit num R_n R_0)`. Every expected value is the complete canonical number/list form, not a boolean summary.

Definitions of measured cases:

- Private `+`: `(+) => L_0`; `(+ L_n) => L_n`; `(+ L_n L_1) => L_(n+1)`.
- Complex addition: `(c+ C_n C_k) => C_(n+k)`, for k=0/1.
- Signed addition: `(sr+ R_n R_k) => R_(n+k)`, for k=0/1.
- Unsigned rational addition: `(r+ Q_n Q_k) => Q_(n+k)`, for k=0/1.
- `(buildnum R_n R_0) => L_n` and `(simplify R_n) => R_n`, with n=0/1/7/31.
- `(i+ U_n U_k) => U_(n+k)`, k=0/1; `(i* U_n U_1)` and `(i* U_1 U_n)` both return U_n.
- Existing `(rbel/unit-quotient U_m) => U_m` for m=1/8/32. Its nonempty-input precondition is respected.

The private group is unchanged. In particular, simplify is the existing bootstrap-numeric.bel unit-denominator wrapper, with rbel/reference-simplify as its fallback; this screen does not pretend that wrapper is the untouched PG simplify implementation.

Selected medians, milliseconds:

| Operation | n=0 | n=7 | n=31 |
|---|---:|---:|---:|
| + with two operands, n and 1 | 0.969593 | 0.948329 | 1.052547 |
| + with one operand | 0.443390 | 0.470939 | 0.563839 |
| c+ with one | 0.370352 | 0.371163 | 0.453097 |
| sr+ with one | 0.182659 | 0.183469 | 0.266765 |
| r+ with one | 0.171964 | 0.175431 | 0.256000 |
| buildnum | 0.039325 | 0.063770 | 0.074281 |
| simplify, unit denominator | 0.014633 | 0.039082 | 0.049585 |
| i+, n plus one | 0.001376 | 0.001945 | 0.083385 |
| i*, n times one | 0.054702 | 0.055486 | 0.055845 |
| i*, one times n | 0.052787 | 0.070766 | 0.296335 |

Zero-operand + costs 0.005934 ms. Unit quotient costs 0.000213, 0.002816 and 0.011387 ms at sizes 1, 8 and 32. Special n=1 normalization controls cost 0.084524 ms for buildnum and 0.058022 ms for simplify. Full ranges remain in the TSV.

PG + uses foldr with a zero base, so its two-operand call performs two full combination steps. Each c+ performs real and imaginary sr+ operations, and r+ performs three i* operations plus i+. The relatively large cost even for zero/unit cases and the multiplication orientation difference support further probes of that generic arithmetic scaffolding. The 31-element i+ result also exposes size-dependent behavior worth separating from the fixed costs. These are component observations, not a selected optimization or an additive cost model.

Useful next measurements, without changing the algorithm:

1. The actual + combination closure, prepared once, versus its enclosing foldr; retain its ordinary buildnum and of/cddr behavior.
2. Existing i* with zero/one/two operands and its fuse/con step, separating prepared con closure from construction. Preserve left/right orientation and argument spines.
3. Prepared i+ versus append around sizes 7, 15, 16, 17, 30, 31 and 32, including append's sharing/freshness semantics in correctness checks.
4. Existing simplify wrapper versus rbel/reference-simplify, with proper unit-denominator inputs and small bounded batches, before attributing its guard overhead or normalization behavior to unit quotient.

No implementation strategy has been chosen.

## Separate official increment baseline

After decomposition finished, run-official-increment-baseline.py measured the CURRENT checkout's full root benchmark document five times with the same main-equivalent binary. official-increment-baseline/ contains the exact workload snapshot, selected environment/invocation metadata, all 54 raw outputs and stderr files, every sample and a complete median/range summary. All 54 expected results passed in all five samples. The previous 52 case headers, bodies and order were independently verified unchanged.

| New official 1 ms case | Median ms | Range ms |
|---|---:|---:|
| increment-seven-dynamic | 1.306057 | 1.300420–1.328925 |
| increment-thirty-one-dynamic | 1.401746 | 1.396945–1.420503 |

These ordinary public expressions rebuild their dynamic wrapper per operation, unlike the earlier prepared-context probes. Both miss 1 ms and remain within the existing extra 1 ms buffer. This is a single-runtime baseline, not a candidate comparison. It is separate from both three-sample decomposition screens.

The cached direnv development shell was used successfully; its denied reload-helper refresh messages are preserved in execution logs. Parent owns tracked artifacts and experiment logs. All measurements are complete; there were no production edits or builds.
