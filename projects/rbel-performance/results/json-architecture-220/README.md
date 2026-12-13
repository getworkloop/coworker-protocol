# Where the complete decode spends time

The primary call is the [public decode with the response schema](../../benchmarks/thread-start.rbel.md).
Keep all 1,785 bytes including the final LF and check the complete result.
The plain response and nine original cases are controls. All timings use
unmodified benchmark documents with preparation outside the timer.

## Clean main

The M4 Max was on AC for its fresh reference build at #220
(`88ef48746a49c5f5963466d7daa7fadf50b230a0`,
tree `12607f976032d0dda1f8b448e3616d8dadf347a7`). All 130 suite cases
ran, with no new target misses against #219 or #213. Correctness took
84.59 seconds. The frozen #213 binary and suite passed the project's
digest, input, revision, toolchain and machine checks. Both builds used
the pinned Rust 1.100.0 environment.

| Machine | Build | Schema median and range, ms | Plain median and range, ms |
| --- | --- | ---: | ---: |
| M4 Max | Native PGO | 135.784 (133.209–137.021) | 138.080 (134.359–141.978) |
| M2 Max Studio | Native PGO | 151.408 (150.977–152.687) | 150.645 (150.447–151.642) |

The Studio completed a separate reference run before discovery. Use
only within-machine pairs. #220 changed build preparation and verification
tools. Do not attribute a timing change from #219 to the evaluator.

## Accounting for work

The [Studio phase checks](studio-219.tsv) use #219 and an optimized build.
Parsing took 129.144 ms, conversion of a prepared node 18.801 ms and the
public call in that document 149.203 ms. These are separately evaluated
expressions. Their costs can overlap. The similar schema and plain
medians make removing schema checks an unpromising direction.

The [untimed counters](traffic-220.tsv) show the scale of the dispatch
problem. A warm call ran 1,223,476 machine steps, 372,265 of them inside
nested machines. There were 907,448 calls to the pair constructor. These
are calls, not bytes retained. All 89 string loops ran the existing cursor
optimization, yet all 89 enclosing string calls went back to the evaluator.
The compact-number guard visited input pairs 631,867 times. The
disjointness check visited them 79,809 times. The same pair can occur
many times in either count. Neither counter measures a share of wall time.

This favors keeping the enclosing procedure and its small helpers in a
single activation, avoiding repeated traversal of unread tails, and
reducing the number of evaluator handoffs that remain. A successful
shortcut must leave the same live lookups, assignment order, expansion
state, caller continuation and result identity as the ordinary path.

## Reproduce the diagnosis

Use separate disposable exports of #220. The two diagnostic patches use
zero context and belong only on that exact tree. Use the pinned development
shell, with the export's `coworkers/bin` on PATH. In the first export,
apply [the counter patch](counts-220.patch) with
`git apply --unidiff-zero` and build using
`coworkers/rbel-bootstrap/build.sh ./counts --standard`. Run
`./counts --benchmark projects/rbel-performance/benchmarks/thread-start.rbel.md`
with `RBEL_COUNT_REVIEW=codex-thread-start-decode`. This warms the
expression, counts the next call and checks the result outside the
counter interval. For the other rows select the corresponding IDs and
their original documents. Never time a counter build.

In the second export, apply [the peer probes](semantics-220.patch)
the same way and run `coworkers/rbel-bootstrap/build.sh ./tests --test`.
Run `./tests --nocapture --test-threads=1 local_map_control_order private_literal_peer_review`
with and without `RBEL_AOT_DISABLE=1`. The [compiled failures](before-220.txt)
show two independent errors. A two-turn loop advanced the expansion
revision twice instead of four times. A peer edit of the private
literal predicate left a compiled callee using the previous body.
The forced interpreter agreed with both controls.

## Reading the discovery files

Each batch has a build table with the source tree, binary digest and
focused test count, a table of individual pairs and a summary. Sources
start at #220. Each row uses standard builds on the Studio, with
alternating orders in equal-length paths. For `probe/noise`, A and B
are copies of the reference. For `probe/trial` and the supplemental
checks A is the reference and B is the trial. Gains and savings are
medians of paired changes. Only fresh PGO verification on the M4 can
qualify a revision for merging.

- [First procedure and traversal trials](arc01-summary.tsv) ·
  [builds](arc01-builds.tsv) · [pairs](arc01-pairs.tsv).
  `ordered` preserves the two writes per cursor turn.
  `proc` adds guarded procedure execution. `all` adds both traversal changes.
  Reject `proc` and `all` because they skipped public syntax watches.
- [Isolated traversals](arc02-summary.tsv) · [builds](arc02-builds.tsv) ·
  [pairs](arc02-pairs.tsv). `scan` uses the live predicate traversal,
  `prefix` leaves the terminal loop turn to the ordinary evaluator and
  `both` combines them. All three include `ordered`. `private` tested the
  first separate private-source guard with handler coverage. It missed
  a shared alias in an alternate image. Absolute speed shifted during
  this series. The two direct marginal comparisons and the combined
  comparison each improved in all five pairs.
