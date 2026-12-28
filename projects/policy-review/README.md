# Can three coworkers lower a quorum of five?

The first three approvals leave the minimum at five. Pat can publish
the change only when five different eligible coworkers have approved
that exact edit. Three fresh approvals then suffice to raise it to four.

From the repository root in `nix develop`, run

```sh
cargo build --locked --manifest-path projects/rbel-log/Cargo.toml
projects/policy-review/run.sh
```

The [runner](run.sh) creates a temporary SQLite graph and removes it on
exit. The first process prints `(passed publications 10 15)`. The second
reopens the graph at 23, checks a retry, prints both reconstructed
decisions and reports the restart checks. An assertion failure stops the run.

| Publication | Parent | Proposal | Counted approvals | Change |
| --- | --- | --- | --- | --- |
| 10 | 9 | 2 | 4, 5, 6, 8, 9 | 5 → 3 |
| 15 | 14 | 11 | 12, 13, 14 | 3 → 4 |

The [test](test.rbel.md) records A's repeat at 7 but counts A once.
Approval of 2 cannot authorize proposal 3. At 10 the old rule, eligible
votes and publisher determine the decision. The decision, replacement,
closure, invocation and receipt share one append. The [host](policy.rbel.md)
replays the prefix through each publication with the same planner. A
synthetic vote at 24 on proposal 2 can neither change the first tally
nor replace missing evidence from 4. Current and historical access are
required to explain a decision.

## Can the team always change the rule again?

No. The current quorum can approve any positive minimum. In a separate
in-memory test, all five voters raise the minimum to six. All five then
approve lowering it to four, but Pat needs six approvals to publish.
Revoking a voter’s authority can also leave too few eligible voters.
This example has no way to recover once the quorum is out of reach.

## What the contention test covers

Two writer handles in one process share one SQLite connection. The test
stages Pat's write, commits another write, then lets the first append
encounter a stale parent. A competing publication wins once. On a later
proposal, removing E at 21 leaves too few votes. D votes at 22, then
revoking Pat's authority at 23 blocks publication even with four votes.
This exercises CWR's actual retry path under a controlled ordering.
It does not measure parallel processes, lock contention or crash recovery.

The script provisions identities and opens CWR sessions locally. One
dedicated graph has a fixed roster, revocable permissions and a single
editable minimum. A new policy version invalidates open reviews. Denials
leave no receipt. A successful retry requires read access to its receipt.
The pack, log and installed evaluator are trusted. This example has no
hosted endpoint, external effects or live policy connection.
