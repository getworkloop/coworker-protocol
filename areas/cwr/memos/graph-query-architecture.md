# Graph queries let applications follow links between records a reader
can access. [CWR](../entity-index.rbel.md) compiles the same versioned
[CWP declarations](../../cwp/entity.rbel.md#entity-schemas) for types
installed by packs and types defined directly in a graph. Applications
supply the names. Each graph owns its own definitions, data and indexes.

The [conversation example](../../../projects/cwp-launch/examples/conversations/index.rbel.md)
loads a schema at initialization. The independent [planning pack](../../../projects/cwp-launch/examples/projects/pack.rbel.md)
declares a different pair of types and a backlog relationship. Graphs
without the pack can define their own types using the same CWP format.

## What connects a post to its conversation?

The Coworker Protocol (CWP) defines the meaning of the records. A message
has an author and text. It belongs to one conversation, which lists its
messages in posting order.

Dan posts “Meet at noon” in the planning conversation. Lee can follow
the same link in either direction.

| Lee starts with | Question | Stored field |
| --- | --- | --- |
| Planning conversation | Which messages belong here, and in what order? | `message_refs` |
| Notification for message 1 | Where was this posted? | `conversation_ref` |

The [conversation and message definitions](../../cwp/entities/conversation.rbel.md) give these fields
a shared meaning. They describe existing records using revision `20270101` of each
type. Future writers could save the exact type revision with each record,
so later changes to the definition leave old messages interpretable.

The Coworker Runtime (CWR) decides how to store and retrieve those records.
A small host could follow the lists directly. A larger host could maintain
an ordered index. Both hosts owe Lee the same answer.

## How does Lee open the notification?

CWR checks Lee's read grant and opens a view at one **checkpoint**, the
graph position that all reads in this query share. The view shares the checkpoint’s tree
for each type with other readers. Integer keys follow decimal digits. UUIDv7 keys follow four
digits from the random tail and then the entire UUID. This keeps
the path short while distinguishing IDs with a common timestamp.
Message 1 and conversation 1 occupy separate trees. The
[benchmark](conversation-index-benchmark.md) compares the two key
formats for the same graph and queries.

Each identity entry contains the newest committed row and its audience.
CWR checks the audience on each lookup. An older version never supplies
a fallback when Lee loses access. CWR checks both endpoints and both
directions before returning a link. A relationship with its own
audience would require a separate check.

The [notification example](../../../projects/cwp-launch/examples/conversations/index.rbel.md#from-a-notification-to-the-conversation)
shows the three calls for a reader with access. The [access checks](../test-conversation-index.rbel.md#lee-loses-access)
show how the answer changes for Lee and Sam when only Sam retains access.

## What happens when Dan posts again?

A post changes the source and target rows in one commit. CWR copies
the paths for their identities and one branch of the membership tree.
Prepending the latest link shares the older list. A view at this
checkpoint can stop after 32 visible children. Hidden or inconsistent
links can force it to examine more candidates.

The log writer receives the changed rows before CWR publishes the new
state. A rejected append leaves the previous state usable. A successful
commit expires earlier views. Each new view rechecks its grants.

The [second post example](../test-conversation-index.rbel.md#a-second-post-changes-the-checkpoint)
shows why the checkpoint matters. The conversation now lists two posts.
The first post still has its original version.

## What survives a restart?

The log stores graph-local declarations, records, ordered link changes
and receipts. Start from the same pack and revision. Recovery applies
the committed rows in order. A new schema can add a relationship over
existing records, so registration rebuilds the affected graph’s indexes.
Ordinary commits and reader refreshes process just the new prefix.
Full resource reads still expand entire ordered lists. Historical reads
can search history. Use the indexed page operation for recent items.

Logs written with complete lists still load. Earlier runtimes cannot
interpret the new append markers. Keep older readers off upgraded logs.

A future host could persist index pages to avoid loading the full graph
into memory. Each saved index would identify the graph, type revisions,
index format and checkpoint it covers. The host also needs the replay
position because a single log entry can contain multiple checkpoints.

On restart CWR would discard incompatible indexes and replay missing
commits before serving a snapshot. If recovery is incomplete, it can
use the original traversal at that checkpoint or ask the caller to retry.
Stored indexes need the same protection as the records they describe.

## How could the sidebar use this?

Lee needs the latest readable message in each conversation. Here is
how that request would move through the proposed system.

| Layer | Decision |
| --- | --- |
| CWP | Which types, relationships and access rules describe conversations and messages? |
| Isograph (i2) | Which fields and relationships does the client select? The compiler expresses them as a declarative RBel query. |
| CWR query planner | Is it cheaper to follow each ordered list or look up the requested keys together? Which indexes cover this checkpoint? |
| RBel execution planner and scheduler | How can general collection operations run efficiently and yield to other work? |

CWR enforces access whichever plan it chooses. TeamWorkloop supplies
application rules such as when Lee joined and which branch announcements
to display. The current Desktop query remains unchanged.

The next experiment should measure index construction and lookup
separately on the frozen graph. The [native sidebar experiment](https://github.com/getworkloop/coworker-protocol/pull/842)
provides a timing target. A replacement should preserve the ordered
results and access checks, achieve comparable cold time to ready and
keep conversation-specific logic in RBel. An explain report could show
which indexes the planner chose, how many rows it examined, where it
spent time and why it fell back, without logging private field values.

For live updates, the planner could remember which records each result
depends on. Dan's next message would change one conversation's summary.
A change to Lee's access would also invalidate affected subscriptions
and cached results before the next delivery. Historical queries would
need both current and historical access, as in
[reference resolution](../refs.rbel.md#resolve-a-relative-ref).
