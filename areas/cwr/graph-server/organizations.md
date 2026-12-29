# Create Coworker Labs from a trusted pack

Follow the [local setup](README.md) with an empty private directory.
Each create starts one room. Use a different authenticated principal for
each authority. In this example each session has create and list grants
and a separate private invitation sink.

```ts
const request = {
  action: "@graph_server--create--graph",
  pack: "coworker-labs",
  requestId: "first",
} as const;
const [labs] = await server.invoke(directoryOwner, request);
const [protocol] = await server.invoke(editor, {
  ...request, name: "coworkerprotocol.org",
});
const [workloop] = await server.invoke(engineer, {
  ...request, name: "Workloop",
});
```

These calls are independent. The directory defaults to Coworker Labs, PBC.
Its entries describe the divisions even if neither has been provisioned.
Anyone with create permission can make their own copy of any of the three.
The name confers no access to someone else's copy.

Omit both pack and name to create Playground. The existing
`name: "Playground"` request and explicit `pack: "playground"` also work.
Only these two pack keys are supported. The host never loads caller code,
file paths, resource definitions, IDs or grants.

## What the caller receives

Create returns one name and graph ID and sends an invitation privately.
For Labs, create also returns `organization`, the three local resource rows
read from the [CWR instance](organization.rbel.md). List returns only the
owner's graph names and IDs. Directory rows contain a UUID, kind and name.
Each division entry ends with the parent organization's UUID. Each team row
contains a UUID, kind, handle, role and purpose. Workloop engineering also
carries the UUID of its current manager.

| Role | Handle | Purpose |
| --- | --- | --- |
| A | @prod | Delivery |
| B | @eng | Engineering |
| C | @infra | Infrastructure |

The manager stores the initial rows in the private registry's
`organizations` table with the room reservation before starting the host.
Preserve this table with `rooms` and the room directories. A backup tool
that reconstructs individual registrations needs to include the matching
organization row and remap its slot. Retrying with the same principal and
request ID reuses the UUIDs and verifies the rows against the pack.
Changing the selection or changing the definition incompatibly fails the
retry. Use a new request ID for an independent copy.

## What is simulated

Each room runs the existing TeamWorkloop chat host with its own credentials,
database and graph UUID. The organization pack runs in a request-local CWR
instance. Its member and visitor sessions exercise CWR reader rules. They
are local roles without separate chat logins. The persisted rows describe
the organization at creation. They do not change the chat roster or create
Desktop conversations, callable coworkers or a live organization service.

This implements the prototype's current reporting line. Historical reorg
views, graph mounts, automatic cross-graph navigation and path lookup remain
examples in the prototype. Entity UUIDs are scoped to the returned graph.
Keep using the references issued by the chat host for Desktop operations.

## Verify from the repository root

```sh
projects/rbel-log/target/debug/rbel-log :memory: "$PWD/areas/cwr/graph-server/organization-check.rbel.md"
deno run -A areas/cwr/graph-server/organizations_test.ts
deno run -A areas/cwr/graph-server/test.ts
```

The first check reads each resource as a member and as a visitor, including
direct reads at checkpoint zero. The second creates three disposable rooms,
loses a delivery, restarts the manager and checks ownership, identity and
conflicting requests. The existing Playground test exercises TLS login,
cross-room rejection and lifecycle operations.
