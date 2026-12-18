# Early rejection of typed and optional parameters

A warm JSON decode spends time in calls that will always fall back
to the public evaluator. The [character guard](../../../../../../coworkers/rbel-bootstrap/character_guard.rs)
rejects typed and optional bindings during its complete traversal of
a public closure. By then the [library dispatcher](../../../../../../coworkers/rbel-bootstrap/library.rs)
may already have walked hundreds of argument cells, checked dependencies
and tried preparing a compiled region. The 32-row control prefix uses
a typed count on every recursive call. The reader also uses optional
parameters for the prepared prefix and for schema validation.

With the character guard installed, recognize a literal public closure
with a typed or optional binding among its first four parameters and
decline immediately. Read the current parameters every time. Limiting
the walk bounds work even for cyclic formal lists. The regular checks
handle later and nested patterns. Registered library calls, callback
preparation and unguarded execution keep their existing paths.

## Trial selection

Both experiments use main de809ae01fecfd79bb4f6ca255536b45cc21fb18
on Apple arm64, Rust 1.100.0, with the default native profile-guided
build. Use the [experiment log](../../experiment-log.md) for the
decisions and the earlier [suite](main/suite.txt) for the baseline.

The [callback probes](callbacks.rbel.md) showed a difference between
[calling a captured function and calling it by name](main/callbacks.txt).
Putting known captures first in the dispatch list improved the captured
[diagnostic](front/callbacks.jsonl) by just 0.63%. The original eight-character
decode [screen](front/screen.jsonl) gained 3.34% with three wins,
below the 8.07% threshold derived from [A/A](front/noise.jsonl).
Discard that change. The following measurements start again at main.

## One-character decode

The [initial A/A pairs](patterns/noise.jsonl) had a median absolute
change of 5.36%. Before comparing binaries, switch to groups of three
fresh process pairs. Alternate order continuously across groups.
Use each group's median percentage improvement, then the median
across groups. [Five new A/A groups](patterns/grouped-noise.jsonl)
varied by 1.64% in absolute median. Set a threshold of 3.29%.

The [screen](patterns/screen.jsonl) improved 8.18% with four of five
groups improving. The [confirmation](patterns/confirm.jsonl) improved
7.65% with ten of ten groups improving, saving about 0.72 ms per call.
Across individual pairs the result was 28 of 30 wins and 7.58% gain.
The table shows independent medians in milliseconds and grouped gains.
All cases use the original [checked micro benchmarks](../../../../../rbel/benchmark-json-decode-micro.rbel.md).

| Input | Main ms | Trial ms | Gain | Groups faster |
| --- | ---: | ---: | ---: | ---: |
| Empty object | 0.595 | 0.514 | 13.65% | 10/10 |
| Empty object with schema | 1.526 | 1.441 | 5.39% | 9/10 |
| True | 2.163 | 2.056 | 3.37% | 10/10 |
| True with schema | 2.533 | 2.392 | 5.21% | 10/10 |
| One-character string | 9.490 | 8.771 | 7.65% | 10/10 |
| Eight-character string | 17.384 | 15.804 | 9.21% | 10/10 |
| One Boolean field | 14.357 | 13.623 | 4.57% | 10/10 |
| One field with object schema | 14.885 | 14.028 | 5.28% | 10/10 |
| One field with property schema | 15.876 | 15.032 | 5.53% | 9/10 |

The [control check](patterns/callbacks.jsonl) fell from 0.542 to
0.432 ms. The captured callback on its own changed by 0.14%.
The named callback and identity probes slowed 1.84% and 1.92%.

## Reproduction

Build main and trial separately with the repository build script.
Run the [paired runner](../json-regions/pairs.py) from the trial tree.
Both binaries read the same documents and built-in library source is
unchanged. Substitute the two absolute binary paths below. For A/A
use the same baseline binary on both sides. Use 15 pairs for grouped
A/A or screening and a new path per run.

```sh
r=projects/rbel-performance/results
python3 "$r/json-regions/pairs.py" "$base" "$trial" 30 \
    areas/rbel/benchmark-json-decode-micro.rbel.md json-decode-string-1 confirm.jsonl
python3 "$r/json-callbacks/group.py" confirm.jsonl json-decode-string-1 3
```

## Larger inputs and separate probes

Five alternating pairs per input used the original preparation and
timing boundaries. Each row shows independent medians, median paired
gain and number of improving pairs.

