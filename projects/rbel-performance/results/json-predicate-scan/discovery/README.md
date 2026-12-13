# Reusing the Bel source for a prefix scan

## What ran

The existing compiler collects the guide's definition of split, including optional argument binding, the predicate call, recursion and prefix construction. A simple guard allows the existing compiler to run the callback when it compares its argument with literal characters or nil. No new operation implements splitting in Rust. Check the original predicate, operator binding, library and stack first. Keep observation, dynamic shadows, side effects, nonlocal exits and unrecognized input in the ordinary evaluator.

All discovery samples below use standard builds on the M2 Max. Run the [complete checked response](../../../benchmarks/thread-start.rbel.md) under the original conditions. Require four wins in five alternating pairs and a median gain at least 10% or twice control variation, whichever is larger. Report the smaller examples separately. Timings are in seconds. The [build and result index](screens.json) lists the inputs, executable hashes, tree identifiers, test counts and paired gains. All timing arms on each row used the same machine, flags, toolchain and workload.

| Runtime | Change | Rust checks | Full checked response | One field | Notification |
| --- | --- | ---: | ---: | ---: | ---: |
| ca404a11 | [Ordered assignment control](each3-noise.jsonl) | 196 | [17.46%](each3-trial.jsonl) | [14.09%](each3-micro.jsonl) | [16.97%](each3-notification.jsonl) |
| ca404a11 | [Predicate scan](traverse1-noise.jsonl) | 192 | [10.40%](traverse1-trial.jsonl) | [−0.08%](traverse1-micro.jsonl) | [−1.32%](traverse1-notification.jsonl) |
| 69f518f3 | [Predicate scan](traversec-noise.jsonl) | 199 | [10.27%](traversec-trial.jsonl) | [0.99%](traversec-micro.jsonl) | [0.63%](traversec-notification.jsonl) |
| 69f518f3 | [Separate loop ordering correction](whileorder1-noise.jsonl) | 197 | [0.54%](whileorder1-trial.jsonl) | [−0.17%](whileorder1-micro.jsonl) | [0.81%](whileorder1-notification.jsonl) |

Each predicate trial won all five full-response pairs. The preview cd032007 merged as 69f518f3 with the same tree. The earlier [digit breakdown](../../json-local-traversal/discovery/digits.rbel.md) identified two repeated scans. In the [first comparison](traverse1-digits.jsonl) on ca404a11, reading the entire ten-digit input fell from 14.190 to 8.043 ms. After the ordered assignment change the [same input](traversec-digits.jsonl) fell from 14.092 to 8.137 ms. Splitting at an exponent marker took 0.291 ms after 3.244 ms. Splitting at a decimal point took 0.240 ms after 3.147 ms. The remaining digit loop cost 4.862 ms.

After the merge and refresh, the same executables ran [five new controls](merged-controls.jsonl) and [five new pairs](merged-trial.jsonl) with a 10% threshold. The checked response improved by 10.03% in five wins. The medians were 207.509 ms and 186.894 ms.

## Other experiments

A [shared-template probe](while-order.rs.txt), added to the end of base.rs for diagnostic builds, exposed a pre-existing issue on both ca404a11 and 69f518f3. A two-iteration while loop generated two observable revisions instead of four. A separate change restoring the writes in order corrected both [peer results](while-order.tsv). The [test module](census.rs.txt) added to aot.rs checked 245 expansion histories in each of the same three builds. The sorted inventories agreed byte for byte, with [this digest](expansions.sha256). That loop change is separate from the predicate compiler.

A full procedure prototype initially failed two checks for using its new path. The original private and handler was present and the compiler declined it. A subsequent review found an implicit assignment binding that must reach nested typed calls. Neither initial variant supplied timing evidence. A diagnostic build that matched calls and returns through public stack identities left 225 frames unmatched on the response and six on one field. Discard that timing breakdown.
