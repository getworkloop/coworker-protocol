# Compiled procedure calls and the remaining traversal cost

[Merged #222](https://github.com/getworkloop/coworker-protocol/pull/222)
took **100.706167 ms** for the full response with schema and **97.344 ms**
for the plain response. The schema median missed the 100 ms checkpoint
by 0.706167 ms. The earlier 98.591 ms candidate confirmation does not
count for this checkpoint. Five of the original nine cases meet 1 ms.

## M4 Max on AC

The [merge](m4-main-222/source.json) and [accepted commit](verified-222/summary.json)
share tree `5def51861e654e95813a19cf4bae8fd376473f15`. Retain the
[full suite](verified-222/suite.txt) on that tree. Rebuild native with
profile-guided optimization and Rust 1.100.0 on clean merged main.
The [fresh measurements](m4-main-222) checked every complete result
in the six focused documents five times. The primary still calls
`std/json/decode` with the response schema and all 1,785 bytes including LF.

| Public call | Median in ms | Range in ms |
| --- | ---: | ---: |
| `codex-thread-start-decode` | 100.706167 | 98.554084–101.388667 |
| `codex-thread-start-decode-plain` | 97.344000 | 96.478542–104.980708 |
| `json-decode-empty-object-schema` | 0.727104 | 0.692892–0.762979 |
| `json-decode-one-field` | 2.328233 | 2.284696–2.504842 |
| `json-decode-one-field-object-schema` | 2.589987 | 2.563363–2.933379 |
| `json-decode-one-field-property-schema` | 3.284258 | 3.153492–3.369088 |
| `json-decode-string-1` | 0.660367 | 0.652771–0.729688 |
| `json-decode-string-8` | 0.677892 | 0.645521–0.728450 |
| `json-decode-true` | 0.634475 | 0.601158–0.645212 |
| `json-decode-true-boolean-schema` | 0.887504 | 0.871242–0.954563 |
| `json-decode-notification` | 5.066209 | 4.930625–5.938541 |

The [acceptance report](verified-222/report.md) covers 130 cases,
correctness in 88.52 s and the initial, repeated and cumulative checks.
The earlier [failed run](../json-procedures-221/first-through/report.md)
remains separate. The bounded short-text decline cleared all three
prior empty-input regressions. The [caller replays](verified-222/callers)
used the same 21 operations on each reference, with a same-binary
control and a ten-pair repeat swapping the executable paths. Against
frozen #213, the public first-row lookup added 104.5 ns in the
document repeat and saved 392 µs for 8,000 repeated public calls.
Against #221 those 8,000 calls saved 4 µs. No caller crossed both
regression thresholds. No previous target was lost.

The first [extra assignment checks](verified-222/parity-assignment_calls.jsonl)
expected the printer to expand a tail twice. Main, candidate and Wasm
all used the same shared-cell notation. The [recheck](verified-222/parity-assignment_shared.jsonl)
keeps identical calls and answers and corrects the expected spelling.
The original comparator's two identity checks returned true. Count the
six expressions once. The remaining 14 were cursor and procedure probes.

The [helper histories](helper-preparation/records.tsv) compare 94
ordered results, revision changes and final resolutions. On the first
draft the first five [affected calls](helper-preparation/differences.json)
left three extra primitive resolutions after a helper was called
again. Requiring the same prepared template removed every difference.
The last two [coverage records](helper-preparation/coverage.txt) are
the two schema calls, each with 3,066 writes and 88 completed procedures.

## Profile and untimed execution counts

The [41-call profile](m4-main-222/counts.json) sampled a separate
process on the clean M4. Of 1,419 samples, the evaluator dispatch loop
had 361 exclusive samples, and freeing or allocating memory had at
least 253. The compiled procedure path appeared on 172 stacks, including
its children. Do not sum inclusive times.

The [private dispatch counts](private-sites-222.txt) come from separate
Studio test builds. Each line has a workload and two counts. A
`private` row counts calls and all steps from that entry until the next
closure in the same machine. It includes work after the callee returns.
An `edge` counts immediate transfers and all transitions respectively.
Rows for templates and rest lists count new pairs and occurrences.
The full case executed 316,812 closure calls and 962,613 VM steps.
All 30,688 transitions from `mev` to `ev` were immediate. The interval
after the 23,103 calls to `no` included 122,763 steps.

The [construction probes](pair-changes-222.txt) report created pairs,
live pairs at return and peak simultaneous pairs, then traversal
counts. The full call constructed 669,179 pairs. At return 2,462
remained live. Compiling the eligible reverse-by-insertion recursion
as one traversal saved 52,280 pair creations and 17,910 VM steps.
Reusing uniquely owned argument lists separately saved 27,414 pairs
but left all dispatch steps. The first observer test ran before
observation was enabled. After enabling it and asserting the active
state, all eight tests passed. Hold this change for a larger reduction.

Two untimed experiments kept the caller's pending work while executing
a child in shared slots. The [strict selector](strict-slots.txt)
increased the number of steps. A [read-only check](readonly-slots.txt)
for a dependency walk that would fail without publishing anything
reduced the warm count to 827,272 steps and 562,153 pairs. The two
numeric columns after each workload give the disable switch (1 for
control, 0 for trial) and invocation number. Keep this work separate
pending adversarial checks for edits, scope and return order.

## Earlier Studio comparisons

All [raw pairs, summaries and build fingerprints](discovery) here
use `no-pgo` native builds and five alternating process pairs.
The two machines have separate controls. All timing excludes counters.

- The [deferred continuation](discovery/arc13-summary.tsv) used the
  early compiler experiment as control. It gained 7.76% on the full
  response and 13.84% on the notification but lost 11.83% on true.
  Keep the cost of declining a call in the design.
- The [second register experiment](discovery/arc14-summary.tsv)
  gained 1.41% over the early compiler. The [next version](discovery/arc19ab-summary.tsv)
  with a direct pending operand saved 3.84% over clean #221. Pooling
  detached pairs lost 2.16% on its own and 2.36% with the pending
  operand. Drop pooling.
- The [repaired compiler and callback](discovery/arc20-summary.tsv)
  ran during substantial Studio drift. Control medians moved from
  177 to 273 ms. The callback improved prepared conversion by 52.14%
  but the full gain of 10.17% missed its noise floor of 28.69%.
  Repeat on the refreshed Studio before using either comparison.

## Combined traversal checks against #222

The [callback histories](callback-histories.json) matched byte for byte
in the result, private resolution inventory and revision probes.
These include 136 values, 232 inventories, 232 revision records and a
mixed-operand case that edits a private lookup through a peer evaluator.
An additional 30 helper bodies under six pending continuations matched
for all 180 results, 180 inventories and 180 sets of revisions.
The direct tests cover cold calls, aliases, mutations, observation and
a displaced branch. Three further tests were added after discovery,
before reference verification. No data from these checks contributed
to the timing samples.

The [clean #222 Studio repeat](discovery/arc25-summary.tsv) used
`no-pgo` executable SHA-256
`f9e080cfd915695a12427a88cb9ccd6357e7d2b138bd7c8e040bd95d4419b4c2`.
See [raw pairs](discovery/arc25-pairs.tsv) and
[builds and test counts](discovery/arc25-builds.tsv). The same
binary at the two paths differed by less than 1% in each calibration.
Each comparison below won all five pairs. Savings are the median of
the individual differences.

| Control | Candidate | Saved ms | Paired gain |
| --- | --- | ---: | ---: |
| Main | Callbacks | 17.824 | 11.73% |
| Main | Linear reversal | 3.550 | 2.35% |
| Main | Both | 19.6665 | 13.14% |
| Callbacks | Both | 3.257 | 2.45% |
| Linear reversal | Both | 15.384 | 10.53% |

The combined runtime gained 52.39% on prepared conversion, 3.80%
on parsing and 4.45% on the notification. Empty string, one field
and Boolean schema controls stayed within 5%. Advance both changes
to M4 acceptance. Their benefits were measured together and with
each component removed.

## Adversarial check after the first full run

[The first measurement](pre-guard-223/review.md) preserves the rejected
1dc812a result. With a shared private conditional descriptor a second
evaluator could replace the expansion at the same revision using a
different registry. A callback then returned a pair instead of raising
`bad-clo`. This needs private evaluator setup. It has a direct Rust
reproducer. Check the branch structure and each operand's identity,
including the original parameters and body of function expansions.
All 310 projections still execute. The 601 histories and 48 examples
match #222 after the repair. Use fresh acceptance on the changed tree.

## Changes to private expansions in a second evaluator

[The second measurement](pre-case-223/review.md) was rejected despite
passing certification. A changed quote in the private case transformer
allowed a callback to skip an error. Unchanged #222 already skipped
changes to the same site in ordinary case selection.

The [first correction](case-controls/case40-summary.tsv) checked three
sites and passed six reproductions. The full response changed by 0.05%.
Drop this trial because it missed template changes. The
[separate Studio replay](case-controls/case-probe-222.txt) reproduced
20 failures in 22 comparisons on #222.

The shared check records a change from another evaluator when filling
an expansion or its immediate or template targets. Keep weak references
to the protected pairs with the image owner. The record survives
reattachment and the other evaluator's exit. Independent evaluators
still use the shortcuts. The measured image adds 33,110 weak entries,
about 259 KiB on the M4. Pair size stays unchanged.

After a shared change the case, callback and reversal shortcuts
decline. All 34 [direct calls](pre-case-223/owner-check.jsonl) match
ordinary evaluation, including the original errors. On its own on #222
the shared check gained 1.49% in five Studio pairs on the full response.
Its purpose is to preserve behavior.