| Input | Main ms | Trial ms | Gain | Faster |
| --- | ---: | ---: | ---: | ---: |
| [32-row prefix](patterns/prefix.jsonl) | 5.950 | 5.586 | 5.49% | 5/5 |
| [Notification](patterns/notification.jsonl) | 103.675 | 98.435 | 5.06% | 3/5 |
| [1,785-byte response with schema](patterns/response.jsonl) | 2,944.044 | 2,725.651 | 7.64% | 5/5 |
| [Same response without schema](patterns/plain.jsonl) | 2,923.577 | 2,734.123 | 6.63% | 5/5 |

The response remains above the 100 ms checkpoint. The notification
result is mixed. In the [44 scaling probes](patterns/scaling.jsonl),
one, two, four and eight Boolean fields took 13.62, 24.58, 47.18 and
93.20 ms. Each additional field cost about 11 ms. Three cases with
schemas were slower in this cohort. False slowed by 1.26%, zero by
3.63% and a one-character string by 1.52%.

## Correctness

The focused run passed 75 tests. Before the full suite, extend coverage
to a fifth-position optional binding and skip the compiler admission
assertion when compilation is explicitly disabled. The runtime code
did not change between these runs. The 16 decoder checks, two reader
rebinding cases and five callback probes all passed.

The three CLI builds produced matching output on [12 JSON cases](patterns/json-parity.jsonl),
[18 arithmetic and mutation cases](patterns/behavior.jsonl) and [eight
additional parameter and callback cases](patterns/parameters.jsonl).
Run the [JSON script](../json-regions/parity.py), [arithmetic script](../json-unary/parity.py)
and [parameter script](patterns/parity.py) with the main native binary,
trial native binary and trial Wasm file, in that order. The addition
mutation case still uses the symbol name to avoid the [previously
observed rendering delay](../json-unary/README.md).

A native PTY comparison using bracketed paste returned identical
transcripts on main and trial for the one-character decode, the first
optional default case, the typed error and live parameter mutation.
Both REPL processes exited normally. The six compiler tests, ten
source comparison tests, 353 reference forms, 295 public names,
reference library and stream checks passed.

| Build | SHA-256 |
| --- | --- |
| Main native | `bd971162a37c6a7313797adc53d0edcf7e5c6c79548c6084e7133da4329e4ee8` |
| Trial native | `a82a0f78bd1c495d85b107fb159aef070eb3b4b235170087f7aac0dc5b8e1617` |
| Trial Wasm | `e4377c2716538b21a71219975322a4533e6ae4a9cb9e122e2d0c3cc0436d064e` |

## Full suite

Five optimized native correctness runs passed. The [trial](patterns/suite.txt)
and [main](main/suite.txt) have identical target classifications for
all 130 workloads. 107 met target, three used a buffer and 20 exceeded
their limits including buffers.

| Guardrail | Main | Trial |
| --- | ---: | ---: |
| Correctness median | 84.14 s | 85.82 s |
| Reader paste | 0.418 ms | 0.442 ms |
| Bootstrap closure | 147 ns | 155 ns |
| Checked submission | 8.257 ms | 8.958 ms |
| Dungeon examine | 47 ms | 46 ms |
| Dungeon leave | 52 ms | 52 ms |

Seven cases slowed over 10% in the separate suite runs. The
[original nano document](patterns/nano-repeat.jsonl) and [text
document](patterns/text-repeat.jsonl) were each rerun in ten fresh
alternating process pairs. Here positive values mean slower.

| Workload | Separate suites | Paired repeat |
| --- | ---: | ---: |
| bootstrap-reduce-join-two | +10.13% | +1.30% |
| launch-apply-or | +34.56% | +2.60% |
| public-get-first-id | +61.07% | −0.15% |
| runtime-append-eight | +13.65% | +2.94% |
| scope-overflow-miss-prepared | +17.07% | −1.16% |
| prs-nested-string-64 | +13.45% | −2.15% |
| prs-string-64 | +15.69% | −1.40% |

Other separate-run slowdowns included 7.44% on authorized resource
reads, 5.20% on the 616-byte text read and 4.88% on the one-field
object with object schema. The latter improved by 5.28% in the original
confirmation. The bootstrap closure was 0.69% faster in ten fresh pairs.

For the two noisiest cases, use the same grouping method with five
process pairs per group. The [nano A/A](patterns/nano-grouped-noise.jsonl)
variation was 5.93% for public-get-first-id. The [printer A/A](patterns/text-grouped-noise.jsonl)
variation was 0.72% for prs-nested-string-64. Over ten fresh groups each,
the [lookup](patterns/nano-grouped.jsonl) slowed 3.04% and the
[printer](patterns/text-grouped.jsonl) slowed 0.64%, each slower
in six groups. In [ten REPL pairs](patterns/repl-repeat.jsonl) checked
submission gained 0.27%. The paste and single submission slowed
3.86% and 2.11% respectively. No slowdown above 10% repeated.
