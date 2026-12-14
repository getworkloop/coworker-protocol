# Compiling a call across a local assignment

The M4 Max on AC rebuilt [merged #221](https://github.com/getworkloop/coworker-protocol/pull/221)
at `9dbe072e09d4d820859f6b215cf9cac0b2d6fa32`. Its tree matches
the [accepted head](verified-221/summary.json). Keep the five-sample
[full suite](verified-221/suite.txt) from that head. All five fresh
runs in each of the six [focused documents](m4-main-221) checked
the original expected results. Rust 1.100.0 and the native PGO build
were compatible with the fixed #213 reference.

| Public decode | Median, ms | Range, ms |
| --- | ---: | ---: |
| Full response with schema | 121.660 | 120.431–129.207 |
| Full response without schema | 121.226 | 119.421–128.109 |
| Empty object with schema | 0.722 | 0.696–0.868 |
| True | 0.660 | 0.633–0.721 |
| True with Boolean schema | 0.902 | 0.861–2.029 |
| One character | 0.792 | 0.751–1.260 |
| Eight characters | 0.835 | 0.777–1.314 |
| One field | 2.535 | 2.415–2.652 |
| One field with object schema | 2.830 | 2.742–3.218 |
| One field with property schema | 3.419 | 3.356–3.852 |
| Notification | 5.852 | 5.721–6.044 |

The [earlier #219 certification](prior-219/evidence.json) and
[clean refresh](prior-219/refresh) are included to close the record
from the previous review cycle. That merged median was 141.649 ms
with schema and 141.105 ms plain. Use the [#220 comparison](../json-architecture-220/README.md)
for the separate build preparation change. Attribute the #221 gain
to the [matched pairs](verified-221/primary), which saved 19.594 ms
on confirmation. Keep the entire [caller review](verified-221/callers),
including the 24 µs cost of 8,000 synthetic prepared scope misses.

## What to compile

A separate [41-call replay](m4-main-221/meta.json) checked the same
full fixture. The two-second sampling window with a requested 1 ms
interval was entirely inside the timed calls. The observer increased
the per-call reading from 117.216 to 125.305 ms, about 6.9%.
The local trace is retained under `tmp/rapid/post-221/native.sample.txt`.
Its [sample counts](m4-main-221/counts.json) include 335 of 1,439
main-thread samples directly in the evaluator step, 274 in four
allocation and free routines, and 57 in live stack lookup. These
exclusive counts leave 773 samples elsewhere. The 394 samples
under library dispatch include nested calls. They overlap the
exclusive counts. Keep dispatch and allocation together when
ranking experiments. The schema and plain medians differ by
only 0.435 ms.

## Separate Studio experiments

Each discovery table uses `no-pgo` builds on one M2 Max Studio.
Read the gain and time saved as medians of within-pair changes.
The five pairs alternate order with identical executable names
and equal-length locations. A/A rows compare copies of the control.
The two earlier series use #220 as the source revision.

- [Registry proof](discovery/arc10-summary.tsv) · [builds](discovery/arc10-builds.tsv)
  · [pairs](discovery/arc10-pairs.tsv). The guarded draft with both
  traversal changes and the three correctness fixes saved 15.09%
  against #220, 15.03% over the corrections alone. The additional
  protection for form registry edits cost 0.25% against the earlier draft.
- [Preliminary compiler](discovery/arc11-summary.tsv) · [builds](discovery/arc11-builds.tsv)
  · [pairs](discovery/arc11-pairs.tsv). Relative to the guarded draft,
  the procedure, indexed slots and terminal assignment saved 15.60%.
  The separate long character traversal lost all five pairs. Drop it.
  On both [guarded](histories/guarded) and [through](histories/through),
  17 supplementary histories matched the controls, including 12 with
  both engines. The probes also preserved 455 observations, 100 exits,
  64 summaries, 121 cold cases and 91 post-write cases.
- [New clean #221 comparison](discovery/arc12-summary.tsv) · [builds](discovery/arc12-builds.tsv)
  · [pairs](discovery/arc12-pairs.tsv). `proc` runs a closed procedure in fresh slots.
  `slots` additionally compiles the cursor with inlined helper operands.
  `through` also follows a terminal call in which the child actually
  writes. All three won five full-response pairs against #221.

| Trial | Control | Paired gain | Paired ms saved |
| --- | --- | ---: | ---: |
| Procedure | #221 | 10.51% | 18.634 |
| Indexed cursor | #221 | 13.89% | 24.420 |
| Through a writing call | #221 | 14.60% | 25.708 |
| Indexed cursor | Procedure | 3.98% | 6.311 |
| Through a writing call | Indexed cursor | 1.32% | 2.005 |

The two incremental comparisons also won five pairs each. Crossing
a writing call allows a wrapper to return from a guarded callee while
preserving the effects of the last assignment. This is covered by
`activation_prefix_commits_only_a_writing_terminal_call` and
`activation_prefix_crosses_a_closed_reader_call`. Verify the three
steps as one batch, including additional fresh suffix and shadow tests.

One field gained 5.53%, the notification 12.41% and parsing 18.86%.
Converting a prepared node slowed 3.49%. The schema Boolean slowed
1.72%. Plain true went from 0.987 to 1.003 ms on these `no-pgo`
builds, a signal to check on the reference machine. Keep all original
targets for PGO acceptance. No Studio sample qualifies the M4 build.

## Held extensions

A callback projection removed 92,170 evaluator steps on top of the
compiler but changed [nine of 18 expansion inventories](projection/mixed.tsv).
[Through](projection/control221-through-mixed.log) agreed with
[#221](projection/fresh221-mixed.log) on all of them. When a call
used a nested result followed by a variable, projection skipped three
lookups. After a peer edited the lookup body, the next evaluation
[raised an error](projection/v3final-through-mixed.log) instead of
returning the expected list. Keep the [input](projection/mixed-inputs.txt)
and [peer observation](projection/mixed-vref.rs.txt). Exclude projection
from timing and acceptance pending a new proof. A separate speculative
register program removed fewer than 0.2% of evaluator steps and no
pair allocations. Defer it.

## First M4 submission

The [procedure candidate](first-through/summary.json) at 5f2e7d1b won
five of five screening pairs and ten of ten fresh confirmation pairs.
Both orders improved after swapping executable locations. Confirmation
gave 15.57% or 18.125 ms saved, above the A/A floor of 5.31%.
This does not establish the clean 100 ms checkpoint. The
[complete report](first-through/report.md) blocks the change.

| Repeated case | Extra time, µs | Slowdown | Slower pairs |
| --- | ---: | ---: | ---: |
| Empty string decode | 90.354 | 13.51% | 10/10 |
| Empty string with schema | 105.229 | 10.37% | 9/10 |
| Empty string reader | 77.109 | 32.64% | 10/10 |

The reader advanced its input once, prepared the controls, and found
no loop iterations. An ordinary final test can leave dispatch entries
live after that initial write. The procedure correctly discarded its
speculation but had paid almost all of its setup cost. Skip preparation
for a single short character list where the setup is unlikely to pay
off. Inspect at most two links, leave the value untouched and call the
existing evaluator. Any replacement must repeat these cases before
confirmation. Keep the [canonical results](first-through/suite.txt)
and [frozen repeats](first-through/repeat-frozen) from this attempt.