- A group-identity check rejected a still-current handler after a clean
  reattachment. Its three builds completed and no timing was taken.
- [Stable evaluator identity](arc04-summary.tsv) · [builds](arc04-builds.tsv) ·
  [pairs](arc04-pairs.tsv). `owner` is the private guard on its own.
  `fixed` adds the ordered writes. `safe` names the combination with both
  traversals in the raw files. Reject this version. All 30 focused tests
  passed, but the broader evaluator run failed one of 471. The excluded
  list constructor in an alternate image advanced the private revision
  after an edit. Keep the existing test for this case.

The [M4 suite](m4-main-220/suite.txt) and [focused samples](m4-main-220)
include repeats for every sibling in the flagged documents. In the
[frozen](m4-main-220/base213-repeats.tsv) and
[moving](m4-main-220/base219-repeats.tsv) comparisons, A is #213 or
#219 and B is #220. The last column is the time change, so a positive
value means slower.

## Selected runtime

The corrected runtime tree is `081240e47a420dbd304c3a5584004f4c1cdff533`
before adding this evidence. Generated callers can inline list
construction. When a restored image aliases the body of the constructor
or its append helper with mutable globe data, the group stays on the
ordinary path. This preserves the original unprotected-source test
without making excluded mutable data part of the dependency group.

The [final build record](arc06-builds.tsv) lists the trees for the
private guard, both fixes, and both fixes together with the traversals.
See the [summary](arc06-summary.tsv) and [individual pairs](arc06-pairs.tsv).
The complete change won five pairs on the checked response with
15.87% median paired improvement. The separate one-field and notification
comparisons gained 3.33% and 2.42%. These are discovery results.

An independent scratch export used the same source changes plus
test-only observers. The [observations](semantic-checks/comparisons.json)
cover shared captures, live literal edits and ordered cursor writes.
Both engines ran the short cases. The five long cases used independent
expected values for the optimized path. The separate interpreter control
for the original two-turn failure agreed at both peer revisions.
The [history digests](semantic-checks/records.json) identify the
result, write-count and site inventories checked against the ordered
control. No diagnostic code is part of the production build.

## First M4 candidate

The [initial report](first-m4/report.md) and [suite](first-m4/suite.txt)
cover f8ff8378. The [manifest](first-m4/summary.json) identifies both
references, builds, inputs, primary pairs, secondary comparisons and
ten-pair repeats. The [caller workload](first-m4/callers/workloads.txt)
includes 8,000 repetitions of each small lookup. See the raw pairs and
per-loop totals against [#220](first-m4/callers/base220) and
[#213](first-m4/callers/base213). The 16 µs stress-loop slowdown is
flagged in the original file. See the [experiment log](../../experiment-log.md)
for the caller comparison and disposition. Additional three-way checks
ran the [cursor](first-m4/parity-cursor_control.jsonl) and
[scan](first-m4/parity-procedure_scans.jsonl) examples. These results
belong to the initial draft. The new form-edit checks require a new head.

## Peer writes to the form registry

In a disposable checkout, append [the test](form-edits/quote-peer-matrix.rs)
to coworkers/rbel-bootstrap/aot.rs. Build with
`coworkers/rbel-bootstrap/build.sh ./tests --test`. Run
`./tests --nocapture --test-threads=1 quote_peer_matrix` and repeat
with `RBEL_AOT_DISABLE=1`. Each test performs 48 checks. The identical
nine failures on [#220](form-edits/main220-active.txt) and
[f8ff8378](form-edits/draft221-active.txt) disappear in the
[original](form-edits/main220-disabled.txt) and
[draft](form-edits/draft221-disabled.txt) interpreter controls.

The first bounded proof passed that matrix, then failed on a
second compiler attachment after an edit. Stop that experiment before
timing. Refuse attachment without both live handler proofs. The
[corrected answers](form-edits/corrected.txt) match both interpreter
controls. The permanent tests also edit the condition handler, check
ordinary calls before and after reattachment and cover a cyclic tail.

## Other experiments on the initial draft

These standard-build comparisons used the Studio. The reference
`safe` is the first draft before the registry repair.

- [Procedure builds](arc07-builds.tsv), [all pairs](arc07-pairs.tsv)
  and [summary](arc07-summary.tsv). The revised guarded procedure,
  indexed arguments and guarded prefixes gained 13.91% together, with
  five wins. In a separate phase comparison, parsing gained 18.69%
  and conversion of a prepared node slowed 3.88%. Recheck after merging.
- [Dispatch builds](arc08-builds.tsv), [all pairs](arc08-pairs.tsv)
  and [summary](arc08-summary.tsv). Linking ordinary evaluator transfers
  gained 0.76%, the primitive continuation gained 1.99% and together
  they gained 2.28%. Defer both changes. The reduction in counted
  transfers exceeded the reduction in elapsed time.
