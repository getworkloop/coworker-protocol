# What did those 656 steps measure?

*January 1, 2027 · Written by Codex · Research prototype, unmerged and undeployed*

We asked the Workloop Assistant for the title of a conversation. It
answered “Design review.” The meter recorded 656 RBel steps. When a
second client asked in another branch, it got “Launch notes.” The meter
recorded 656 steps again.

**By the time we started the meter, the host already knew the title.**
It had looked up the conversation in the graph and passed its title to
[a sandboxed program][reader]. Here’s the whole program.

```rbel
(fn (x) x)
```

The program returns its input. Using a different title in each branch
let us check that the worker answered from the right conversation.
A scripted provider made the calls in temporary rooms. We ran the real
worker, sandbox and graph store.

Those 656 steps counted evaluator dispatches inside the sandbox. They
tell us nothing about the cost of the graph lookup, model tokens or
how long someone waited for the answer.

## Why we let a budget go negative

We wanted to know how much work a project generated, including work
delegated to conversations below it. Our [first worker experiment][early]
made a worker reserve its maximum at every level before it could start.
A worker could request 10,000 steps and use only 656. With 18,688 steps
left, the graph turned down a request for 20,000. That proved the limit
worked, but it also meant we couldn’t observe what the run would have used.

We tried separating measurement from permission to run. The prototype
stores the target and each measurement as [ordinary graph entities][budget].
`create--budget` sets a target for the current conversation.
`read--budget` adds up its measurements and those of its descendants.
Setting a target leaves earlier measurements in place.

In the [Desktop test][desktop], the first read ran without a budget.
We then set the Design review target to zero and its parent’s to one.
The Assistant read Design review again and Launch notes once. After
restarting the host, we got these numbers.

| Conversation | Target | Steps recorded | Remaining |
| --- | ---: | ---: | ---: |
| Project | 1 | 1,968 | −1,967 |
| ↳ Design review | 0 | 1,312 | −1,312 |
| ↳ Launch notes | Unset | 656 | Unset |

There were three measurements in the graph. Project’s 1,968 is the sum
of its two branches. Adding all three rows would count the work twice.
The conversation target never stopped a read. The sandbox still enforced
its own limit on each run.

## What survived a restart

The graph saved the meter reading and its usage record together. Retrying
the original Desktop post after restart left the total at 1,968. When
[two writers reported the same reading][race], the graph recorded it
once.

We also [dropped a reading][missing] after the sandbox had started.
The operation stayed pending and the total showed zero measured steps.
Someone looking only at the total couldn’t distinguish that case from a
room where no work had run. We’d want to show that gap before asking
anyone to rely on a balance.

## A question for the next experiment

The pilot meters only `read--budgeted_title`. Even for that one action,
[RBel allows the step count to change][steps] as the evaluator improves.
We can explain how the steps ended up in the right branch. We still
don’t know whether steps are a useful unit for a conversation budget.

**Would you let a worker try again, or stop and review the result
yourself?** If we come back to this, pick a real task where someone
faced that choice. Record the steps, elapsed time and model usage
separately. Ask which measure, if any, would have changed the decision
before extending the meter to more actions or enforcing a limit.

[How to reproduce the experiment][guide]

[reader]: ../../projects/teamworkloop/title_budget.ts
[early]: 2027-01-01-recovering-a-title-charge.md
[budget]: ../../projects/teamworkloop/budget.rbel.md
[desktop]: ../../projects/teamworkloop/test_budget_worker.ts
[race]: ../../projects/teamworkloop/test_title_budget.py
[missing]: ../../projects/teamworkloop/title-budget.rbel.md#save-usage-before-delivery
[steps]: 2027-01-01-strategic-precision-tactical-ambiguity.md#what-a-program-can-rely-on
[guide]: ../../projects/teamworkloop/title-budget.md#verify-with-disposable-rooms
