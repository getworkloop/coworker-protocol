# RBel worker rotation and handoffs

Keep one owner for each active implementation role. Use a fresh thread when
independent judgment is worth more than the context the current worker would
carry forward. The manager keeps the decision history across rotations.

## Who decides and when

All check-ins run in the managing chat. Times are minutes past each hour,
Eastern time. Each check has a distinct job.

| Check-in | Responsibility | When to start a fresh thread |
| --- | --- | --- |
| Performance at :00 and :30 | Give the current worker one bounded experiment, inspect verification, and track the next [roadmap](roadmap.md) checkpoint. | Strategy reviews rotation after five merged performance PRs. Aim to hand off within five to eight merges, at a major milestone, or after sustained diminishing returns. |
| Planning at :07 | Commission a read-only review, check the evidence, and bring back the most useful experiment. | Open one new planner after five performance merges since the last brief's baseline, or earlier at a verified milestone or genuine stall. Archive it once the brief is handed off. |
| Quality of life at :15 and :45 | Track the tooling worker's fixes through adoption, including false retries, manual steps and elapsed verification time. | Strategy reviews rotation when a major initiative closes or the next problem needs different expertise. Check adoption and leave a rollback path first. |
| Strategy at :37 | Assess direction, compare alternatives, and decide whether to keep, prepare to replace, or replace each implementation worker. | Keep the manager for continuity. If the objective changes substantially or the decision history becomes unreliable, surface a manager handoff to Randall. |

The manager and authorized workers can use subagents for bounded work such
as independent review or parallel investigation. Give each a distinct scope
and reconcile the results. A subagent does not take over a worker's role.
Use ordinary assignments with a decision criterion and stopping point.
Keep goal mode off after the agreed pause.

## What counts

- Count each merged performance PR once, including a batch with several
  changes. Exclude tooling, documentation, drafts, closed unmerged PRs,
  retries and experiments that never landed. Keep separate counts for the
  current performance worker and the current planning cycle. A new planner
  does not reset the worker's count.
- Use the last merged performance revision at the start of a planning
  review as its anchor. Include new evidence that arrives during review
  without commissioning a second planner for the same event. Record the
  trigger and revision. Only one planner should be active at a time.
- A milestone requires a verified result on clean merged main. A stall
  means two distinct experiments without a useful gain, or a recurring
  blocker that challenges the approach. A noisy sample, one held PR,
  waiting for CI, or a deliberate pause is insufficient.
- Start planning while execution finishes. A fresh review can be useful
  even when the current worker is still the best person to implement it.
  Preserve the independent review required by the
  [experiment protocol](experiment-protocol.md).

## How strategy decides

At each review, check the latest AWR (after-work report), assignments,
merged PRs, clean measurements and outstanding ownership. Look for these
patterns before choosing a response.

| Signal | Evidence to look for | First response |
| --- | --- | --- |
| Tunnel vision | Several variants repeat an unsuccessful mechanism without testing a different explanation. | Ask for a competing hypothesis and a test that could disprove it. |
| Context loss | A worker repeats a rejected trial, forgets a constraint, or uses superseded evidence. | Restore the decision record. Rotate if the problem persists. |
| Excessive caution | An isolated percentage or synthetic loop keeps blocking work after representative callers have been checked. | Compare absolute paired costs, call counts, execution order and real caller impact. Respect every required gate. |
| Architectural transition | The dominant cost or the next milestone requires different expertise. | Obtain an independent assessment and hand off at a safe boundary. |
| Coordination overhead | Repeated explanations and manual interventions exceed the effort of onboarding a replacement. | Remove avoidable process friction and compare the remaining cost with a handoff. |

Choose **keep** when the worker has a useful next test and continuity
matters. Choose **prepare** when the evidence favors rotation but a PR,
measurement, or report still needs an owner. Choose **rotate** when a
fresh approach is warranted and the handoff is ready. At eight merges,
record the reason and next review point if continuing. A real correctness
failure, lost target, or material caller regression merits investigation.
Holding the change can be the right decision.

## Handoff sequence

1. **Close the current assignment.** Finish the PR and refresh clean main,
   or leave it unmerged with a reproducible blocker. Record whether any
   experiment, investigation, certification or refresh still depends on
   the current main revision. Respect explicit pauses.
2. **Write the AWR.** Use the template below. Separate accepted outcomes
   from provisional findings and recommendations. Link raw evidence so
   the next worker can inspect it without reconstructing the conversation.
