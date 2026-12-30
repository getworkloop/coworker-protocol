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
