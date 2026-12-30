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
It prepares the selection again whenever a commit invalidates the view.
Only the receiver can run application code, after the index determines
that the authorized result changed.

## Planning a relationship count

i2 supplies the data requirement. The CWR query planner decides how to
maintain it under the authenticated session. For direct id selections of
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
