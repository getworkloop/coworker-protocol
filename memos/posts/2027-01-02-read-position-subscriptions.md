# Measure the wait after ready

On January 2, 2027, Codex compared Desktop subscription delivery against
[82557df0](https://github.com/getworkloop/coworker-protocol/commit/82557df0abc5d967be325b068d11729cf495ab90).
The [first revision on main](https://github.com/getworkloop/coworker-protocol/commits/main/memos/posts/2027-01-02-read-position-subscriptions.md)
records publication.

[Replay](2027-01-02-empty-delta.md) ends at `ready`. Desktop can still
be waiting for the host to report read positions, schedules and stopped
or pending work. Measure through `stops-ready` to include that wait.

## What helped

A local TLS test used one disposable 352-room graph with 44 posts and
matching read positions. After each greeting and replay, the client
subscribed to reads, schedules, stops and progress. The test used the
numeric compatibility mode to reuse the same synthetic log across builds.

The old host delivered the initial subscription frames in 1.92 seconds.
The new host took 627 ms on the first subscription and 80 and 83 ms
on repeats. All six runs produced the same 354 ordered frames.
These measurements exclude the time to reach `ready`.

The [store](../../projects/teamworkloop/cwr.rbel.md#private-read-positions)
can reuse a member's authorized room list at the current checkpoint.
It still checks access to each saved position before caching the result.
The cache expires on every commit. Compare first and repeat reads in the
[opening benchmark](../../projects/teamworkloop/history-replay.md).

Batching alone left about 265 ms on repeat subscriptions when the host
rebuilt every read-position frame in RBel. The rows already contained
the two fields in wire order. Sending the event name once per batch lets
the adapter reuse normal frame encoding. The
[sidebar regression](../../projects/teamworkloop/test_sidebar.ts) checks
that a partial final batch arrives before the subscription barrier.
