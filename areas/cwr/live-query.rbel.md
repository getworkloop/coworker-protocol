# Live entity queries

Call `(cwr/subscribe--entity-query session grants query bindings receive)`
with a [query value](entity-query.rbel.md) and a trusted local receiver.
The receiver gets `(status checkpoint result)` as three arguments.
Replace the whole view on `ok`, including an empty result. Clear it and
stop on `unavailable`. Call the returned function to cancel. Invalid
initial requests raise the same error as a one-shot query.

This API watches the local checkpoint writer, including a graph opened
with `graph-log/open`. Subscriptions live in memory. Reopen them after
recovery. Staged drafts and external log refreshes use separate state
replacement paths outside this API.

```rbel code
(namespace cwr)
(require "entity-query.rbel.md")
```

The [index](entity-index.rbel.md#decide-which-queries-to-run) keeps
the references it consulted private, including hidden candidates.
It reuses the checked selection while the reader, configuration and schema stay fixed across consecutive commits.
Only the receiver can run application code, after the index determines
that the authorized result changed.

## Read a committed relationship count

Set `CWR_AUTHORIZED_AGGREGATES=1` before installing a schema to enable
the [commit-time plan](entity-aggregate.rbel.md). The planner recognizes
direct filtered counts on unprotected owners with a published inverse
and a local predicate. A compact scalar row and a per-reader total live
in the same kind tree as the owner. The writer updates both before
publishing a checkpoint, even without a subscriber. A live query watches
the owner and the exact actor-specific summary, including hidden inputs.
An identity read can return the authorized count without decoding the
owner's membership list or visiting children.

The graph still checks the session grant for every operation, owner
visibility on projection and current actor binding before reuse. The
subscription registers before its first read on the serialized writer.
Any intervening commit seen by a newly opened view supplies the new
root. A view held across a commit expires. The existing worker callback
checks that its state and configuration still match the writer before
delivery. Historical checkpoints use the evaluator to enforce current
access. Keep detached prior roots private to storage.

Nested counts, unavailable summaries, mismatched pins and duplicate
membership fall back to ordinary evaluation. A proven hidden input
omits the count immediately. A visible false predicate contributes
zero. See the [matched measurements](../../experiments/authorized-counts/README.md)
for writer costs and the coverage of the fresh-worker experiment.

## Maintain a relationship count per subscription

i2 supplies the data requirement. The CWR query planner decides how to
maintain it under the authenticated session. Without a usable committed
summary, for direct id selections of
integer fields, the [count plan](entity-count.rbel.md) can replace a
complete collection scan with a lookup per committed key. A checked
`(count (filter relationship predicate))` needs a complete, visible,
distinct membership and a row-local contribution. Each subscription
owns its own index. No cached value becomes an entity field.

At registration the evaluator records the full dependency set. It
replaces member dependencies with the contribution index only on success.
An unchanged owner and an uninterrupted sequence of writer checkpoints
prove membership for subsequent deltas. A changed child goes through the
ordinary endpoint, backlink, column and predicate checks. Any denied
dependency suppresses the complete count. Ordinary dependencies remain
active on the scan path, so restoring access can produce a new result.

The writer commits before running this plan. It checks the grant on
every commit, including unrelated writes. A parent write, new reader,
different configuration or schema, or a gap in observed state forces a
fresh projection. Revoking the grant ends the subscription. Restoring
that grant requires a new subscription. One-shot queries and historical
reads use the ordinary evaluator.

The RBel execution planner can optimize the language operations in
either data plan. It has no graph-specific rule here. The CWR writer
keeps delivery serial. No scheduler or VM change is required.


## Reuse and delivery

Outside the specialized count plan, a subscription retains one generation
of authorized reads in traversal order. Each read tracks the complete row
(including audience, fields and roles) and any references visited while
deriving columns. Any write to a tracked row invalidates that read.
Membership, order, inverse checks and hidden link candidates are evaluated
again whenever the query runs. Filter postings keep their existing token
watches. The cache never serves a public index or historical read.

Pass a final `t` to `subscribe--entity-query` to opt into patches for
identity queries. The first event is a snapshot. A `patch` carries
`(last-delivered-checkpoint edits)`. Each edit replaces a field
`(name nil value)` or an entire visible list item `(name zero-based-index row)`.
Apply the batch atomically. An omitted field in a replacement row disappears.
An explicit nil stays present. A change in root keys, collection length or
writer continuity sends a snapshot on the next changed result. Clear on
`unavailable`. On a missing base, discard local state and resubscribe.
This helper consumes trusted in-process events and returns a new
`(checkpoint value)` pair. Keep it private to that subscription.

```rbel code
(define-function apply--query-event (prior status at payload)
  (if (= status 'ok) (list at payload)
      (= status 'unavailable) nil
      (and (= status 'patch) prior (= (first prior) (first payload)))
      (let value (second prior)
        (each (name position replacement) (second payload)
          (let next (if position
                        (let index -1
                          (map (record/get value name)
                            (function (row)
                              (set index (+ index 1))
                              (if (= index position) replacement row))))
                        replacement)
            (set value (map value (function (field)
              (if (= name (first field)) (list name next) field))))))
        (list at value))
      (error 'missing-query-base)))
(export apply--query-event)
```

## Opt-in CLI snapshot delivery

For a trusted native CLI program, set `RBEL_SNAPSHOT_WORKERS` to a
positive integer and give the writer a completion loop. Registration
still delivers synchronously. After a commit, call
`(cwr/pump--read 'poll)` to handle one ready result, or
`(cwr/pump--read 'wait)` to wait for one pending read. Either returns
nil when there is nothing to handle. `(cwr/drain--reads)` waits for all
pending reads in this evaluator. With workers off, these calls are no-ops.
Use the default synchronous mode for existing callers and every-commit
event consumers.

This mode publishes full replacement views. A later commit cancels a
slot's outstanding read and supersedes its undelivered checkpoint. To
observe every intermediate view, drain between commits. The writer runs
receivers one at a time in completion order. Keep receivers short.
Nested writes during a receiver remain invalid. Cancellation removes
the receiver immediately. An unavailable worker or failed authorization
clears the subscription. Unsupported snapshots and excess admission fall
back to the writer's synchronous path.

Visibility depends on the session, grants, configuration and committed
state. Each independent reader runs the full authorized query. The writer
checks the slot, state identity, configuration identity, actor, instance
and operation grant before calling the receiver. This assumes immutable
committed rows and configuration, with changes made by replacement
through the writer. Arbitrary in-place mutation, other authorities outside
the graph, external log replacement and untrusted callbacks are outside
this experiment. A grant change without a commit does not itself schedule
a new read. The test covers grant withdrawal between dispatch and emission.

The [native scheduler](../../coworkers/rbel-bootstrap/scheduling/snapshot.rs)
shares a serialized evaluator image across the batch. It copies all
reachable globals, including other sessions, into trusted child processes.
This isolates evaluator mutation and allows cyclic heaps to be reclaimed
on exit. It is not a security sandbox. Use only trusted, read-only thunks
without external effects, additional module loads or host resources.
The writer retains callback functions. The child returns plain projection
data and never invokes a receiver. A supervisor runs up to eight children,
with at most 32 unfinished jobs per evaluator, a 60 second timeout per
running child and a 64 MiB ceiling per encoded image or response.
The queue includes cancelled jobs until the writer pumps their replies.
The limits do not cap scratch memory during encoding or evaluation.

### Shared roots in the local CLI

To use the [persistent readers](../../coworkers/rbel-bootstrap/scheduling/shared.rs)
set `RBEL_SNAPSHOT_SHARED=1` with one to eight snapshot workers. Run from
the repository root. Call `(cwr/start--readers graph)` once after initial
subscriptions and before the first live write. Use one trusted graph per
CLI. The same pump, cancellation and full-view replacement rules apply.
With shared mode disabled this setup call does nothing.

The writer stores the base once, then appends row and request prefixes
and any replacement configuration under consecutive versions in the
[RBel tree](../../experiments/block-tree/tree.rbel.md). Each slot keeps
its own registration key. Each [reader](shared-reader.rbel.md) owns a
private evaluator and index, reads the base at startup and replays missing
commits from the requested immutable root. Reader threads share the block
arena and cannot append to it. They can read the whole graph. Only use
trusted query code. A thread can service multiple slots in FIFO order.

The arena and worker replicas live until host teardown. History, old
roots, registrations and cached data are retained. Use bounded experiments.
Cancellation suppresses delivery and skips queued work. Running computations
may finish privately. Native evaluation checks a cooperative deadline,
which cannot interrupt blocked native calls. A panic or timeout disables
that lane.
