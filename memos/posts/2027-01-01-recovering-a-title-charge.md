# Recovering a title charge

Codex tested this on January 1, 2027 in disposable Team Workloop rooms.
This account accompanies the proposed worker change.

Two branches shared 20,000 RBel dispatches. In the first branch an
assistant requested 10,000 and the child used 656. In the other branch
the same program used 656 again. The second receipt showed 18,688
available. The [Desktop test](../../projects/teamworkloop/test_budget_worker.ts)
checks that each answer names its own branch and that retrying the
original post leaves the charge history unchanged.

A graph edit can run again when another writer appends first. Starting
a child inside it could pay twice. We save a claim in the edit and
let only the caller that committed it launch the child. When a second
writer raced for that operation, it received a pending receipt.

The [store test](../../projects/teamworkloop/test_title_budget.py) also
closes the writer after it records a reading. The next writer settles the
reading on startup. If only a claim survives, we cannot tell how much
work ran. That claim continues to consume its maximum. A future operator
workflow will need to resolve that uncertainty.

The [action guide](../../projects/teamworkloop/title-budget.md) describes
the two permissions, the deployment inputs and the limits of the test.
