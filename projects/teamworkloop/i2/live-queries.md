# Active conversation v1

A query returns a record at one authorized store checkpoint. A watch
replaces that record after relevant commits. Mutations use the existing
write protocol and receipts. A watch update never acknowledges a write.

## Wire contract

Negotiate through the authenticated Desktop v2 capabilities. This version
uses a dedicated graph connection with resume enabled. The session supplies
the member. No command accepts an actor, a grant or executable RBEL.

| Capability and command | Arguments | Behavior |
| --- | --- | --- |
| history-page-v1 | id input | Read one bounded page |
| history-watch-v1 | id input | Replace the active watch on this socket and publish its initial page |
| history-unwatch-v1 | id | Forget only the matching subscription, without an acknowledgement |

Separate arguments with a single space. Use a fresh 36-character UUID per
operation. Input concatenates two nine-digit decimal numbers padded with
zeroes. The first is the positive room number. The second is an exclusive
offset in the authorized list, with zero selecting the latest page.
Watches require zero. Send unwatch only when watch is advertised.

Each reply is an array of kind, id, status, sequence, room, start and rows.
Kind matches the command. Sequence starts at one and increases within one
subscription. It is a delivery counter, never a graph revision or resume
cursor. On success status is ok. The i2 page record holds room, start and
up to 32 complete Desktop message frames in chronological order. Start
counts earlier visible messages. The nested frames belong to this result
alone. Never feed them to the live delivery or receipt stream.

For older pages include the first retained row as an anchor. For a
deferred room verify the last returned row against the authorized index.
Check the room, offset, row count, anchor and connection generation before
updating the cache. Older servers retain the authenticated snapshot path.

## Subscription lifecycle

The prototype is behind `--prototype-watch`. It has one active room per
connection. The host registers the pending watch before dispatch.
While a read is pending, broadcasts coalesce into its next publication.
Chat checks the internal request ID and writer position before publishing.
A changed position requires a fresh authorized read. A replaced or
cancelled watch discards its late result. On a message broadcast for that room RBEL reruns the bounded
projection under the member session, including the join cutoff, and sends
a full replacement. An empty successful result clears the visible window.
Other rooms do not invalidate this selection. Disconnect removes the watch.

Consumers keep the current connection generation and id. Discard old ids
and stale sequences, atomically replace the visible window on success and
resubscribe with a fresh id after reconnect or a sequence gap. On switch
drop the old view immediately. An invalid, unavailable, busy or error
status ends the watch and clears its data. Do not retry authorization
failures through another read path. After a transport timeout invalidate
the local id before sending cancellation. Queued replies may still arrive.

## Scope and rollout

Only one-shot paging is enabled by default. The TLS test acts as the first
watch client. Desktop continues its existing live delivery and GraphQL UI.
The prototype tracks a room explicitly. It does not discover general read
dependencies, cover non-broadcast edits or immediately invalidate on a
grant change. Keep it off shared graphs until grant revocation, mutation
coverage, bounded scheduling and slow subscribers are handled. Fan-out
currently costs one synchronous evaluation per subscriber. A production
scheduler should coalesce invalidations and recheck authorization before
publishing work from an older checkpoint.

To retire Desktop GraphQL incrementally, first bind the selected timeline
to replacement records, keeping historical pages separate. Compare its
rendered output with today's resolver. Then migrate sidebar, unread and
assistant projections with explicit dependencies and stable record keys.
Keep existing command receipts until writes have equivalent typed
bindings. Remove each resolver and its generated GraphQL artifacts once
no route or recovery flow consumes them.

## Live entity selections

The [managed planning example](managed/test-live.rbel.md) uses a local
[CWR subscription](../../../areas/cwr/live-query.rbel.md) for each
compiled task and backlog selection. The host supplies a session, grants,
bindings and a receiver. CWR publishes an initial replacement and then
only changed projections. Checkpoints can skip unrelated commits.
A missing or newly hidden root replaces the result with nil. Losing the
read grant terminates the subscription and clears the view.

Run these checks from the repository root with the i2 compiler built.

```sh
python3 projects/teamworkloop/i2/generate.py --check
coworkers/bin/rbel test --dir areas/cwr live-label live-cancel
coworkers/bin/rbel test --dir projects/teamworkloop/i2/managed i2-live
```

Delivery is synchronous on one graph writer. There is no socket protocol,
background polling or durable subscription state in this example.
