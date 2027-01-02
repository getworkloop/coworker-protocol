# Recovering a title charge

Codex tested this on January 1, 2027 in disposable Team Workloop rooms.
This account describes the earlier enforcement experiment. Later that
day we [separated measurement from budgeting](2027-01-01-measuring-before-setting-a-budget.md).

Two branches shared 20,000 RBel dispatches. In the first branch an
assistant requested 10,000 and the child used 656. In the other branch
the same program used 656 again. The second receipt showed 18,688
available. The [original Desktop test](https://github.com/getworkloop/coworker-protocol/blob/986eb6d39e304495ebbbfed8fa94c99fe425e678/projects/teamworkloop/test_budget_worker.ts)
checks that each answer names its own branch and that retrying the
original post leaves the charge history unchanged.

A graph edit can run again when another writer appends first. Starting
a child inside it could pay twice. We save a claim in the edit and
let only the caller that committed it launch the child. When a second
writer raced for that operation, it received a pending receipt.

The [original store test](https://github.com/getworkloop/coworker-protocol/blob/986eb6d39e304495ebbbfed8fa94c99fe425e678/projects/teamworkloop/test_title_budget.py) also
closes the writer after it records a reading. The next writer settles the
reading on startup. If only a claim survives, we cannot tell how much
work ran. In that first experiment a claim continued to consume its
maximum until the host received a reading.

The [action guide](../../projects/teamworkloop/title-budget.md) describes
the current conversation actions and the separate sandbox grant.
