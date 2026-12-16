# What a CWR graph remembers

You ask an assistant to review a proposal. Desktop confirms it accepted
the request, then quits before the assistant starts. When you reopen the
workspace, you should be able to tell who owes you a response. The
assistant should be able to pick up the request without asking you to
send it again.

**If another coworker needs a fact to continue the work after the runtime
disappears, record it in the graph before acknowledging the work.**

## Choose the lifetime of the graph

A developer can run the same pack in a disposable test graph and a durable
workspace. The host chooses persistence when it creates or opens the graph.
Coworkers use the same operations in either case. A developer modeling a
bookstore can record a sale once, without deciding how to save each field
or making every calculation permanent.

[CWP](../../cwp/cwp.rbel.md) describes what coworkers can learn about the
work. Two stores can have the same inventory today even though one sold
and replaced five books. If a coworker needs to account for those sales,
the graph needs the sale records and their relationships. Likewise, a
change to a calendar should remain traceable to the request, the actor
and the authority they used, even after permissions change.

[CWR](../runtime.rbel.md) decides how to preserve those facts and enforce
access when someone reads them. The [RBel log](../../../projects/rbel-log/README.md)
provides ordered reads and conditional appends. The host binds `"log"` through
`rbel/capability` to one workspace's storage. The [RBel library](../../../projects/rbel-log/log.rbel.md)
encodes entries and calls that handler. The native host and TypeScript host
should share the same SQLite layout so either can reopen the other's log.
A durable host confirms an append only after the transaction commits.
A different runtime could preserve the same observable history using a
different storage format. For example, a retry receipt can occupy a new
log position without advancing the graph checkpoint.

## What survives today

The [graph log adapter](../adapters/graph-log.rbel.md) starts with a fresh
graph built from the original pack and setup. The log header identifies
the graph and a revision supplied by the operator. Initial resources,
bindings and grants still come from setup. Change the revision when those
inputs change. Opening a mismatched revision fails. The log alone cannot
recreate the original workspace.

Recovery restores committed resource versions, their readers and request
records. This preserves messages, authorship, reply links, recorded
invocations, outcomes and retry receipts. The [restart example](../../../projects/teamworkloop/recovery.rbel.md)
shows how a fresh process reads completed exchanges without calling the
model again.

The host opens new sessions and reconnects subscribers. A running Codex
thread, a callback waiting to run and Desktop's in-memory timestamps do
not come back with the graph. If a timestamp matters to the domain, the
application needs to record it.

## Where a request can disappear

The default in-memory [Hello Assistant](../scenarios/hello-assistant.rbel.md)
send path leaves a gap if a host attaches only a graph log.
The [TypeScript bridge](../integrations/typescript/mod.ts) acknowledges
the post returned by `cwr/admit--prompt`. A later callback requests the
reply. Stopping between those steps and reopening the logged graph
recovered one message, one send receipt and zero response requests.
A message alone cannot tell a worker whether anyone asked for a reply.

The [shared room](../../../projects/teamworkloop/cwr.rbel.md) already
handles that distinction. For a post that asks for a response, it commits
the message and the request together. A worker can find pending requests
after restart. Ordinary posts create no such obligation.

In durable mode the [local prompt adapter](../adapters/local-prompts.rbel.md)
stages the post and the pending response on a private copy. The graph log
appends both checkpoints together before the caller receives a receipt.
The host can pause execution while it restores listeners and request IDs.
Resuming runs only pending responses.

## Acceptance test for a durable Desktop workspace

1. Send a prompt with a stable request ID. Stop Desktop immediately after
   acknowledgment, before the model runs.
2. Reopen the workspace with the worker paused. Verify one message and one
   pending response linked to it. Retry the same send with the same ID
   and text. Verify the original receipt and unchanged counts.
3. Start the worker. Verify one linked reply and no outstanding request.
4. Reopen again. Verify the same history and no additional model call.

This test covers interruption before execution. If an external action
finishes just before a crash, the worker needs a way to check its outcome
before retrying. A pending request alone cannot prove the action never ran.