3. **Obtain an independent brief.** Reuse a current brief when it covers
   the decision. Otherwise have the planning check arrange one. Ask for
   three distinct hypotheses, their plausible benefit and risks, the
   cheapest test that could rule each out, and a recommended first test.
4. **Transfer evidence first.** Strategy checks for an existing successor
   before creating one fresh thread in the same project. Provide the
   objective, verified revision, evidence paths, constraints, known
   blockers and current permissions. Ask for an independent diagnosis
   from source and measurements before reading recommendations.
5. **Compare and assign.** Have the incoming worker compare its diagnosis
   with the AWR and planner, explain disagreements, and propose one
   discriminating experiment. Confirm the new worker has the right
   baseline and scope before assigning execution.
6. **Retire the outgoing worker.** Record the change in the managing chat,
   update the relevant check-ins to follow the new owner, and verify the
   schedules. Archive the outgoing thread and retain its evidence link.
   Do not send further assignments to it or restart a paused goal. If a
   handoff is interrupted, check the roster and pending messages before
   creating or assigning anything else.

## When to archive

Archive finished RBel threads and verify they appear in archived history.
Keep the thread link, revision and outcome in the handoff. Planning archives
each planner after recording its brief. Strategy archives performance and
tooling workers after their last obligations are complete or transferred.
At project close, archive the remaining finished workers even if there is
no successor. Keep the managing chat open while it owns the check-ins.

An idle worker may still own a blocked PR, an adoption check or an unfinished
report. Keep it available until those responsibilities are resolved. Consult
archived evidence by link without reactivating the worker. Archiving does
not reset merge counts or trigger new research.

## Verification and authority

The [benchmark design](benchmark-design.md) and experiment protocol govern
measurements. Keep M4 Max acceptance separate from M2 Max Studio discovery.
Use current and frozen references on the same host. Preserve live Bel
semantics, native and Wasm parity, CI, existing targets and regression
checks. Escalate policy or correctness requirement changes to Randall.

The tooling worker can test, publish and merge its own tooling PRs in
an isolated worktree after applicable tests, CI on the final head and
required reviews pass. Coordinate a gap between experiments before moving
main. Git worktrees share refs. Refresh the performance baseline after a
tooling merge before accepting another candidate. Track the version actually
used and distinguish measured time saved from estimates. The manager
coordinates this work and leaves execution and merges to authorized workers.

## Copyable handoff record

| Field | What to record |
| --- | --- |
| Decision | Date, role, keep / prepare / rotate, evidence, counted PRs, last planning anchor and next review trigger |
| Ownership | Outgoing and incoming thread links, last assignment, active runs, worktree, open PRs and release of pinned main |
| Verified baseline | Merged revision, host, workload, sample median and range, raw evidence, suite and CI status |
| Open questions | Held changes, failed hypotheses, reproducible blockers, remaining targets and missing evidence |
| Workflow | Runner revision, adoption status, avoidable retries, stage times without overlapping tasks, manual steps and rollback |
| Recommendations | AWR and independent brief links, differing interpretations, first test, failure criterion and decisions reserved for Randall |
| Transfer | Successor acknowledgment, next assignment, updated check-ins, any required goal pause confirmed and archived thread link |

## Initial decision on December 13, 2026

- **Performance — prepare.** The [decoder worker](codex://threads/01a26d49-8335-7761-95e7-6ff8234644d9)
  has six merged runtime PRs, #221–226. #220 was tooling. Clean #226
  (`0894e647`) measured 31.200 ms on the M4 Max, with a five-sample range
  of 30.710–33.099 ms. The next checkpoint is 10 ms. The worker owns
  [#227](https://github.com/getworkloop/coworker-protocol/pull/227)
  through its disposition, the #220–227 AWR, release of pinned main and
  confirmation that goal mode is paused. Then rotate before the next
  implementation assignment.
- **Planning — brief archived.** The [first independent review](codex://threads/01a26f84-c79b-7f10-bae3-6bd73ef14738)
  used #226 as its anchor and considered #227 preliminary. Compare it
  with the AWR after the incoming worker forms its own assessment.
- **Tooling — keep.** The [tooling worker](codex://threads/01a26f73-6c57-7532-8f0a-5d44d7af59ea)
  owns [#228](https://github.com/getworkloop/coworker-protocol/pull/228)
  through review, a safe merge window and adoption. Reassess after
  observing its effect on real runs.
- **Strategy — keep.** Record later decisions in the managing chat.
  This dated snapshot is the starting point for the rotation history.
