# Create a local Playground

Use a trusted Linux or macOS account with a private directory outside
the checkout and all shared workspaces. Use synthetic data. You need
Deno 2.9+, OpenSSL and the [TeamWorkloop RBel log host](../../../projects/teamworkloop/README.md#start-the-host)
at `projects/rbel-log/target/debug/rbel-log`. Leave TeamWorkloop graph
environment variables unset. Run from the repository root.

```sh
private=$(mktemp -d /tmp/playground.XXXXXXXX)
deno run -A areas/cwr/graph-server/playground.ts "$private" 24100
```

The [single-user example](playground.ts) runs create and list, prints the
catalog and waits for Enter. It writes the local operator's invitation
to `$private/Playground.invite`. Keep that file private. It grants access
as the room's first member. Use the same command with the same directory
and port to reopen the room. Run on an isolated machine with a free
loopback port. Stop with Enter before removing the disposable directory.

To create a directory and two independently owned divisions, see
[Create Coworker Labs](organizations.md).

## What the host must supply

[GraphServer](server.ts) takes a trusted session and a separate request.
Bind the session to the authenticated principal, current grant lookup
and private reply channel. Never accept these fields from a client.
The example grants create and list to the OS user who owns the directory.
It has no network listener for management requests.

```ts
await server.invoke(session, {
  action: "@graph_server--create--graph", requestId: "first", name: "Playground",
});
await server.invoke(session, {
  action: "@graph_server--list--graphs", requestId: "catalog",
});
```

Each operation requires its own grant. [The executable pack](pack.rbel.md)
opens a request-scoped CWR graph, requests the action, receives admitted
work as graph_server and submits its outcome. List returns only the
principal's registered graphs. Both calls return arrays of name and ID
pairs. Create also calls the session's private delivery function with the
invitation bytes. List never delivers an invitation. A delivery failure
leaves a registered graph. Retry the same create with the same principal
and request ID to receive the same invitation. A fresh key creates a
separate Playground.

The SQLite registry reserves a room directory and port before the
[TeamWorkloop launcher](../../../projects/teamworkloop/graph_manager.ts)
starts a separate chat process. The ID comes from the room's UUID pin.
On restart call `restore()` to launch rooms that were left running. Retry an incomplete
start with the original key after fixing the cause. List includes registered rooms
even if their hosts exit. Preserve the entire private root together, including
the registry, SQLite stores, certificates and invitations. The local lock
allows one manager. Close it with `await server.close()`.

## Stop and restart one graph

Use the ID returned by create or list. The session must own that graph
and hold the grant for the requested operation. A missing graph and a
graph owned by someone else both return `Denied`.

```ts
await server.invoke(session, {
  action: "@graph_server--stop--graph", graphRef: id, requestId: "pause-1",
});
await server.invoke(session, {
  action: "@graph_server--start--graph", graphRef: id, requestId: "resume-1",
});
```

Each call returns the selected name and ID in a one-element array.
Use a new request ID for a new operation. A retry of a completed request
for the same graph and action returns the receipt without repeating the
change. An explicit stop survives manager restart and create retries.
Start reuses the original port, room, identity, history and invitation.

Stop waits for the local chat host to exit. Finish posting before you stop.
It does not drain in-flight work. The registry records completed changes
after process control succeeds. If interrupted between those steps, retry
the command before issuing a different one. Keep the manager and hosts
in one supervised process group for crash recovery.

## Move a stopped Playground to a clean root

Use disposable graphs and trusted operators only. Both actions return the
same name and ID as stop. Neither delivers credentials or accepts a path.
Snapshot needs the owning principal and its own grant. Restore needs the
same authenticated principal on the destination and a separate restore grant.
The host must supply current grants there. Keep the principal namespace
consistent across hosts.

1. Drain work, stop all workspace writers and disable automatic restart
   and incoming start requests on the source. Use a fresh stop request ID.
   Check that the source listener is down. Snapshot requires the recorded
   stop and takes the same local `host.lock` as the room process.
2. Snapshot and shut down the source manager in this single-graph example.
   On a shared manager, keep the selected graph fenced independently.
   Use a fresh backup key of 1–100 ASCII letters, digits, underscores or
   hyphens. The same key selects the backup on restore.

   ```ts
   await source.invoke(session, {
     action: "@graph_server--stop--graph", graphRef: id, requestId: "stop-42",
   });
   const backup = { graphRef: id, requestId: "move-42" };
   await source.invoke(session, { ...backup, action: "@graph_server--snapshot--graph" });
   await source.close();
   ```

3. Transfer only `backup-<UUID>-move-42/` from the private source root
   to a new operator-owned directory (0700). Omit the `cwp://` prefix.
   Keep the entire bundle private, including in transit and at rest.
   It contains TLS keys, bearer invitations, the SQLite store, workspace
   (`files-<slot>/` on the source), and a registration with owner, original
   create key, port and lifecycle receipts. Organization backups use version
   2 and include the name and initial resources in the checksum. Restore
   attaches them to the destination slot in the registration transaction.
   Playground backups retain version 1. Protect worker credentials,
   state and grant policy separately. Use an authenticated transfer from
   the trusted source. The SHA-256 checksum detects accidental changes.
   Anyone who can replace the backup can also replace its checksum.
4. Verify the original loopback port is free. Use the same software revision.
   Keep assistants, tools and other external actions disabled. Import with
   an empty manager registry. Restore verifies the copied trees and
   registration, checks SQLite and UUID identity and registers a stopped
   room. The manager's existing `restore()` method only resumes rooms
   previously left running.

   ```ts
   const destination = new GraphServer(cleanRoot, port);
   await destination.invoke(session, { ...backup, action: "@graph_server--restore--graph" });
   // Confirm the source is still fenced before this separate, authorized start.
   await destination.invoke(session, {
     action: "@graph_server--start--graph", graphRef: id, requestId: "start-42",
   });
   ```

5. Reconnect with the original invitation. Check ID, history, workspace
   files and access denials. Post a reply, restart the destination and
   check the reply. Reconcile pending work before enabling external actions.
   For rollback, fence and stop the destination first and reconcile all
   new writes before resuming the source. Local locks cannot exclude a
   second writer on a different copy or host.

Snapshot refuses an existing bundle. Restore refuses an occupied registry,
room or workspace, including on retries. After an interrupted operation or
lost reply, inspect the private root and catalog before proceeding. Use a
fresh key or clean destination for another attempt. Filesystem copies and
registry commits are separate. Keep the original backup until verified.

This synchronous prototype targets small UUID rooms using
`launch.sqlite`. It copies regular files and directories, rejects links
and special files, and resets permissions to 0600/0700. Keep writers out
during copies. Existing rooms from before workspace support need a start
and stop to initialize their workspace. No worker, remote routing, file
viewer, cross-host fencing or automatic failover is provided.

## Verify with disposable rooms

```sh
deno run -A areas/cwr/graph-server/test.ts
deno run -A areas/cwr/graph-server/organizations_test.ts
```

[The test](test.ts) exercises missing grants, invalid input, lost delivery,
retry, isolation between two owners using the same key, a rejected token
from another room and a manager restart. It compares the Desktop v2
greeting ID with the catalog over TLS and reuses the original invitation.
It also posts through an open connection to the second room while the
first is stopped, restarts the manager and checks both message histories.
It moves a private snapshot to a clean root with the source manager
closed. It tests owner and grant denials, lock contention, truncated SQLite
data, overwrite refusal, workspace contents and a post-migration reply
across restart. It removes its temporary state when finished.

## Manage disposable graphs from Desktop

Use [Desktop #1948](https://github.com/getworkloop/wlp-mono/pull/1948) with a local, assistant-free management
host. In the same clean environment as above, choose free loopback ports
and run from the repository root.

```sh
private=$(mktemp -d /tmp/graph-chat.XXXXXXXX)
mkdir -m 700 "$private/manager"
cat > "$private/manager/grants.json" <<'JSON'
{"randall":["@graph_server--create--graph","@graph_server--list--graphs","@graph_server--start--graph","@graph_server--stop--graph"],"dan":["@graph_server--list--graphs"]}
JSON
TEAMWORKLOOP_GRAPH_SERVER_DIR="$private/manager" \
TEAMWORKLOOP_GRAPH_SERVER_PORT=24101 TEAMWORKLOOP_INVITE_HOST=127.0.0.1 \
deno run -A projects/teamworkloop/io.ts chat host "$private/chat" --bind 127.0.0.1 --port 24100
```

In another terminal make a private copy of `$private/chat/randall.invite`
as `Management.workloopgraph` inside the same private directory.
Choose **File → Connect to a Graph** in Desktop on the same machine.
In an existing conversation select **@graph_server** as the only recipient.
Send `create Playground`, then `list`. Use the private reply's file path
to open Playground in Desktop. Back in management, send `stop <graph ID>`
and `start <graph ID>` with the full cwp:// ID. Reopen the same file.
Keep both invitations private. Remove Desktop's local copies as well as
the disposable host directory after stopping the host.

The host advertises `graph-server-v1` on authenticated Desktop v2 connections.
Requests carry only `[requestId, "graph-server-v1", [selector, value]]`.
List uses an empty string. The chat router passes the authenticated member
to [the adapter](chat.ts). Ownership includes the management graph UUID.
The host reads grants.json on each check. Replace the file atomically.
Missing grants deny access. Only the requesting TLS connection receives
the result. No command or reply is appended to chat. Retry a lost create
with its original request ID to recover delivery.

Run `deno run -A areas/cwr/graph-server/chat_test.ts` for the two-member
TLS protocol test. It does not drive the Desktop GUI. The adapter exposes
Playground and Coworker Labs creation, list, start and stop. The exact
Labs names are `Coworker Labs, PBC`, `coworkerprotocol.org` and `Workloop`.
Use the [packaged protocol check](../infrastructure/management.md) to test them. Offline
recovery use the trusted host API.

## Limitations

The stock
chat roster still has randall and dan. Only randall's invitation goes
to the creator. There is no per-person enrollment, revocation or
certificate renewal. Management grant removal stops future delivery but
cannot invalidate an invitation already issued. Rooms bind to loopback,
run without an assistant and share the manager's OS account. The registry
persists lifecycle receipts and room registrations across restarts.
The embedding host supplies policy on each request.

## One Desktop endpoint

Use the matching wlp-mono `cloudify/route` client. With the private
directory and grants from the Desktop example above, run the following
on a disposable host. Set ROUTE_HOST to the address Desktop can reach
and ROUTE_BIND to the intended interface. Both default here to loopback.
Expose only TCP 18400. Reserve loopback 24100 for management and 24101
upwards for children.

```sh
TEAMWORKLOOP_ROUTE_HOST="${ROUTE_HOST:-127.0.0.1}" \
TEAMWORKLOOP_ROUTE_BIND="${ROUTE_BIND:-127.0.0.1}" \
TEAMWORKLOOP_GRAPH_SERVER_DIR="$private/manager" \
TEAMWORKLOOP_GRAPH_SERVER_PORT=24101 TEAMWORKLOOP_INVITE_HOST=127.0.0.1 \
deno run -A projects/teamworkloop/io.ts chat host "$private/chat" --bind 127.0.0.1 --port 24100
```

Use `$private/manager/Management.workloopgraph` privately for the operator.
Create delivers routed child invitations. Existing direct files stay intact.
Keep the same endpoint and private directories across restarts. Omit
TEAMWORKLOOP_ROUTE_HOST to disable routing.

A routed invitation adds `route` (the exact cwp:// graph root). Desktop
writes ASCII `CWR1 <uuid>\n` before its normal TLS handshake. The UUID is
visible on the network and grants no access. The in-process listener reads
42 bytes within five seconds. It selects the management socket or looks
up only the port of a registered running child. Unknown and stopped routes
close without a fallback. The graph terminates TLS and authenticates the
member. Desktop checks the greeting against the requested root. A manager
restart drops connections. Reopen the original files after restore.

Use `TEAMWORKLOOP_ROUTE_PORT` to override 18400 for disposable tests.
The chat test uses a free loopback endpoint, checks two child histories,
rejects swapped pins and tokens, and reopens both after manager restart.
Run the paired Desktop test from wlp-mono/apps/workloop-desktop with
`deno run -A test_graph_server.ts /absolute/path/to/coworker-protocol`.

## Rehearse a four-member launch import on loopback

This offline operator command supports the coordinated launch-v4 roster
(randall, dan, justin, jose). It preserves the graph UUID, legacy base,
SQLite log, attachment bytes and UUID mappings. It generates four new
private loopback credentials and a 30-day test certificate. Keep the
registry outside any shared workspace. There is no remote import action.

1. On the trusted source, use SQLite's backup API to produce a consistent
   standalone `launch-v4.sqlite`. Never copy the main file out of a running
   WAL database. Check the source room's `uuid-graph` and `graph-base`
   against the backup's `uuid_identity`. Record the expected graph UUID,
   log head and SHA-256 of the standalone backup before transfer. Older
   stores can share the same UUID.
2. Stage only that database and the trusted `coordination.rbel.md` policy
   from the same room. Use a private directory (0700) and files (0600).
   The expected digest covers the database only. Review the policy separately.
3. Stop the destination manager. Use its private registry directory and
   first child port. Set OWNER to the management graph's UUID URI followed
   by `/members/randall` or another authorized management member. This
   principal controls lifecycle actions independently of the room roster.

```sh
deno run -A areas/cwr/graph-server/import_launch_cli.ts \
  "$REGISTRY" "$FIRST_PORT" "$STAGE" "$GRAPH_ID" "$OWNER" "$HEAD_POSITION" "$SHA256"
```

The output identifies the allocated slot, port and graph. The import
holds the manager lock and registers a stopped graph. Duplicate IDs and
existing paths are rejected. After an interrupted copy inspect unregistered
slot directories before retrying. Preserve the source and any prior slots.

Use a separate local manager with no real Codex credentials, an empty
absolute TEAMWORKLOOP_CODEX_HOME and no codex executable on PATH.
Set TEAMWORKLOOP_PRESTART_WORKER=0. Replaying an assistant room can resume
pending work. Keep the rehearsal isolated and discard its state afterward.
List as OWNER, explicitly start the graph, connect on loopback using the
new member files in room-SLOT, restart the manager and check history again.
Stop the graph and verify its route disappears.

This step creates an empty files-SLOT. Shared files, assistant sessions,
public signing, distribution of Desktop invitations and live cutover are
separate operations. For this profile preserve the full registry and room
together. The Playground snapshot command expects a different store.

## Serve an authenticated room view

[RoomViews](views.ts) is available as `server.views`. Bind a fresh trusted
session for every open, subscription, invocation and unsubscribe. Derive
principal and device from verified authentication. The session supplies a
grant abort signal, a current-grant check and a transaction callback. Never
deserialize that session. The callback owns membership and pack authorization,
CWR projection, stale version rejection, idempotent writes and room durability.
Run it under the same serialization boundary as the other room operations.

Call `server.views.committed(graphRef)` after any accepted journal append,
including removals. A signed long poll registers before its first read,
then wakes on a commit or after ten seconds. It obtains a fresh authorized
projection before returning. Cancellation keys include the graph, principal,
device and subscription ID. No room credentials are returned. A single
Graph Server instance owns the in-memory waiters. The room journal remains
the source of truth on restart.
