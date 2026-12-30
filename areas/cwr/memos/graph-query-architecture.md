# From CWP types to indexed graph reads

**Proposed architecture, with an executable first slice.** A sidebar needs
the latest readable message in each conversation. Fetching each conversation,
checking its readers, then searching the same history for every parent and
post repeats work proportional to the number of results. We want to
describe that traversal once and let CWR choose how to answer it.

## Where each decision belongs

| Layer | Owns | Example |
| --- | --- | --- |
| CWP | Identity, type revisions, relationship semantics and visibility contracts | A message belongs to one conversation. |
| CWR | Physical storage, commit and recovery, checkpoint reads, enforcement, derived indexes and query planning | Find visible messages in conversation order. |
| RBel | General computation, execution planning, collections, scheduling and I/O primitives | Use a map for repeated key probes or yield between batches. |
| i2 | Compile a client selection to a declarative RBel query and a result shape | Select the latest post and unread metadata together. |

CWP should be useful to two hosts that choose different storage layouts.
A relationship declaration supplies direction, endpoint types, order and
cardinality. CWR can derive candidate indexes from these facts. It decides
which ones to build, persist or discard based on actual reads and write
costs. A physical index choice never changes the meaning of a query.

## Storage and recovery

Keep [committed facts](graph-persistence.md) authoritative. The current
graph log can continue using its SQLite adapter. The graph query interface
uses RBel values and requires no SQL translation. CWR owns the format and
can replace the adapter independently of clients.

For a durable index, publish a new root only when all changes in a commit
are covered. Identify it by graph identity, schema revisions, index format
and covered checkpoint. Track the replay position separately because one
log entry can contain several checkpoints. On recovery, discard incompatible
roots and replay missing commits before serving reads. A reader must either
see one complete snapshot, use the reference traversal at that snapshot,
or retry. A partial update must never mix an old membership with a new post.

Initially a full rebuild is fine for a reference implementation. Large
graphs will need incremental updates and storage-backed pages so a reader
can seek directly to a range without loading the entire history. Durable
indexes must receive the same access protection as the records they cover.

## First slice on existing records

The [discussion definitions](../../cwp/discussion.rbel.md) describe the two
existing resource kinds and one ordered relationship. The
[index module](../entity-index.rbel.md) builds a current, session-scoped
view from CWR's newest-first rows. There is no log migration or change to
writes. Legacy records use the explicit revision-one interpretation in the
module. Future writers should pin type revisions in the records themselves.

A caller with a CWR session can load the module from the repository root
and run a traversal like this inside trusted RBel code.

```lisp
(require "~@/areas/cwr/entity-index.rbel.md")
(let view (cwr/open--discussion-index session (cwr/get--session-grants session))
  (let messages (view 'outgoing '(demo conversation 0))
    (when messages (view 'read (first messages)))))
```

The view uses a decimal tree for each declared kind. A node for ID 1
can also hold the path to ID 10. One pass selects the newest version of
each key at the current checkpoint. A second pass joins the endpoints.
The ordered adjacency list preserves the first occurrence of each
consistent link. A reverse slot records its parent. A key lookup follows
the digits of the ID, and traversing an adjacency list costs work
proportional to the returned links. Building the view still visits the
history and the selected forward lists, so share it across a query.

The view requires a read grant and tests the selected version's audience.
A denied latest version hides the key. Falling back to a readable older
version would disclose revoked data. A link is visible only if both
endpoints are visible and both fields agree. Independent relationship
permissions would require a third check. Projected data omits raw link
fields. Queries for other recipients need their own authorization.

The view expires on graph state or configuration replacement. Open a new
view after a commit. This prototype assumes CWR's commit discipline and
trusted callers that treat returned values as immutable. It provides no
historical reads or client-transferable handles. TeamWorkloop's join
cutoffs, branch metadata and announcement checks remain application rules.
The existing Desktop query stays in place.

## Next vertical slices

1. Compare the indexed traversal to ordinary CWR reads across checkpoint
   replay and permission changes. Measure build and probe costs separately
   on the frozen graph before choosing a longer-lived representation.
2. Derive shared identity and ordered relationship indexes at commit time.
   Keep visibility checks tied to the requesting session. For historical
   reads, enforce both current and historical access as in
   [reference resolution](../refs.rbel.md).
3. Lower an i2 selection into typed RBel operations for traversal, filters,
   ordering, limits and projection. CWR can choose a keyed join or a scan.
   RBel can optimize the chosen operations without knowing domain names.
   An explain report should include selected indexes, rows examined,
   fallback reasons and timing without private field values.
4. Record dependencies for live queries. A message append can invalidate
   one conversation's summary. A membership change must also invalidate
   affected subscriptions and cached results before another delivery.

Use the [native sidebar experiment](https://github.com/getworkloop/coworker-protocol/pull/842)
as a performance reference. The acceptance test for replacing it is equal
ordered results and authorization behavior on the same snapshot, competitive
cold time to ready, and no conversation-specific logic in Rust.
