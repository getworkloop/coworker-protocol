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

The [single-user example](playground.ts) runs both actions, prints the
catalog and waits for Enter. It writes the local operator's invitation
to `$private/Playground.invite`. Keep that file private. It grants access
as the room's first member. Use the same command with the same directory
and port to reopen the room. Run on an isolated machine with a free
loopback port. Stop with Enter before removing the disposable directory.

## What the host must supply

[GraphServer](server.ts) takes a trusted session and a separate request.
Bind the session to the authenticated principal, current grant lookup
and private reply channel. Never accept these fields from a client.
The example grants both operations to the OS user who owns the directory.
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
On restart call `restore()` to launch registered rooms. Retry an incomplete
start with the original key after fixing the cause. List includes registered rooms
even if their hosts exit. Preserve the entire private root together, including
the registry, SQLite stores, certificates and invitations. The local lock
allows one manager. Close it with `await server.close()`.

## Verify with disposable rooms

```sh
deno run -A areas/cwr/graph-server/test.ts
```

[The test](test.ts) exercises missing grants, invalid input, lost delivery,
retry, isolation between two owners using the same key, a rejected token
from another room and a manager restart. It compares the Desktop v2
greeting ID with the catalog over TLS and reuses the original invitation.
It removes its temporary state when finished.

## Before using this from Desktop

Wire these actions into an authenticated management connection and its
private reply UI. The demo only exercises the room protocol. The stock
chat roster still has randall and dan. Only randall's invitation goes
to the creator. There is no per-person enrollment, revocation or
certificate renewal. Management grant removal stops future delivery but
cannot invalidate an invitation already issued. Rooms bind to loopback,
run without an assistant and share the manager's OS account. The registry
persists across restarts. Management invocation history and grants do
not persist here. The embedding host supplies policy on each request.
