# RBel after-work report · JSON decoding

December 11–12, 2026 · Five merges · [`9e40623` to `4d8f1f38`](https://github.com/getworkloop/coworker-protocol/compare/9e40623...4d8f1f38) · Paused at goal 1 of 9

**The full response now decodes in 2.445 seconds, down from 3.641 seconds.**
That saves 1.196 seconds per warm decode with the schema, a **32.85%**
reduction. We still need a 2.45× speedup to reach the first one-second
checkpoint and about 2,445× to reach the 1 ms goal.

**Progress was too slow.** Five merges took about 18½ hours of elapsed
time and closed none of the 23 original benchmark gaps. We gave too much
weight to getting individual changes merged. The [next pass](#how-to-speed-up-the-work)
should prioritize how quickly we can cut the time callers spend waiting
for the full response.

The most useful clue for the next pass is how close the two full-response
times are. Removing the schema changed the median by just 0.032 ms on
merged main, well inside the run-to-run spread. Start with the work both
paths share. On small inputs, schema handling still matters enough to push
an empty object over budget.

## What changed for callers

| Warm decode | Dec 11 ms | Dec 12 ms | Target ms |
| --- | ---: | ---: | ---: |
| Empty object | 0.590 | 0.453 | <1 |
| Empty object with schema | 1.534 | 1.319 | <1 |
| `true` | 2.972 | 1.813 | <1 |
| `true` with Boolean schema | 3.362 | 2.195 | <1 |
| One-character string | 16.261 | 7.275 | <1 |
| Eight-character string | 24.260 | 13.259 | <1 |
| One Boolean field | 23.343 | 11.961 | <1 |
| One field with object schema | 22.814 | 12.696 | <1 |
| One field with property schema | 24.097 | 13.542 | <1 |
| Notification | 136.116 | 79.536 | ≤1 |
| Full response without schema | 3,604.052 | 2,444.969 | Control |
| **Full response with schema** | **3,641.075** | **2,445.001** | **≤1** |

Each column gives five-sample medians from a separate snapshot. The
[original suite](results/9e40623-suite.txt) and [response baseline](results/json-regions/response-baseline.txt)
provide the starting point. The December 12 medians come from
the [fresh build of merged main](results/json-dispatch/README.md#merged-main).
We timed the public decode call with an initialized evaluator and prepared
inputs. The [1,785-byte fixture](benchmarks/thread-start.rbel.md) includes
the final newline. Its checked result took 2,417.495–2,450.455 ms on main.
These timings exclude transport and application startup.

## What shipped

The [string reader](results/json-counts/README.md) prepares a list of 32
control characters for every string. The response contains [89 strings](experiment-log.md#december-12-pre-expand-private-two-operand-apply).
Building that list repeatedly involves counting, calling functions and
binding arguments. That made general evaluator improvements useful even
on a one-character input.

| Merge | Change | Paired time saved on the full response with schema |
| --- | --- | ---: |
| [#205](https://github.com/getworkloop/coworker-protocol/pull/205) | Compiled single-argument whole-number addition used when decrementing a count. | [18.41%](results/json-unary/README.md) |
| [#206](https://github.com/getworkloop/coworker-protocol/pull/206) | Detected unsupported parameter patterns before scanning the arguments. | [7.64%](results/json-callbacks/README.md) |
| [#207](https://github.com/getworkloop/coworker-protocol/pull/207) | Validated finite unary counts in a single Bel traversal. | [0.65%](results/json-counts/README.md) |
| [#208](https://github.com/getworkloop/coworker-protocol/pull/208) | Sped up binding for leading typed parameters and trailing optional parameters. | [4.08%](results/json-parallel/README.md) |
| [#209](https://github.com/getworkloop/coworker-protocol/pull/209) | Compiled ordinary calls through the private dispatcher, kept macro expansion in the interpreter and automated verification. | [9.32%](results/json-dispatch/README.md) |

Each percentage is the median within-pair reduction against that change's
own baseline. They do not add up to the overall reduction. The smaller
probes helped us choose changes. For example, #207 saved 4.02% on a
single character, while its full-response effect was below the 2% floor.
For #209, the 113-character string improved in all ten confirmation pairs
by a median of 16.85%. All five changes preserved the public JSON implementation.

## How to speed up the work

The first recorded JSON run began around 6:41 pm on December 11. The
fresh measurements after #209 finished at 1:08 pm on December 12, Eastern
time. That works out to **about 65 ms saved on the full response per
elapsed hour**. This includes interruptions, waiting and building the
automation. We did not track active engineering hours separately.

The last cycle took **81 minutes**. These intervals come from the #208
and #209 merge timestamps and the local verification and refresh logs.

| Phase | Elapsed time |
| --- | ---: |
| #208 merge to #209 candidate ready, including work on the automation | 48 min |
| Automated verification, including 16 minutes for the full suite | 28 min |
| Final review and merge | 1 min |
| Rebuild and fresh measurements on merged main | 4 min |
| **Total through the initial refresh** | **81 min** |

The later outlier recheck falls outside this window. The first 48 minutes
included work we can reuse, so this cycle alone cannot establish the usual
cost of a merge. The larger concern is the size of the gains. Even if
every change cut the remaining decode time by 10%, it would take **75
more changes** to get from 2,445 ms to 1 ms.

### Proposed changes for the next pass

1. **Look for larger gains in the evaluator and compiler.** Profile the
   whole response and identify repeated work we could eliminate across
   many calls. Prioritize ideas with a plausible path to a 10×–100×
   speedup and measure how much of the full decode they can affect.
2. **Screen for impact early.** Check the full response alongside the
   smallest failing case before committing to a separate verification
   cycle. A result like #207's 0.65% on the response is a reason to
   defer the change or combine it with related work.
3. **Verify related changes together.** Keep each experiment measurable,
   then run the complete [acceptance checks](experiment-protocol.md#confirm-the-result)
   on the combined candidate. Keep all correctness and regression checks.
4. **Keep discovery running during verification.** While the reference
   machine verifies one candidate, have agents investigate the next
   bottlenecks on separate machines. Keep one timed job per machine.
5. **Track time saved per hour.** Record elapsed time, active engineering
   time and the change in the full-response median for each batch.
   Report milliseconds saved per elapsed hour and per engineering hour
   separately, alongside the remaining gap to the next checkpoint.

## What held up under review

- **No target changed status.** Across the [latest full suite](results/json-dispatch/suite.txt),
  107 of 130 workloads met target, three used their buffer and 20 exceeded
  the limit including any buffer. All 23 original gaps remain open, including
  nine in decoding. The full response is an additional goal.
- **Correctness passed, but the suite took longer.** All five runs passed.
  Median runtime rose from 86.99 to 94.66 seconds across the two snapshots
  (+8.82%). Four apparent slowdowns above 10% versus #208 prompted paired
  rechecks. None of the 87 remeasured cases repeated a slowdown above 10%.
- **The fifth merge passed the required checks.** These included native and
  Wasm comparisons, terminal submissions, four checks with compilation
  disabled and [all three CI jobs](https://github.com/getworkloop/coworker-protocol/actions/runs/49004864265).
  A separate [optional test with compilation disabled](results/json-dispatch/README.md#supplemental-test)
  remains inconclusive. Its exit status was lost near the 25-minute limit.
- **The post-merge outlier did not repeat.** The independent review flagged
  a 13.74% increase on `false` with a schema. In [ten paired repeats](results/json-dispatch/README.md#merged-main),
  each build won five times and main took a median 0.85% longer.

## What we learned

The fastest rejected idea saved 76% on a one-character string. It reused
the control-character prefix even after an in-place edit changed the
behavior of `first`. The [mutation check](results/json-regions/local-bindings/mutation.jsonl)
expected a caught error and got a successful decode. Any future shortcut
must preserve the effect of changes to live Bel values.

Two other ideas remain unconfirmed. Binding the remaining plain parameters
more efficiently saved [7.05%](results/json-pipeline/suffix/trial.jsonl)
on one character. Combining it with a faster handoff for the leading typed
parameter saved [9.58%](results/json-pipeline/handoff/trial.jsonl). Both
fell short of the 10% screening goal on the second machine. Neither went
through full verification on the reference machine.

We also saw a 15.12% difference on fraction addition between
[identical executables at different paths](results/json-parallel/README.md).
The cause remains unknown. The [experiment runner](pipeline/README.md)
now uses equal-length paths, alternates execution order and swaps locations
for confirmation. Independent investigations can run in parallel, with one
timing job per machine.

The runner keeps full verification before merge. When the Git trees match
and the verification record checks out, it reuses the full-suite report,
rebuilds clean main and measures the affected cases again. For #209 that
meant **345 fresh measurements across 69 cases**. The [#208 replay](results/json-pipeline/README.md)
tested the workflow and counts only once in the performance results.

## Where to resume

1. **Measure repeated string work on merged main.** Before #209 the
   [counter](results/json-pipeline/dynamic/counts.json) recorded 32 dispatches
   per ordinary character and 43,773 per response. Count again and isolate
   the [4.486 ms control-prefix cost](results/json-dispatch/main/string-costs.txt).
   Test whether a general improvement to list traversal helps both the
   one-character input and the full response. Keep the mutation check.
2. **Check whether number parsing depends on the remaining input.** Hold
   a ten-digit number constant and leave 0, 128, 512 or 1,140 characters
   after it. This would show whether the parser pays for text beyond the
   number it is reading.
3. **Recheck the full response against one second.** Keep decoding first
   on the [nine-goal roadmap](roadmap.md). Encoding is next once decoding
   meets its targets. The final full-suite run is still due at roadmap completion.
