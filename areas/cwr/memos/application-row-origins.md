# Published entities and legacy application records

A pack can publish `~conversation`, `~message`, `~reaction`, `~grade`,
`~response`, `~post` and the other application names used by Desktop.
Only `entity-schema`, `entity-invocation`, `entity-outcome`, `issued-grant`,
`invocation` and `outcome` remain reserved for graph control records.

## How a read chooses a record

A request for `(demo message 1)` may identify two records in one graph.
The graph log already records their origin.

| Record | Stored form | How to read it |
| --- | --- | --- |
| Pack entity | Four resource fields followed by a publication pin and optional revision address | Use the entity index, a query, or the ordinary session resource reader. Historical reads require current access too. |
| Legacy application record | Four resource fields | The adapter selects these rows. Use `(cwr/read--adapter-resource session ref grants)` for a legacy receipt when the graph also publishes that kind. |
| Original indexed discussion | Pinned to the [discussion types](../../cwp/entities/conversation.rbel.md) | The existing conversation operations own the writes. Generic readers can still use the original index. |

The two readers never fall back to each other when a shared reference is
absent or hidden. Registration rebuilds the entity index without incorporating
legacy rows. New adapter operations preserve the old log layout and receipt
keys. Replay keeps opaque retry markers in history and indexes keyed sends.

The [adapter](../legacy-conversations.rbel.md) recognizes the original
discussion types by logical identity across revisions. The write boundary
also checks a mutation's parent before appending a link. Application scans
for pending responses and grades ignore pack projections, even when a
writer supplies identical fields and checkpoint numbers.

Desktop prompts, history and receipts use adapter reads. The local provider
only accepts a pending application response from its caller. The
`application-dispatch` test registers a pack response at the same reference
before queueing the application response. Only the latter runs the handler.

Grades and configured reviews use the application subject and its exact
version. Pinned subjects, including original indexed discussion subjects,
cannot be graded until grades can follow their visibility policies. An
old grade on a pinned subject is unavailable after replay, even if an
application record later occupies the same reference.

## Migration limits

One graph still binds one indexed logical identity to each kind. A graph
that already indexes the original discussion publications cannot install a
second indexed definition under the same name. It needs a deliberate
migration of pins, links and receipts. The mixed-graph case above applies
to existing four-field application rows. Keep an existing graph's initial
schema and revision header intact when reopening it. Register new types
at a checkpoint. No automatic conversion of Desktop rooms, agents or jobs
is performed.

Legacy session calls, Desktop wire references and provider modes remain
available. The adapter still loads with the runtime. The Desktop host
continues to operate its original application graph. Its directory
writer now uses CWR checkpoints to preserve published entity indexes
when the graph has them. The [room checkpoint test](../../../projects/teamworkloop/entity-room.rbel.md)
checks a private entity alongside a message and a read position.
Installing a pack, changing an existing schema and exposing new Desktop
operations remain separate choices. See [why the first post failed](../../../memos/posts/2027-01-01-a-room-checkpoint-with-an-entity.md).

## Reproduce the checks

Run the following from the repository root with the repository toolchain.

```sh
export RBEL_BUILD_MODE=planner
coworkers/bin/rbel test --dir areas/cwr
coworkers/bin/rbel test --dir resources/packs/workloop
coworkers/bin/rbel areas/cwp/text-adventuring/invocation-pocket-monster.rbel.md
cargo build --locked --manifest-path projects/rbel-log/Cargo.toml \
  --target-dir projects/rbel-log/target --config 'profile.dev.package.rbel-host.opt-level=3'
deno run -A projects/teamworkloop/io.ts test_chat
deno run -A projects/teamworkloop/io.ts test_assistant
deno run -A projects/teamworkloop/io.ts test_recovery
```

The [origin test](../test-entity-index.rbel.md#application-and-published-records-at-the-same-address)
uses a log captured from `ebb36722`. It publishes all 18 application names,
collides with existing and future application rows, checks pending work and
review scores, then reopens the mixed log and retries the original send.
The [Desktop recovery fixture](../../../projects/teamworkloop/recovery.rbel.md)
also exercises stale writes, duplicate reactions and access after restart.

## Verification record

The runtime stack through `889381b7` is based on `dd04aa70`. The CWR,
bootstrap and Desktop code matches the standalone verification checkout
through `94e62e8a` byte for byte.

| Check | Result |
| --- | --- |
| CWR planner suite | 29 passed, including registration, origin, historical access, live updates and replay |
| Workloop pack at the stacked base | 3 passed, including published names, capability derivation and indexed roles |
| Startup image cache and generated files | 5 Python tests passed and `bin/codegen --check` passed |
| Desktop chat and recovery | Passed reconnect, actor isolation, stale writes, incremental readers, pending replies and invited coworker upgrade |
| Desktop assistant on the namespace change | Passed offline completion, reply links, restart and both membership upgrades |
| Software response walkthrough | Completed after binding the adapter to `cwr/run--invocation` |
| TeamWorkloop `two-rooms` | Passed in 523.6 seconds on the namespace change `7cb0e838` with Workloop `cb4d4bb3` and TeamWorkloop `d688a264d` |

The two-room run kept Dan's session open, cleared the revoked live view,
denied reads and sends, continued delivering the other room and the peer's
view, then restored access after a new grant. The pack implementation
thread separately verified historical version denial on the original
handoff. The later changes cover the software dice example and replay of
opaque retry markers. No production graph was migrated.
