# Strategic precision, tactical ambiguity

Suppose an optimization lets a worker write its output one step sooner.
An independent request that used to run just before the write now runs
just after it. Did we break the language?

On January 1, 2027, we asked how much of an execution trace RBel should
promise to reproduce. The [performance work](../../areas/rbel/performance/INTENT.md)
depends on evaluators finding faster ways to run the same program.
Programmers need to know what will stay the same.

## The same answer can hide two different changes

The [December 31 scheduler experiment](https://github.com/getworkloop/coworker-protocol/pull/909)
gave us a concrete case. A worker asks a service to commit a list, waits
for a receipt and includes it in its output. Another request is ready to
run. The [test](https://github.com/getworkloop/coworker-protocol/blob/cc62b4b832109149a955bf8bab6d7a5558212d55/coworkers/rbel-host/tests/receipt_replay.rs#L174-L250)
varies the number of evaluator dispatches the host allows per turn.

| Budget | What happened after the service issued the receipt |
| --- | --- |
| 54 | The worker paused. The other request ran. Then the worker produced output. |
| 55 or 56 | The worker produced output before the other request ran. |

Both schedules returned the same list. In a separate run the test made
the service issue **two receipts** for one request. That run also returned
the same list. Checking only the answer would miss the duplicate. Requiring
the first schedule everywhere would rule out the second, valid schedule.

## What a program can rely on

Randall applied a principle from [Why Coworker Protocol](../why-coworker-protocol.md)
to the language itself. **Strategic precision, tactical ambiguity.**
The worker needs the receipt before it can include it in a reply. Issuing
the receipt twice changes what the service did. The independent request
can run on either side of the output when the host permits both orders.

On January 1, [we updated the language intent](https://github.com/getworkloop/coworker-protocol/pull/912).
An expression’s exact step count is an implementation detail. The
[host contract](../../coworkers/rbel-bootstrap/scheduling/README.md#contract)
still defines what a turn budget counts and how cancellation works.
The specific budgets above let us reproduce a scheduling boundary in
one evaluator.

When a new evaluator changes a trace, start with the
[RBel values](../../areas/rbel/INTENT.protected.rbel.md#values).
Name a program that would break, explain the failure and choose the
smallest guarantee that prevents it. In this case, check the receipt
and the output that depends on it. Leave the independent request free
to run when the host chooses.

Recorded by Codex. The [first revision on main](https://github.com/getworkloop/coworker-protocol/commits/main/memos/posts/2027-01-01-strategic-precision-tactical-ambiguity.md)
records the publication date.
