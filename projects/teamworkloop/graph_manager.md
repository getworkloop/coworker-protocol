# Set up a customer from a delivery graph

A configured TeamWorkloop operator can start three graphs with just a business name. Use synthetic data on a trusted network. Anyone who can reach a file viewer can read its shared files.

Send this message in the enabled delivery graph if everyone there may see the business and graph links.

```text
@assistant set up customer Fieldstone Trial
```

The reply lists Operations (C), Product (B) and Delivery (A). Open the role link for the purpose and connection details or **Files** for the shared folder. Graph IDs identify graphs. They do not grant access or enroll a device. A teammate joins in Desktop with their own private invitation. Once the team has added a product brief in B, try “@assistant What did we agree to deliver? Please draft it and link the result for review.”

The delivery host and manager use RBel calls over the private Unix socket.
Update both together. The socket accepts `(list)`, `(setup "Fieldstone Trial")`,
`(retry "customer-id")` and `(message "@assistant set up customer Fieldstone Trial")`.
Desktop requests and existing customer files keep their JSON format.

## Set up privately over the delivery connection

An authenticated JSON desktop-v2 connection advertises `customers-v1` in its actions for a configured operator while the assistant is enabled and the host is running. The host checks the operator and admission state again on each request. The client can send these lines without creating a chat post.

```json
["1","customers-v1",["setup","Fieldstone Trial"]]
["2","customers-v1",["list"]]
```

The response is `["customers-v1", receipt, result]`. Setup returns an ID and message. List returns `customers` with each business, ID and its graphs. Check the graph states for partial success. Each graph has a stable ID, role, key, state, file URL, host port and `hasBrief` flag. Only B reports a brief. Invitations stay private.

If B’s viewer port is busy, free the port and send `["3","customers-v1",["retry","<customer ID>"]]` using the returned customer ID. Retry preserves existing graphs. A denied request returns a null result. If the manager is unavailable, the result contains `error: "unavailable"`. Check the manager and refresh the list before retrying.

## How the chat request works

The delivery host processes a direct command on the ordinary durable mention queue. It compares the current message and author with the queued request and checks the configured operator list. The [setup client](customer_setup.ts) contacts a local [manager](graph_manager.ts) over a private Unix socket. No model call interprets the setup command. The graph stores the request and reply. Only include information appropriate for the delivery audience.

The manager serializes setup and saves the business name, unique ID and six ports before launch. A retry with the same name reconciles missing hosts and keeps existing files. Edit ongoing work in the graph. Stopping a reply does not undo provisioning. If a graph fails, correct the reported host problem and repeat the request.

One host and one read-only HTTP viewer run per graph. The manager gives the host its own workspace and stable graph identity. Its assistant receives instructions to read the local intent and any available brief and publish browser links. Setup creates each graph’s role overview. Product work can begin later in B. Each graph keeps private runtime state and invitations outside its shared directory. At launch the stock two-person roster still applies. Only use test data. Whoever can reach a viewer can browse that graph’s shared folder.

## Rehearse

Build the [host](README.md#start-the-host) first. From the repository root run

```sh
deno run -A projects/teamworkloop/test_graph_manager.ts
```

This starts real disposable hosts on loopback with a [test viewer](test_graph_viewer.ts). It checks operator access, blocks B’s viewer port, then simulates a failed certificate request. Both startup errors are intentional. The test restores OpenSSL, retries, joins all three graphs and restarts the manager. No model calls are needed.

To test the Engineering viewer, pass its absolute module path as the first argument. It requires Python 3. To include three real Codex turns, also pass an approved Codex home as the second argument. This uses account quota and permits workspace writes.

## Start a local trial

Set `VIEWER` to the absolute path of a trusted Engineering viewer module exporting `viewer(root, hosts)`. It runs with the manager’s filesystem access. The trial requires this separately supplied module. Choose a new private directory with a short path for the Unix socket. Use a separate new delivery room. The manager reserves port pairs starting at the configured number. Keep this range free and keep the same arguments after a restart.

```sh
export TEAMWORKLOOP_CODEX_HOME="$HOME/.teamworkloop-codex"
deno run -A projects/teamworkloop/graph_manager.ts "$PRIVATE_ROOT" "$VIEWER" 24000
```

In another terminal, use the socket path printed by the manager and the same approved Codex home. Set these two setup variables only for the delivery host.

```sh
TEAMWORKLOOP_SETUP_SOCKET="$PRIVATE_ROOT/setup.sock" \
TEAMWORKLOOP_SETUP_OPERATORS=randall,dan \
deno run -A projects/teamworkloop/io.ts chat host "$DELIVERY_ROOM" --assistant --port 23999
```

An interrupted first start can leave a private sibling directory named `room.setup-*` containing unfinished credentials. Keep it private. Retry uses a fresh directory.

The default bind and links are loopback only. A trusted Mesh installation can specify a private interface IPv4 address and its reachable DNS name after the first port. Both the host and viewer must be reachable from the client. Do not expose the viewer to the public network. Treat the manager directory as private. Distribute only the individual invitation from the graph's room directory through an authorized private channel. No invitation is sent by setup.

This prototype does not supervise crash recovery, manage upgrades, renew certificates or isolate processes by customer. Controlled manager shutdown stops the managed hosts and viewers. Restart with the same arguments to restore the saved graphs. Do not stop it during active work. The delivery host runs separately.
