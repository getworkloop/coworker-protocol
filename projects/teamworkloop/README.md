# Talk in the launch conversation

[Set up a customer from a delivery graph](graph_manager.md) · opt-in prototype for disposable graphs.

Randall and Dan can join from separate terminals. One host runs CWR and
keeps the SQLite log. Each terminal shows the saved conversation, then
prints new messages as they arrive. The conversation stays open when
someone leaves.

The [RBel program](chat.rbel.md) handles chat, membership and assistant
work. [io.ts](io.ts) runs the named RBel document with the local log
binary and supplies TLS, filesystem, SQLite and process operations.
Run it only from a trusted checkout. It has full local permissions.
The host accepts existing invitations. The [RBel protocol](rbel-protocol.md)
connects the TypeScript client and terminal. Existing Desktop clients can
keep using their current protocols. Upgrade the host before using a new
client.

See [channels and threads](channels-and-threads.md) for the connected Desktop workflow.

See [conversation metadata](conversation-metadata.md) for branch origins and [coworker actions](conversation-metadata.md#edit-from-a-coworker-turn) for editing Summary and intent.

## Start the host

[In-memory resume](resume.md) is available by default for clients that request it.
For rooms with mutable access or non-append-only history, start the host with
`--no-resume-prototype`.

Use Deno 2.9 or newer on macOS or Linux and build the RBel log host on
each machine. The server also needs OpenSSL. From the repository root
in the development shell run

```sh
cargo build --locked --manifest-path projects/rbel-log/Cargo.toml \
  --target-dir projects/rbel-log/target --config 'profile.dev.package.rbel-host.opt-level=3'
export ROOM="$HOME/.teamworkloop-launch"
deno run -A projects/teamworkloop/io.ts chat host "$ROOM" --bind 192.168.1.20
```

Replace the example address with the host's private IP on a trusted network.
Both computers need to reach that address on TCP port 8142. For a test on
one Mac, omit `--bind` and connect to `127.0.0.1`. To override the port, add
`--port NUMBER` to all three commands that run chat.

The first start creates a new private directory. Give each person only
their own `.invite` file through a private channel. Anyone with that file
can join as that person and read the whole conversation. Keep the host
key and plaintext SQLite log on the host. Each invitation includes the
TLS certificate for this room, valid for 30 days. This demo has no
certificate renewal or individual invitation revocation.

## Copy and reopen graph links

The host gives the graph a permanent UUIDv7 on first startup. Under the
room lock it validates the selected database and records mappings for
existing conversations and messages. Back up the SQLite database with
the room, including `uuid-graph` and any saved `graph-base`. Restoring only
the event log loses published identities. Keep a single writer per graph.

On a disposable graph, ask a coworker to find and cite a post. Open the
citation in Desktop. Copying it again gives the same link, even after a
rename. A message link looks like
`cwp://01940000-0000-7000-8000-000000000003`.
Desktop receives the root in greeting slot 12, the conversation ref in
conversation row slot 7 and the message ref in message slot 12. Private
transport keys still order and route records. Earlier links such as
`cwp://01940000-0000-7000-8000-000000000001/messages/01940000-0000-7000-8000-000000000003`
remain valid in that graph. The UUID claim supplies the type. No log
rewrite or new UUID is needed.

### Share one conversation

For persistent membership and the two-account Desktop test, follow
[Share one conversation on loopback](../../areas/cwr/infrastructure/README.md#share-one-conversation-on-loopback).
The host reads and writes the original conversation through the serial
chat loop. The project has its own connection and never joins the room
broadcast roster.

### Project policy fixture

[Project view](project_view.ts) takes a verified member, a current project
policy and a trusted store. The project has its own graph ref and a set of
conversation bookmarks. Only listed conversations are shared. A read grant
allows history and a participation grant adds posting. The view checks the
grant at admission and again before returning data. Revocation leaves
committed posts in place. A private parent and a quoted source outside
the shared conversation stay out of the result.

Run `deno test -A projects/teamworkloop/project_view_test.ts` for the grant
fixture and `deno run -A projects/teamworkloop/test_uuid_storage.ts` after
building rbel-log for the durable example. The fixture supplies membership
in memory. The room invitation still opens the room and must stay private.
The fixture runs independently of the Desktop transport.

An old published name such as `TEAMWORKLOOP_GRAPH_BASE=cwp://com.example/graphs/g7`
binds old copied links to this graph. The first binding persists. A different
binding fails startup. Set `TEAMWORKLOOP_UUID_REFS=0` for compatibility
with the older numeric tool contract. It leaves existing mappings in place.

### Resolve a copied link from a coworker turn

Pass the copied link as `ref` to `cwr_resolve_ref`. The host accepts
`~@/messages/<uuid>` for this graph and `~engineering/messages/<uuid>`
when configured with `TEAMWORKLOOP_GRAPH_ALIAS=engineering`. Cite the
absolute ref returned by the tool. Checkpoint reads are unsupported.
The host never connects to an address from a link.

Use the returned `conversation_ref` and `message_ref` directly with browse
or branch creation. Pass `next` back within the same turn for another page.
A pending send returns `invocation_ref` for stop. Only `reply_message_ref`
confirms a reply. See [participant actions](conversation-metadata.md)
for summary and intent. The scheduler returns `schedule_ref` for get and
cancel. Revisions, offsets and times remain numbers.

[Discovery](../../areas/cwr/discovery.rbel.md) checks the responder’s read
grant and the answer audience. As with browse, only messages preceding
the active request qualify. Treat a null page as unavailable for all
failures including hidden, missing, malformed and foreign targets.

### Give shared links names

On a UUID host, point `TEAMWORKLOOP_GRAPH_NAMES` at a host-controlled
JSON file for this graph before starting the room. Copy absolute links
from the room into the second column in place of these examples.

```json
[
  ["~@/team/policy", "cwp://01940000-0000-7000-8000-000000000003"],
  ["~@/review", "cwp://01940000-0000-7000-8000-000000000002"]
]
```

Ask a coworker to call `cwr_resolve_ref({"ref":"~@/team/policy"})`.
Use the returned absolute UUID ref for citations and other tools. Only
this read accepts friendly names. Discovery checks the current audience
on every call, including after a membership change. A binding grants
no access. Use shared names only. There are no private directories,
listing tools or namespace edits through CWR.

The file defines one root for the active graph. Each path starts with
`~@/` and has one or more slash-separated segments matching
`[a-z][a-z0-9_-]{0,63}`. Matching is exact. Prefixes are directories.
Multiple names may point to one target. Duplicate names, using a leaf
as a directory, shadowing typed UUID paths, and targets without a
matching local message or conversation UUID claim fail startup.
Keep the file outside coworker-writable directories.

Restart to reload or unset the variable to remove all names. Retain the
file separately from graph backups. This first version has no binding
history or checkpoint lookups. Rebinding changes future lookups while
saved UUID links keep their meaning. RBel `require` still resolves
`~@/` from its source root. Graph lookup never loads a module.

**Verification on a disposable graph** (Deno 2.9.7, December 28, 2026).
Run `deno run -A projects/teamworkloop/test_uuid_tools.ts` from the
repository root after building the log host. The [hosted test](test_uuid_tools.ts)
uses a scripted Codex client to invoke the real coworker tools. Two names
returned the same message as the absolute link. The conversation name
changed targets only after restart and the old UUID still opened the
original branch. After a late join, the original message link and its
name returned the same failure as a missing path. Existing local UUID,
graph alias and published numeric links passed too. The
[unit tests](hosted_refs_test.ts) cover conflicting paths, foreign refs
and rejection of names in branch creation.

## Inspect a running graph

Add `--status` when starting a host to enable local, read-only inspection.
For example, from the repository root, start a disposable host in one terminal
and use its printed room path in another.

```sh
export ROOM="$(mktemp -d)/room"
echo "$ROOM"
deno run -A projects/teamworkloop/io.ts chat host "$ROOM" --port 0 --status
```

```sh
deno run -A projects/teamworkloop/status.ts /path/to/room
```

Keep the room private. Anyone who can connect to its Unix socket can inspect
counts. The resolved path including `/status.sock` must fit in 103 bytes.
The operator needs no invitation or assistant turn. Each invocation prints
one JSON object by default. Put `--rbel` before the room path for RBel.
The graph is identified by its resolved room path and the
host instance by a UUID that changes on restart.

- `durableJobs` includes both `activeMentions` and `queuedMentions`.
- `maxConcurrentExecutions` gives the configured slot limit for this graph.
- `activeSlots` includes active mentions, ordinary deliveries and
  `interruptedSlots` still awaiting worker results. `waitingDeliveries`
  counts conversations with ordinary deliveries waiting to start.
- `pendingWritesAtConnect` counts potentially mutating store requests awaiting
  acknowledgement when the operator connects. The host samples the other
  counts between events, after store replies, so `pendingWrites` is zero
  at that point. A blocked store can delay the sample.

For managed launch-v4 graphs, the local status command also reports
`snapshot` when it can identify the release. The operator reads cache
metadata and the SQLite head. Unknown measurements are null.

- `state: present` means the files exist and metadata looks plausible.
  Only the worker verifies and decodes the snapshot. Compare `position`
  with `head` for the number of `outstandingEntries` to replay.
  `ageSeconds` measures time since the build.
- `refresh` reports the latest attempt after the manager acquired its lock.
  Check `refreshAgeSeconds` if a job appears stuck or stopped. A failed
  attempt increments `consecutiveFailures` and updates `lastFailureAgeSeconds`.
  A successful check clears the count. Older managers show `unknown`.
- `startup` describes the running worker. `restored` confirms snapshot
  recovery, `replay` indicates fallback and `full` means caching was off.
  Older workers may report only `verified` after authentication.
  Hosts without startup reporting show `unknown`.

Run `deno test -A projects/teamworkloop/test_snapshot_status.ts` for
snapshot status coverage.

A running host can accept work immediately after a snapshot. Even all zeros
do not authorize a restart. An unavailable host or a five-second timeout
returns a nonzero exit code and leaves the host alone.

Run `deno run -A projects/teamworkloop/test_status.ts` to exercise two
disposable hosts and a fake assistant.

## Drain and resume one graph

Start the disposable host above with `--control` to enable both inspection
and maintenance. The host requires a private room directory (0700). Anyone
able to connect to its local `control.sock` can drain and resume this graph.
The resolved socket path must fit in 103 bytes. A chat invitation grants
no operator access. Hosts started with just `--status` remain read-only.

From a separate process, use the exact room path printed at startup.

```sh
deno run -A projects/teamworkloop/status.ts "$ROOM" drain
deno run -A projects/teamworkloop/status.ts "$ROOM" status
deno run -A projects/teamworkloop/status.ts "$ROOM" wait 30000
deno run -A projects/teamworkloop/status.ts "$ROOM" resume
```

1. `drain` closes admission in the host event loop and returns a snapshot
   without waiting for workers. A coworker on the target graph can request
   a drain and finish its turn. Run `wait` outside the target graph.
2. While `draining`, new joins fail. Existing Desktop clients keep receiving
   results and can stop visible requests. New sends and edits receive a
   conflict with a maintenance reason. Read positions stay unchanged.
   Older clients may display a conflict. Terminal sends disconnect the
   sender. Retry a send with its original receipt and identical files to
   recover a saved result. Rejected uploads store no new bytes. Authorized
   clients can still download files from messages they can see.
3. `wait` takes a timeout in milliseconds. Success requires `drained` on
   the same host instance and drain. A timeout exits nonzero and prints
   the last available counts. No deadline cancels a worker or restarts the
   host. If a control request times out, check status before retrying.
4. `drained` means all accepted work settled and the host froze writes at
   `frozenPosition`, the acknowledged log position. Admission stays closed
   until `resume` or process exit. `resume` also cancels a drain in progress
   without interrupting work. Repeating either command is safe.

A drain belongs to one host instance. A normal restart loses that drain.
A [managed release switch](#switch-a-managed-release) records a persistent
hold before the old host exits. The replacement starts with admission closed.

Run `deno run -A projects/teamworkloop/test_drain.ts` for the two-host test.

## Qualify a graph release

Workloop infra compares each running release with main. Use the commit
reported by the managed host's status build field. For legacy hosts,
verify the release directory against the deployment record. Keep a record
of the graph, release, binary digest, worker digest and patches per host.
Resolve mixed deployments before starting another rollout.

From the repository root on Studio, use the fleet Deno, Rust and Python 3.
The first command after fetch only lists affected inputs. The second runs
trusted main code with local permissions, including a disposable launchd
switch rehearsal. Use a fresh private directory outside the checkout.

```sh
git fetch origin main
python3 -B projects/teamworkloop/qualify.py "$DEPLOYED_COMMIT"
python3 -B projects/teamworkloop/qualify.py "$DEPLOYED_COMMIT" \
  --baseline-binary "$DEPLOYED_RELEASE/projects/rbel-log/target/debug/rbel-log" \
  --prepare "$HOME/.teamworkloop-launch-host/qualification-$(git rev-parse origin/main)"
```

The [qualifier](qualify.py) pins both revisions and builds the candidate once.
Omit the binary argument to rebuild the baseline. The shared worker must
produce the existing retry keys for both literal and parsed IDs and list
actions during a scheduled turn. The [large-ID test](test_scheduler_actions.py)
also creates room 5104 and message 5136 on a disposable graph and checks
the available actions. Keep Graph 9 on its deployed hotfix until the
shared release passes qualification and staged rollout.

Compare the slower of the two replay times with the slower baseline in
`report.json`. The readers report in completion order.
Missing results, a failed check or a material slowdown hold the release.
The disposable switch test exercises rollback within the candidate.
Before approving a live switch, rehearse the actual version transition on
a protected copy with actions disabled and verify rollback. Keep the
previous release available. Stage the tested files and `graph-release.json`
together with the usual launcher dependencies. After approval, start
with a sandbox, then engineering and production. Verify the new status and
Desktop over Mesh after each switch. Keep the coordinating host available
until its turn.

## Switch a managed release

Rehearse on a disposable copy first. On macOS with Python 3, Deno and a
built log host, run `python3 -B projects/teamworkloop/test_switch.py`. It
registers a temporary user LaunchAgent, uses a private loopback graph and
unregisters that agent on exit. It exercises recovery with changed history,
a second writer, an unexpected relaunch and rollback after new writes.

### Prepare the service once

Use an initialized, stopped assistant room (0700), a fixed port and two
trusted, separately built release directories. Both releases need the
managed startup guard and a hosted worker that can resume CWR checkpoints.
Include the matching `areas/cwr/adapters/` directory
in each release so the host can start assistant turns after recovery.
Preserve the service account, worker policy, runtime
environment and credentials. Keep Deno outside both release directories.
Copy [switch.py](switch.py) and [store_wire.py](store_wire.py) together
to a stable directory outside both releases. Switch and rollback use this
reader even when the selected release cannot start. The launcher and
remote probe still work with just `switch.py`. The operator has access to
every invitation and the full database. Keep backups and tickets private.

For a new managed room, link `$ROOM/current` to the absolute path of the
first release root. Set the LaunchAgent's `KeepAlive` to true and use
absolute arguments equivalent to this command, with the existing bind
address and port. Keep only one service for this room.

```sh
python3 /path/to/switch.py serve "$ROOM" /path/to/deno --bind 127.0.0.1 --port "$PORT"
```

The launcher resolves `current` once per start. The host takes the room lock
before opening the store. Existing unmanaged services need a separate first
installation while stopped. Never point a managed room at a legacy release.

### Optional startup snapshots for managed launch-v4 rooms on macOS

Keep `refresh_snapshot.py` with a copy of the updated `switch.py` outside the
release directories. Update this script before switching to the RBel-only
store. It recognizes `(ready)` and the earlier tagged and JSON greetings
during rollback. Use the same user and home directory as the host. Use
a unique immutable release path for each build. The stable operator that
launches the service also needs the updated `serve` function.

```sh
python3 -B /path/to/refresh_snapshot.py "$ROOM"
```

Run once to seed the cache and periodically from a per-room LaunchAgent
(for example, every five minutes). The job skips a verified cache with
fewer than ten new entries. It builds on a private SQLite backup, checks
that a second worker can restore it and verifies that the log and attachment
digest did not change. Neither worker starts a model or listens for clients.
A refresh takes time, so a busy graph may have more than ten entries left
to replay. The cache stores private graph data. Keep it and its key under
the host account in `~/.teamworkloop-launch-host/snapshots/`.

The operator selects the cache by resolved room and release at startup.
The native worker authenticates it against the log and replays new entries.
Missing or invalid snapshots fall back to full replay. Keep the SQLite
log and the usual backups. Never enable build mode on the service itself.
To disable automatic use and refresh, create a file called `disabled` in
that cache directory. This takes effect for the next refresh and startup.
A release switch selects a separate cache, so plan for a cold start on a
new release.

### Prepare a remote check

Use a trusted machine with its own authorized invitation and a route to
the graph. Install the same `switch.py` on that machine. Set `REMOTE_CHECK`
on the host to an executable that runs the probe remotely. For example,
with an existing SSH tunnel from the client to the graph, the executable
could contain the following. Substitute the client, invitation and tunnel
port. The invitation filename must match its member name.

```sh
#!/bin/sh
exec ssh -T -o BatchMode=yes -o StrictHostKeyChecking=yes trusted-client \
  python3 /path/to/switch.py probe /private/path/randall.invite 127.0.0.1 18142
```

The operator passes a private recovery nonce, database name and fresh
challenge as JSON on stdin. The remote client opens a new TLS session,
reads through `stops-ready` and returns its member name and a challenge-bound
digest on stdout. Keep the invitation on the client. A failed or mismatched
check leaves admission closed. For a disposable rehearsal without a remote
client, explicitly replace `--remote-check "$REMOTE_CHECK"` with `--local-only`.

### Switch one graph

Run the following from a separate process on the host. Set `PROBE_HOST`
and `PORT` to the graph's reachable TLS endpoint and `NEXT` to the staged
release root. Use a fresh ticket for every attempt.

```sh
set -e
TICKET=$(mktemp "$ROOM/drain.XXXXXXXX")
deno run -A projects/teamworkloop/status.ts "$ROOM" drain
deno run -A projects/teamworkloop/status.ts "$ROOM" wait 30000 > "$TICKET"
python3 /path/to/switch.py switch "$ROOM" "$TICKET" "$NEXT" "$PROBE_HOST" "$PORT" \
  --remote-check "$REMOTE_CHECK"
```

Use the same version of `switch.py` for the operator, remote probe and any
rollback of that switch. Keep both operator files until the graph has reopened.
The operator reads [RBel replies](rbel-protocol.md#other-connections) from
the host. Tickets and recovery files keep their JSON format.
Both managed releases must support `attachments-v1`. The operator checks
for that capability before sealing the drain.

The host matches the graph, instance, drain and frozen log position.
It enters `restarting` and persists `restart.json`. The operator verifies
a SQLite backup and hashes each member’s Desktop v2 history through
`stops-ready`. Messages, conversations and read positions must match in order.
Older hosts could send the same stopped sources in a different order after
restart. The probe sorts only the final `stopped` frames by conversation and
source before hashing their original bytes. Duplicate or missing stops fail
verification. A recovery join requires the private probe nonce and a valid
invitation. It cannot create channels or advance read positions.

Verification reads and hashes every stored attachment, including unreferenced
bytes, in the graph and backup. Allow time for the full database size.
The local probe checks every visible file reference and size. Each probe
also downloads the first visible file per member when available and includes
its verified digest in the history comparison.

The operator atomically selects the new release before requesting the
old host's exit. Launchd starts the selected release. Only after the log,
pending work, per-member streams and remote check match does the operator reopen that
specific instance. The startup wait defaults to 1,200 seconds. A timeout
leaves the service under launchd control.

### Recover from a failed switch

Check status and the service logs. Before sealing, a drained graph can
resume normally. During `restarting`, ordinary resume is refused. Keep
`restart.json`, the original ticket and the private `switch-*` directory.
For a failed candidate, use the same ticket to return to the previous
release and repeat verification.

```sh
python3 /path/to/switch.py rollback "$ROOM" "$TICKET" "$PROBE_HOST" "$PORT" \
  --remote-check "$REMOTE_CHECK"
```

If admission has already reopened, drain again and use **switch** with
a fresh ticket and the prior release as `NEXT`. Both paths use the current
log so subsequent writes survive. If integrity checks fail, keep the
graph closed and investigate the preserved files before authorizing writes.

## Assistant worker startup

Hosts launched with `--assistant` load one RBel worker during startup
to shorten the wait for the first response. Codex still starts on demand.
The first delivery claims the worker for one conversation, even if it
only syncs history. The host never refills the spare slot. If the spare
exits while idle, the next delivery starts a worker as usual.

For hosts that rarely receive a delivery or have limited memory, set
`TEAMWORKLOOP_PRESTART_WORKER=0` before launch to start the worker on
demand. Unset the variable before the next launch to restore the default.

After building the host, run `deno run -A projects/teamworkloop/test_prestart.ts`
from the repository root on a system with `pgrep`. The test uses disposable
rooms and a fake provider.

## Diagnose a stalled graph store

After the store is ready, each command still awaiting a reply after 10 seconds
produces one `slow_store` warning on host stderr. Check `operation`, `pid` and
`elapsedMs` to see what is holding up the shared request loop. The warning
omits request and reply contents. It does not change the five-minute timeout.

On macOS set `TEAMWORKLOOP_STORE_SAMPLE=1` before starting the host to
automatically sample the store for one second on the first warning per host
process. Look for `store_sample` and its local `path`, or `store_sample_failed`.
Sampling runs separately from the request. Keep the host log and sample
private. The report can include local paths and symbols. Remove its temporary
directory after inspection. Other platforms and hosts without this setting
only log the warning. Nothing is written to graph history.

After building the host, run `deno run -A projects/teamworkloop/test_slow_store.ts`
from the repository root. It pauses a disposable store, verifies the warning
and, on macOS, the sample, then checks that messages still arrive.

## Measure context delivery

The [transport observer](context_metrics.ts) writes one content-free
`cwr_context` diagnostic per acknowledged Codex turn to stderr. It recognizes
the hosted text input and the paired `cwr_deliver` injection followed by
empty input in the TypeScript Hello Assistant checks. History-only work
carries acknowledged replay bytes forward. A cached answer emits nothing.

Request and replay sizes use UTF-8 bytes of compact JSON items. For
`cwr_deliver`, measure the RBel output and its earlier message entries.
Metadata sums the serialized invocation fields excluding the intent field.
Intent includes the full serialized `intent_chain` field. These measurements
overlap. They cannot establish token savings. Only matching provider notices
supply the last model call's input, cached input, cache write, output,
reasoning and total tokens, the model context window or evidence of
compaction. Omitted counters remain unknown. Never sum the cumulative
thread totals across notifications.

A process-local cache holds at most 4,096 thread positions and intent digests.
A new or replacement thread starts at depth one. After a restart or eviction
absolute depth and the first comparison on a resumed thread are unknown.
A matching entire intent field counts as repeated on the next accepted turn,
even when the previous turn failed. No digest or thread key is logged.
These diagnostics are separate from the mention timings below.

Run `deno test -A projects/teamworkloop/context_metrics_test.ts` and, with
the host built, `deno run -A projects/teamworkloop/test_hosted_input.ts`.
The latter sends an initial mention, retries it, repeats the intent and
revises it. Expect three events with repeated byte counts of 0, 147 and 0.

## Diagnose a slow assistant mention

The host logs mention timing by default. Set `TEAMWORKLOOP_MENTION_TIMING=0`
before launch to disable it. Unset the variable or set it to `1` to re-enable
timing on the next launch. Keep stderr in the operator's restricted logs.
Timing records include thread and message IDs and exclude message text.
The host writes no timing records into the graph.

Group `mention-latency` JSON lines by host run, `thread` and `source`.
At acceptance, `busy` means this conversation has an occupied slot and
`active` counts occupied slots across the graph (four by default).
Times are cumulative milliseconds since the host accepted the new mention.

| Field | What happened |
| --- | --- |
| pickupMs | The scheduler started this job |
| sentMs | The transport reached the first Codex turn/start write |
| ackMs | The transport read the successful turn/start response |
| elapsedMs | The host recorded this line |

Subtract adjacent times to separate queueing, preparation, acknowledgment
and the wait for text. A `waiting` line fires after ten seconds without text.
The terminal line reports first
`commentary`, a final `reply` without commentary, `stopped` or `failed`.
Tool activity does not count as text. These timings end at the host's worker
callback. They exclude Desktop rendering and any delay before acceptance.
A restart discards in-flight timings. Recovered jobs have no acceptance sample.

Run `deno run -A projects/teamworkloop/test_latency.ts` from the repository
root after building the host to exercise queueing and delayed text locally.

## Diagnose a connection

The host writes one JSON line per connection event to stderr. Group events
by `connection` within one host run. Each line has a UTC `time`. For example,
a successful connection might produce these events.

```jsonl
{"time":"2026-12-17T15:00:00.000Z","connection":4,"event":"authenticated"}
{"time":"2026-12-17T15:00:00.032Z","connection":4,"event":"ready","historyMs":32}
{"time":"2026-12-17T15:04:00.000Z","connection":4,"event":"disconnected","stage":"ready"}
```

- `tls_failed` means the TLS handshake failed. `tls_timeout` means the
  handshake took longer than 10 seconds. It can still succeed. Look for
  `authenticated` under the same connection ID.
- `invitation_timeout` means the host waited too long for the first line.
  `rejected` means the invitation did not match a member.
- `historyMs` measures time from authentication until the host queued
  initial history. The client may still be receiving it.
- On `socket_error` or `disconnected`, check `stage` for the last host
  state (`invitation`, `rejected`, `history`, or `ready`).

For a disconnect at `invitation`, `invitationMs` measures time since TLS
completed. Check `firstLine` to see how far the first request got.

- `none` means the host saw no decoded text.
- `partial` means text arrived but the host never queued a complete line.
- `queued` means a complete line was waiting for the interpreter. Check for
  slow store operations at the same time.
- `dispatched` means the interpreter took the line but the host had no
  authentication result when the socket closed.

A disconnect alone cannot distinguish a Desktop cancellation from a network
interruption. These events omit addresses, identities, tokens, and message contents.
Run `deno run -A projects/teamworkloop/test_connections.ts` after building
the host to exercise the diagnostics with a temporary room.

## Join

Use the built checkout and your own invitation.
For example, Randall can run this on the host in a second terminal

```sh
deno run -A projects/teamworkloop/io.ts chat join 192.168.1.20 "$HOME/.teamworkloop-launch/randall.invite"
```

Dan can run this from his checkout

```sh
deno run -A projects/teamworkloop/io.ts chat join 192.168.1.20 "$HOME/dan.invite"
```

Type a line and press Return. A line with your name appears after the
host commits your message. For a multiline message, enter `/paste`, type or paste the
text, then enter `/send` on its own line. Use `/cancel` to discard it.
Desktop sends multiline text directly. The host accepts frames up to
16 Mi UTF-16 code units and preserves the complete reply.
Press Ctrl-C to leave. Send another message from the other terminal, then
rejoin to see it. Restart the host with the same directory to reopen
the log. If disconnected during a send, check history before resending.
Outside paste mode each line starts a separate request.

### Join over Mesh

Bind the host to its private Mesh IPv4 address. On a machine with access
to Mesh DNS, reverse the labels of the host's private name. For example,
if the host is `studio.mesh.teamworkloop.com`, join with

```sh
deno run -A projects/teamworkloop/io.ts chat join cwp://com.teamworkloop.mesh.studio/ "$HOME/dan.invite"
```

For `studio.customer.mesh.teamworkloop.com`, use
`cwp://com.teamworkloop.mesh.customer.studio/`. Both the terminal and
`connectRoom` accept these roots. The root selects a machine. The port
still selects the listener and the invite supplies the room certificate
and member token. Paths, checkpoints and fragments are unsupported.

After building the host, run `deno run -A projects/teamworkloop/test_mesh.ts`.
The test routes the example hostname to loopback and checks message replay
and rejection of an invalid token. To verify Mesh routing, run the join
command on a second enrolled machine and check for a known message.

## Check the demo

After building the host, run `deno run -A projects/teamworkloop/io.ts test_chat`.
It uses a temporary directory, a loopback TLS listener and two separate
clients. It checks rejected invitations, concurrent sends, ordering,
reconnection and recovery. The [CWR project](cwr.rbel.md) handles
authorship and reads. The [host](chat.rbel.md) takes turns between
Desktop history pages and other requests. Run
`deno run -A projects/teamworkloop/test_resume.ts` to post from a second
client during a full replay and check delivery across the next reconnect.

This is the two-person part of the [launch milestone](INTENT.md).
A fresh join reads the complete history, so use a short demo conversation.

Run all three checks with no live room or Codex account required.

```sh
for test in test_chat test_assistant test_recovery; do
  deno run -A projects/teamworkloop/io.ts "$test" || exit 1
done
```

## Schedule one assistant turn

Ask Assistant in the conversation where you want the result.

> @assistant check the build at 3 pm Eastern tomorrow and report here.

Assistant interprets the request and can ask for clarification. A question
like “Every hour, the build fails. Why?” reaches the same model. Only an
explicit action call can create a schedule from chat.

For a member's direct mention, `cwr_list_actions` offers four Scheduler
actions. For example, to check the build at 20:00 UTC on January 1, 2030,
Assistant can pass the following to `cwr_invoke_action`.

```json
{"address":"@scheduler--create--schedule","input":{"due_ms":1893528000000,"instruction":"Check the build and report here."}}
```

Use Unix milliseconds for the future deadline. The receipt includes
`id`, `status`, `due_ms`, `instruction` and `interval_ms` (zero for one run).
Confirm the ID and time after the action succeeds. The schedule persists
even if the chat reply is interrupted. Retrying the same creation on the
same message returns the saved schedule. A different creation on that
message conflicts.

Use `@scheduler--list--schedules` with `{}` to find the requesting member's
cancellable schedules here. Pass `{"id":"chat:12"}` to
`@scheduler--get--schedule` or `@scheduler--cancel--schedule`. Earlier
schedule IDs still work. The active turn supplies the owner and conversation.
Scheduled turns and requests from coworkers cannot schedule work on a
member's behalf.

Run the [chat test](test_chat_schedule.rbel.md) and the access checks after
building the host.

```sh
deno run -A projects/teamworkloop/io.ts test_chat_schedule
deno run -A projects/teamworkloop/io.ts test_interval
(cd projects/teamworkloop && python3 -m unittest test_scheduler_actions test_participant.Participant.test_scheduling)
```

### Repeat at a fixed interval

> @assistant check the build every hour and report here.

Set the first deadline and include `interval_ms` in whole minutes
(3600000 for one hour). Use the schedule ID to cancel future runs.

> @assistant cancel schedule chat:12

Suppose an hourly series starts at 3:17. A host that
returns at 5:40 runs one catch-up. If that finishes before 6:17, the next
run stays at 6:17. An unfinished run holds its slot across restarts.
Completion or provider failure advances to the first later slot. An access
failure ends the series. Cancelling a series leaves an already admitted
turn alone. Stop ends both the active turn and its series.

A Desktop client with `schedule-clock-v1` in the host greeting can write
`subscribe-schedules` once after authentication. The host sends an initial
snapshot and replacements with the caller's visible pending turns and
active series. Each row contains conversation, key, instruction, due time
in milliseconds, interval in milliseconds (zero for one-time) and state.
For example, a subscription might receive this frame.

```json
["schedules",[[1,"chat:12","check the build",1797886860000,3600000,"pending"]]]
```

Before rolling back to a one-time-only host, cancel active intervals.
An older host can consume a pending turn without setting its next deadline.

Use the cancellation frame below for either kind. The owner can also
cancel while a series is queued or running. Run the interval checks with
`deno run -A projects/teamworkloop/io.ts test_interval` and the chat test above.

### Structured requests

After the host build, run this [disposable restart test](test_schedule.rbel.md)
from the repository root. It uses a fake coworker, a temporary graph and
explicit clock values. No Desktop app or provider account is needed.

```sh
deno run -A projects/teamworkloop/io.ts test_schedule
```

On an assistant host, send these JSON frames over an authenticated
`desktop-v2` connection, one per line. The first schedules the room's
assistant in conversation 1 for 2100-01-01 00:00 UTC. The next two
inspect and cancel it. Omit the last line to let the request run.

```jsonl
["release","schedule",1,4102444800000,"Check the release build and report here."]
["release","get-schedule"]
["release","cancel-schedule"]
```

The key belongs to the authenticated requester. Repeating an identical
creation returns the current state. Changing the time (Unix milliseconds),
conversation or instruction under that key returns a conflict. A receipt
contains the key, state, due time, conversation, instruction, source message
number and reason. The last two fields can be null.

```json
["schedule","release","pending",4102444800000,1,"Check the release build and report here.",null,null]
```

Only pending one-time turns can be cancelled this way. If admission wins, use
the source number with Stop. Scheduler is a built-in software coworker in
assistant rooms. It posts `[Scheduled by randall for @assistant] …` under
its own identity and requests the response. The original member retains
control of Stop and cancellation. Scheduler has no login, model, history
read grant or incoming chat handler. Continue addressing requests to
`@assistant`.

On live delivery and replay, a Scheduler source carries the requester's
handle at index 11 of the Desktop message frame (RBel field `scheduled-by`).
Index 9 is null. Clients use this field for Stop and never parse attribution
from text. Update Desktop before the host to keep Stop available. Earlier
sources retain their authors and queued work keeps its original caller.

Before upgrading a graph with custom coworkers, check its roster for an
existing `scheduler` declaration. A duplicate name prevents replay. Keep
that graph on its existing host until the conflict is resolved.

A queued or running turn can finish as completed, failed, skipped or
cancelled. The
[graph](cwr.rbel.md#one-scheduled-turn-for-the-room-assistant) checks access
at creation, admission and dispatch. An unavailable destination results in
a skip. A pending turn has no expiry and runs on startup or resume if overdue.

The source, single response request and consumed schedule commit together.
The normal worker can retry interrupted inference. At most one reply commits,
but external effects can repeat. Use the graph and source message reference
for deduplication when the receiving tool supports it. The recurring chat test also verifies schedule discovery and cancellation.

## Leave work with the Studio

For an assistant room, start a **new** directory on a Mac that stays
awake. Use a dedicated account with only team-approved tools and data.
Set the same environment variable in the LaunchAgent. From the built checkout run

```sh
export TEAMWORKLOOP_CODEX_HOME="$HOME/.teamworkloop-codex"
mkdir -p "$TEAMWORKLOOP_CODEX_HOME"
CODEX_HOME="$TEAMWORKLOOP_CODEX_HOME" codex login
deno run -A projects/teamworkloop/io.ts chat host "$HOME/.launch-assistant" --assistant --port 18142
```

Keep the host on loopback. Connect with an SSH tunnel to port 18142
and use the regular client with the corresponding invitation. A macOS
LaunchAgent can run the same host command with absolute paths, the
Codex executable on PATH, RunAtLoad and KeepAlive. A user agent runs
while its owner is logged in. The Studio needs internet access for Codex.
Restart with the same directory and flag. Two-person logs use launch-v1
and assistant rooms use launch-v2.

Start a line with `@assistant` followed by a space and a question. For
example, ask `@assistant What did we agree on in this thread?`
Wait for the line with your name before disconnecting. Everyone sees the
reply and shares the account's quota.

The host defaults to stock Codex app-server with read-only sandboxing and no
interactive approvals. Review configured integrations before sharing.
Set TEAMWORKLOOP_CODEX_WORKSPACE to an existing absolute directory to
enable shell execution and workspace writes across all room conversations.
Choose a dedicated directory outside the host, room database and Codex home.
TEAMWORKLOOP_ISOLATED_HOST=1 alone enables a read-only shell.
Only enable it in an isolated environment where everything readable by
the account is safe for every participant, including files outside the
working directory. A separate Codex home alone does not isolate files.
TEAMWORKLOOP_CODEX_MODEL optionally selects a model.

CWR commits the question and response request together. By default,
four conversations can run concurrently. Within a conversation, requests
run in order. To allow twelve concurrent conversations, set
`TEAMWORKLOOP_MAX_CONCURRENT_EXECUTIONS=12` in the graph host environment
and restart it. Use a positive decimal integer within JavaScript’s safe
integer range. Invalid values prevent startup. Unset it to restore four.
The host starts workers on demand and keeps up to this many warm pairs.

When all slots are busy, mentions wait and new delegated invocations are
rejected before posting. Check `maxConcurrentExecutions`, `activeSlots`
and `queuedMentions` in graph status to see whether work is waiting.

Each provider event resets a 30-minute inactivity timer. Live commentary
appears in the terminal and on subscribed Desktop connections through
`onProgress`. Only final answers enter the conversation history.
The worker checks
pending work on startup and after each mention. An interrupted inference
can run again. A committed reply closes the request and links to its
source. A failed Codex command produces a visible failure reply, so retry
with a new mention. Run `deno run -A projects/teamworkloop/io.ts test_assistant`
to test interruption, offline completion and restart with a local fixture.

## Read graph capabilities

The live desktop-v2 greeting appends a list beginning with `capabilities-v1`.
Its remaining entries describe supported actions for this session. The current
graph offers `attach`, `create-channel`, `create`, `rename`, `archive`,
`list-coworkers`, `rbel-list-coworkers`, `duplicate-coworker`, `rbel-duplicate-coworker`,
`edit-coworker`, `observations-v1` and `reactions-v1`.
With a reply worker enabled it also offers `invite-coworker` and `schedule-clock-v1`.
It omits `schedule` and `workspace-settings`, so Desktop offers device settings
only. File transfer still requires the `attachments-v1` transport.

Each conversation row appends its kind and actions. An open channel sends
`["CHANNEL", "attach", "start-branch"]`. An open branch sends
`["BRANCH", "attach", "rename", "start-branch"]`. Archiving drops `attach` and `start-branch` on the next
directory update. Missing actions are unavailable. These are UI hints.
The host still validates requests and controls access to each message.

Older clients ignore the appended fields. Older hosts omit them. Maintenance
probes retain the original greeting and directory shape so a release change
can compare the same history before and after a switch.

### React to a visible message

With `reaction-stream-v1`, send `subscribe-reactions` once per Desktop v2
connection after history. RBel clients send `(subscribe-reactions)`.
The host sends nonempty snapshots for visible messages, then sends a
replacement for just the changed message after a person or assistant reacts.
For example, `["reaction-state",1,5,[["dan","👀"]]]` applies to message 5
in room 1. An empty list clears that message. Start with an empty cache
on reconnect. Clients that do not subscribe receive no new frames.

On a desktop-v2 session with `reactions-v1`, send a request ID, the
operation name and a list starting with conversation and message IDs.
For example, Randall adds 👀 to message 5 in conversation 1, reads the
current reactions and removes his own.

```jsonl
["ack","reactions",[1,5,"add","👀"]]
["reacted","ack",12]
["read","reactions",[1,5]]
["reactions","read",[["randall","👀"]]]
["undo","reactions",[1,5,"remove","👀"]]
["reacted","undo",17]
```

A write returns the checkpoint of the CWR reaction operation. Reuse its
request ID only for an identical retry. Use a new ID to change the reaction.
Reads return the current list on request. The observation-only invitation
has no reaction access.

With `--assistant --actions`, the assistant can discover its own
`react--message` action during an active mention. The host supplies the
message and actor. For example, ask the assistant to acknowledge the message
with 👀. Its `cwr_invoke_action` input is

```json
{"address":"@assistant--react--message","input":{"operation":"add","emoji":"👀"}}
```

Only the pending turn can invoke this action. A reaction creates no new
turn or chat message. The host accepts a single standard emoji, including
sequences such as 🫶🏽. Run `deno run -A projects/teamworkloop/test_observations.ts --worker`
to exercise both paths with a scripted provider and a disposable graph.

### Observe a coworker

The host translates a save into the authenticated coworker’s own
`observe--resource` action. For example, Randall runs
`@randall--observe--resource`. The action uses the coworker’s software
integration while chat keeps its usual route. The host appends admission,
execution, grade and completion together. Only the observer can read the
invocation and outcome. The reviewed version’s readers can read the grade.

Desktop v2 message frames include the message version after the optional
work data (null when absent) at index 10. History and new deliveries use
the version already read with the message. The RBel message form stays
unchanged.

When the host advertises `observation-stream-v1`, Desktop can send
`subscribe-observations` after replay. RBel clients send
`(subscribe-observations)`. Each successful read then watches that message
until disconnect. A save sends `["observation-changed",1,5]` to readers
watching message 5 in conversation 1 who still have access. Read again
to get the current history. A retry can send the notification again.
If the host can no longer read the watched message for that viewer,
`observation-unavailable` retires the watch. Discard cached reviews on
reconnect. Without this capability, read on each open.

After `ready`, look for `observations-v1` in the session capabilities.
Send one JSON array per line. IDs are scoped to the authenticated observer
on this graph. Use a fresh UUID for each submission and retain it on retry.
The examples use short IDs for readability.

Read message 5 in conversation 1. The response includes its version, the
history row, the readers of that version and the newest observations first.
An empty list means the read succeeded and nobody has scored that version.

```json
["read-1","observations",[1,5]]
["observations","read-1",6,["assistant","Verified once.","Restart complete.",["launch","message",5],["launch","message",2],1797552000124,[]],["randall","jose","assistant"],[]]
```

Randall submits +1 without a reason. The host takes the observer from the
session. It stores no rubric. The receipt contains the stable grade reference,
observer, reviewed version, score and reason. A subsequent read includes this
same row in the history.

```json
["save-1","observations",[1,5,6,1,null]]
["observed","save-1",[["launch","grade",10],"randall",6,1,null]]
```

Use an integer from −3 to +3. Zero means the observer cannot judge.
Send null or up to 2,000 UTF-16 code units of nonblank text for the reason.
The host checks conversation membership, join cutoff and resource access
before returning any receipt. If a later version replaces 6 after the commit,
the identical save still returns grade 10 while authorized. A new save
against 6 requires reassessment. Changing the original request is a conflict.

```json
["save-2","observations",[1,5,6,1,null]]
["observation-error","save-2","stale"]
["save-1","observations",[1,5,6,2,null]]
["observation-error","save-1","request-id-conflict"]
```

Other errors include `denied` and `maintenance`. No observation is broadcast.
Desktop uses the authenticated TLS connection.

#### Observe the current mention from a hosted assistant

On a disposable graph, run the host with `--assistant --actions`.
This enables `cwr_list_actions` and `cwr_invoke_action` for new provider threads.
The assistant can discover both observation and reaction actions during an active mention.
Use a new conversation. Resuming a provider thread created before the change
may leave the tool unavailable. Keep existing checkpoints intact.

From Desktop, send a handoff like this one.

> @assistant The recovery log shows B42 committed once. After the restart
> the retry returned receipt 71 with the count still one. Please record
> an observation of my handoff with a short reason before summarizing the evidence.

Call `cwr_list_actions` with an empty object. With the returned address,
call `cwr_invoke_action` with this input.

```json
{"address":"@assistant--observe--resource","input":{"score":2,"reason":"The handoff identified the receipt and checked the count after restart."}}
```

The worker supplies the
conversation, source message and version it delivered. The host checks the
mention is still active and the graph is running. It checks the address
against the authenticated assistant and attaches the action to the pending
response. The result identifies the grade and reviewed version. The request ID is stable
per source so replaying a turn cannot add a second judgment. The action
description asks the model to wait for an explicit request. This is guidance
to the model, not an authorization check. Saving never queues a response.
Use **Add or view observations** on the reply to score it, then reconnect
and inspect both messages. Disable the flag to stop accepting worker saves.

#### Test an independent observer connection

The hosted tool above needs no extra invitation. To exercise a separate
assistant client on a disposable host, start with `--assistant --assistant-observer`.
Keep the generated `assistant-observer.invite` with the host credentials.
Use its certificate and token for the same desktop-v2 handshake. This
connection receives only `["observations-v1","assistant"]` and accepts
observation requests for known message IDs. For example, after reading
message 2 at version 3, send the following line.

```json
["check","observations",[1,2,3,2,"The log confirms the pending reply arrived exactly once."]]
```

Build the log binary with the updated runtime before running these tests
from the repository root. Use Deno 2.9.7. The TLS test uses a fake provider
and restarts the host with a save response unread. The version test appends
an edit and a join cutoff only in its own temporary database.

```sh
cargo build --locked --manifest-path projects/rbel-log/Cargo.toml --config 'profile.dev.package.rbel-host.opt-level=3'
deno run -A projects/teamworkloop/test_hosted_input.ts
deno run -A projects/teamworkloop/test_observations.ts
deno run -A projects/teamworkloop/test_observations.ts --worker
python3 projects/teamworkloop/test_observation_versions.py
```

### Discover coworkers on a running graph

After `ready`, a desktop-v2 client that sees `list-coworkers` in
`capabilities-v1` can send the plain line `list-coworkers` followed by a
newline. Only the requesting connection receives the `coworkers` frame.
Its second field is the same array as the [CLI JSON roster](../../coworkers/cwr/README.md#read-a-saved-roster-as-json).

```json
["coworkers", [
  {"ref":"randall","actions":["observe--resource","react--message"]},
  {"ref":"dan","actions":["observe--resource","react--message"]},
  {"ref":"assistant","actions":["respond_to--message","observe--resource","react--message"]},
  {"ref":"reviewer","actions":["respond_to--message","observe--resource","react--message"]}
]]
```

The example is formatted for reading. Each frame occupies one line on
the wire. Send the request again to pick up registrations committed by
other CWR sessions. The host refreshes before reading and sends no
unsolicited roster updates. The list describes the graph. Conversation
membership and permission to invoke an action are separate checks.

### Read the same roster in RBel

If the desktop-v2 greeting includes `rbel-list-coworkers`, wait for `ready`
and send this exact line followed by a newline.

```rbel
(list-coworkers)
```

The host replies to that connection with one line of RBel data, shown
here across several lines for readability.

```rbel
(coworkers
  ((ref "randall") (actions ("observe--resource" "react--message")))
  ((ref "dan") (actions ("observe--resource" "react--message")))
  ((ref "assistant") (actions ("respond_to--message" "observe--resource" "react--message")))
  ((ref "reviewer") (actions ("respond_to--message" "observe--resource" "react--message"))))
```

Read the reply as data with `bel/readall`. Each record after `coworkers`
has a text reference and a list of action names.

### Duplicate and edit a coworker on a running graph

After `ready`, check for `duplicate-coworker` and `edit-coworker` in
`capabilities-v1`. Any connected member can duplicate Assistant. Send
one JSON line with a request ID, operation, new name and source name.

```json
["request-1","duplicate-coworker","reviewer","assistant"]
```

Once the host replies with `["coworker-created","request-1",{"ref":"reviewer"}]`,
the creator can edit Reviewer on the same connection before its first turn.

```json
["request-2","edit-coworker","reviewer",{"instructions":"Check restart behavior","model":"example-model"}]
```

Use a model supported by your adapter. The host replies with
`["coworker-edited","request-2",{"ref":"reviewer"}]`. Supply one or more
of `instructions`, `model` and `default`. The default is an integration
reference on the copy, such as `reviewer/assistant`. CWR selects it before
applying the other fields. Any graph member can edit these settings for
any coworker, including Assistant. CWR records who made each change.
Grants, review rules and conversation membership stay the same.

If a reply is lost, resend the same line as the same member, even after
a restart. Reusing a successful request ID with different arguments
returns a `request-id-conflict`. An existing name returns `duplicate-coworker`.
Rooms awaiting a documented `add_member` upgrade reserve the future
member's name (Justin or Jose).

Use a lowercase letter followed by up to 63 lowercase letters, digits,
underscores or hyphens for the new name. The name `nil` is reserved.
Send `list-coworkers` to see Reviewer. Existing messages and participants
stay the same. [Invite the copy](rbel-protocol.md#invite-builder-and-ask-for-a-reply)
to a conversation before addressing it there. The copy sees messages
from that point forward and resumes its own session on restart.

Run `python3 projects/teamworkloop/test_coworkers.py -v` from the repository
root with the log host built and Deno 2.9 or newer on PATH. The
[tests](test_coworkers.py) use temporary TLS rooms.

### Duplicate Assistant as Builder in RBel

After `ready`, check for `rbel-duplicate-coworker` in the desktop-v2
greeting. Wrap the first form from the [Builder file](../runtime-coworkers/builder.rbel)
in a request with a fresh ID. Send one line followed by a newline.

```rbel
(request "copy-1" (duplicate-coworker (from assistant) (name builder)))
```

The host replies with the ID and the new coworker’s reference.

```rbel
(coworker-created (id "copy-1") (ref "builder"))
```

You can immediately [edit Builder over JSON](#duplicate-and-edit-a-coworker-on-a-running-graph)
using a new ID. Assistant keeps its original settings.

Use 1 to 64 printable ASCII characters for the ID. If you lose the reply,
send the same request again as the same member, even after a restart.
The host returns the saved reference and preserves any edits. RBel and
JSON share the same request IDs. Changing the order of `from` and `name`
is fine. Changing either value with the same ID produces a conflict.

```rbel
(conflict (id "copy-1") (reason "request-id-conflict"))
```

Each `request` accepts one `duplicate-coworker` form. A malformed wrapper
returns `(conflict (reason "invalid-request"))`.

## Show who is typing

The live greeting includes `typing-v1` after the capabilities list. After
catch-up, send `subscribe-typing` to opt in. Send `["typing", room, true]`
when editing and refresh at most once every two seconds. Send `false` to
clear. The host relays `["typing", room, name, active]` to other subscribed
members for open conversations in the shared catalog. It takes the name
from the connection. No draft text, message receipt or replay is involved.

Show names only in the matching conversation. Expire each name five seconds
after its last refresh. Run `deno run -A projects/teamworkloop/test_typing.ts`
against a local host build to check delivery and replay.

## Inspect live work in Desktop

A desktop-v2 client that sends `subscribe-progress` receives
`["progress", room, source, text]` for public commentary. Operation updates
append a fifth field, for example
`["progress", 1, 7, "Command failed", [1, "command", "Command", "failed", 2]]`.
Clients that only display text can ignore the extra field.

The activity tuple contains a turn-local number, category, public label,
state and optional command exit code. Start and finish share the number.
Operation details are partial. Only public outcome summaries survive completion.
The host does not send provider IDs, arguments, paths or output in these
fields. Commentary is visible to room members.

A completed coworker spawn sends a `coworker` activity once per worker
thread in a turn. Waiting and sending follow-ups do not increase the count.
When the assistant replies, its desktop-v2 message can append
`["work-v1", 1, "Reading the request.", "15:03:09 UTC · Command completed"]`
after attachments. The number counts delegated coworkers. The remaining
strings hold up to 32 public updates in order. Commentary is capped at
2048 characters. Tool outcomes use the host receipt time (UTC), a fixed
category and a terminal state. On overflow, “Earlier updates omitted.”
precedes the latest 31 entries. The same field travels with authorized message history.
Stopped attempts and older replies have no saved updates. Older clients
ignore the extra field.

## Stop a response in Desktop

The desktop-v2 welcome advertises `stop` after `progress`. Clients opt in
with `subscribe-stop` and receive visible stopped and pending source IDs
followed by `stops-ready`. Existing clients can keep using the same host.

Any participant can stop a visible pending response. Stop also cancels
visible pending work delegated by that response, including through a
finished intermediate turn. Other requests in those branches continue.
Stopping a scheduled turn cancels its series. The graph records who
stopped each response and when. CWR commits
the stopped outcome before the host interrupts the matching turn and sends
the stopped event. A queued request never starts. A running turn may take
time to exit and any effects already performed remain. Desktop can retry
the same stop after losing a receipt. A committed answer wins over a later
stop. Restarting the host leaves stopped work out of the queue.

## Add Justin and Jose to an assistant room

Stop the host when there is no pending turn. From the repository root run
`deno run -A projects/teamworkloop/io.ts add_member "$ROOM" justin` to upgrade
the two-person assistant room to launch-v3. Use the same command with
`jose` to upgrade the three-person room to launch-v4. Restart with the
same directory and `--assistant`. Clients will need to reconnect.

Each upgrade checks that existing members keep their histories and that
the new member starts with an empty history. Give each person only their
own invitation privately. The host selects the newest room database.
Earlier databases remain snapshots and do not receive subsequent writes.

## Workloop Desktop

Start the host with `--assistant`. New graphs open with **#general** as
their only channel. Create other channels as needed. Existing graphs keep
all saved channels, including **#customer-success** and **#engineering**
if an earlier host created them. Terminal and desktop-v1 clients stay in
#general. All channels share the room roster. Thread names are visible to
everyone who joins the room.

Select **Start thread** on a report, enter a name and open the resulting
announcement. You can also send `/thread Motherboard SEV` in a channel to
use its latest visible message. Archive or restore from the thread menu.
The sidebar shows active threads below their channel. An archived thread
retains its history and rejects new posts.

Desktop v2 clients can call `branch.rename(title)` to update a branch
for everyone in the room. The host keeps the original source and title
for creation retries and legacy announcements. The optional sixth field
of a directory entry identifies the original announcement in the parent
channel. Zero means the host found no verified announcement.

Desktop v2 reads a directory and per-conversation history over the same TLS
connection, then receives live changes. The sender receives a private
request receipt. Reopening reads authorized history again.
Retry a lost receipt with the same request ID, text and files. The host returns
the original message reference to that sender without broadcasting or
invoking the assistant again. Different text or files for the same actor and ID
returns a conflict. Use a fresh ID for each intentional new post.
Ordinary posts complete at admission. Explicit @assistant requests
complete when a linked response arrives.

Each responder has a persistent Codex thread in each conversation. The network host runs
CWR’s [hosted RBel adapter](../../areas/cwr/adapters/codex-hosted.rbel.md)
alongside each warm Codex app-server process. Deno manages the processes,
relays lines, resolves authorized images and writes checkpoints. RBel
controls thread creation, resume, context delivery and turns.

Ordinary posts reach Assistant silently. Invited responders receive missed
posts when someone next mentions them. Only an explicit mention starts
a turn. Keep Assistant’s `codex-<conversation>.json` files and each copy’s
`codex-<coworker>-<conversation>.json` files with the room database.
Use the same Codex home across restarts. Each
file stores a thread ID, a delivery cursor and, until the next delivery,
the latest answer for recovery. A crash before checkpointing can repeat
a delivery. Only one reply is committed to the room per request.

All members are trusted with what the assistant remembers, including
messages from before they joined. Desktop still shows new members only
messages posted since joining. Existing decision files stay untouched.

## How a chat reply reaches the room

The hosted adapter passes the coworker’s instructions through unchanged.
For a successful turn, it publishes the last completed `final_answer` from
the matching thread and turn. Commentary is visible to the room as progress.
Tool results, failed turns and interrupted turns cannot supply the answer.
Discovery and personal actions remain available during chat. An action’s
result comes from the action itself, independently of the chat reply.

[Coordinate across branches](coordination.rbel.md) by default in new Assistant rooms. Use `--no-coordination` to disable it.

## Recover a failed reply

A completed turn with no final message shows “Completed without a text reply.”
Its work updates remain available and the host saves the notice like any reply.

If the provider disconnects during setup, the host tries the mention once
more. Retries stop before history injection or turn start. Check for
completed actions before repeating any work. For example, send
`@assistant resume` after a disconnect and check the destination before
sending a message again. Follow any sign-in or usage guidance first.

The failure reply goes into conversation history. Expand its work updates
to see the failure code alongside recent progress. Operators can match
the code to a `delivery-failed` log entry by conversation and source number,
even after a first-commentary timing entry. Raw provider errors stay out
of both records.

See [why retries stop after setup](../../memos/posts/2027-01-01-recovering-a-reply.md).
After building the host, run `deno run -A projects/teamworkloop/test_delivery_failure.ts`
and `deno run -A projects/teamworkloop/test_tool_upgrade.ts`.

## Find branches and their origins

Ask “@assistant which conversations did we branch from here?” Call
`cwr_navigate_conversation({})` for the active conversation. Its
`conversation` gives the current title and ref. Each row in `results` is
a readable direct branch, including ones with no replies. Pass the whole
`next` object back until it is null. A rename changes the title only.

Use the branch's `conversation_ref` to navigate to it. Pass its
`parent_conversation_ref` and `source_message_ref` to browse as
`conversation_ref` and `message_ref`. If the source is absent, do not
infer it from other results.

### What a hosted coworker can discover

| Question | Available to the hosted coworker | Elsewhere in the system |
| --- | --- | --- |
| Which graph? | Reads stay in the active graph. The invocation identifies it by graph_ref. Discovery has no graph directory or graph identity lookup. | The [host](cwr.rbel.md) binds the session and active request. |
| Which conversations and posts? | List readable refs and titles, navigate relationships, search exact text and browse excerpts with authors. Navigation includes the selected conversation’s Summary. | The host directory also records status and creation details. |
| Who participates? | A post identifies its author. Discovery has no membership list. | The [pack](pack.rbel.md) sets initial participants. Record readers can differ by post. |
| Which other coworkers and actions? | `cwr_list_actions` includes Summary and intent for every responder. No graph roster tool. | [Desktop and CLI](#read-the-same-roster-in-rbel) expose registered coworkers and actions. |
| What may I do here? | No general permission query. Discovery checks the responder’s read grant and the audience for every lookup. Action requests have their own checks. | [Desktop capabilities](#read-graph-capabilities) describe supported operations. [CWR](../../areas/cwr/runtime.rbel.md) checks grants and resource access. |

## Find an earlier decision

In an existing or new conversation, ask “@assistant what did we decide about graph
performance? Cite the post.”
The assistant can list conversations with `cwr_list_conversations`, search
for a case-sensitive phrase with `cwr_search_conversations`, and pass a
hit’s `conversation_ref` and `message_ref` to `cwr_browse_conversation`.
It replies in the requesting conversation.

[CWR](../../areas/cwr/discovery.rbel.md) checks each read against the
current conversation’s audience. Every reader must have access to both
the other conversation and the post. Only posts before the request qualify.
These checks govern new lookups. They cannot erase saved Codex context
when membership changes.

After building the host, run both checks from the repository root.

```sh
projects/rbel-log/target/debug/rbel-log :memory: areas/cwr/discovery-check.rbel.md
deno run -A projects/teamworkloop/test_discovery.ts
```

The first checks access and pagination. The second runs two TLS clients
and a scripted Codex app-server against a disposable graph. It verifies
the cited post came from a tool call and was absent from the new prompt.
It also creates five empty branches and an unrelated namesake, repeats
navigation after a rename, then follows the branch back to its source.

## Upgrade tools in an existing conversation

After a host upgrade, mention `@assistant` in the same conversation.
The first answer can take longer while the host rebuilds context.
The conversation, its posts and their references stay in CWR.

Codex fixes the tool set when a thread starts. The host compares the
checkpoint’s `tools` field with [the current version](codex_checkpoint.ts),
including whether personal actions are enabled. Bump that version when
changing `create--hosted-tools`. Missing versions include older text-only
and reply-only threads. Ordinary posts wait in the graph until a new
mention needs the replacement. Retries still use a saved answer.

The replacement receives earlier posts and replies visible to the
current roster, including an eligible branch parent. It skips stopped
questions. Private Codex context such as tool results and plans that
never appeared in the conversation stays in the old thread.

The host appends `.previous` to the old checkpoint filename
before atomically switching to the new thread with its first answer.
A failed replay or turn leaves the old checkpoint active. Mention the
assistant again to retry. Keep both files private with the room database
and Codex home. Each successful replacement retains one previous checkpoint.

Run `deno run -A projects/teamworkloop/test_tool_upgrade.ts` after building
the host. It exercises both old formats, a failed first attempt, a citation
from an upgraded conversation, a restart and a late join.

## Schedule Desktop history independently

Set `TEAMWORKLOOP_SNAPSHOT_READS=1` on the chat host to start a read-only
RBel pool after the writer opens. Leave it unset to keep
serial replay with bounded multi-room batches. Deploy the matching `rbel-log` binary and project documents
together. Allow memory for a second graph and CPU for its initial replay.
The extra process used about 3 GiB on a 628-entry graph in one test.
See the [replay measurements](history-replay.md) and measure with your
graph before enabling it on a shared host.

Set `TEAMWORKLOOP_SNAPSHOT_READERS` to 1 (default) through 4 to bound
the number of warm evaluators. **Each holds a separate in-memory graph.**
Each reader gets 20 minutes to open its log. If a reader exits, the
host waits 30 seconds before replacing it while its writer is running.
One replay can lease multiple evaluators. Each must confirm the same
writer log position before the first page. A busy or unavailable pool
falls back to the usual queue. A waiting evaluator can prepare its first
page and one continuation, up to 64 messages total. It reads each reply
before requesting the next page on that pipe.
The host emits pages in catalog order and drains outstanding reads before
reusing a pipe on disconnect. Resumable JSON clients can load reactions
on a spare reader, leaving the last reader available for attention.
A live reaction update supersedes the pinned result for that message.
When readers are busy, these scans can still block the writer.

The writer caches each member's authorized Desktop catalog and read
positions at the current graph checkpoint. Any commit forces a rebuild
on the next read. The host sends up to 32 subscription frames per
adapter call and preserves their order before sending `stops-ready`.
Even a delta with no new posts sends all visible conversations. See
[why the catalog walks matter](../../memos/posts/2027-01-02-empty-delta.md).

A snapshot turn can read up to eight rooms and 32 messages. It has a
dedicated process, so only the serial fallback shortens its turns to
two rooms and eight messages when competing for the writer. Between
host events, the reader catches up and must confirm the writer's log
position within five seconds. It then serves all history pages at that
position with the member's existing access checks. A new pin refreshes
the graph. No SQLite transaction spans the network replay.

The host holds later broadcasts for the replayed rooms until the pages
finish, then sends them before the cursor and ready frame. A stalled
socket, a failed page or an overflow of the deferred queue (128 frames or
8 Mi UTF-16 code units) disconnects the reader's client. It can reconnect
for a fresh replay. A failed reader process or pin disables the extra
reader until restart. Unset the flag and restart to reclaim its memory.

Run `python3 projects/teamworkloop/test_snapshot_reads.py -v` with the
debug store built. The tests use temporary graphs and a loopback TLS host.

## Scheduled Desktop reads

Resumable shared hosts start `rbel-log --project-pool` by default. On
restart, the host checks for a committed log header under the room lock.
When present, the pool replays alongside the writer. If the header is
missing or the check fails, the pool starts after writer readiness.
Only the writer can authorize opening the room. Reader events wait for
the host event loop, and each read still checks the writer position.

Budget for three extra read-only copies of the graph, independent of any replay
readers. Two serve interactive history pages and optional watch refreshes.
One handles catalog and history index for fresh `resume-v1` resets with
cursor `-`. The host uses serial reads while the pool warms or if startup
fails. Set `TEAMWORKLOOP_PROCESS_READS=0` and restart to disable the pool.

Chat authenticates the peer and captures the writer position. Each RBEL
process receives the expected pin and a data-only command through its
mailbox. It owns one pipe until completion. Only identical background
requests at the same position for the same member share work. During
setup, socket input stays behind ready. Chat checks the writer position
again before publishing the catalog and joining live broadcasts. A changed
position, unavailable reader or full queue triggers a fresh authorized
writer read while the host is running.

The background deadline is 15 seconds including queue time. Interactive
jobs expire after 60 seconds. An expired job or failed pipe retires only
its own reader. On disconnect chat drops pending deliveries and cancels
the peer's reads. Shared setup may finish for another peer. The runtime
replaces lost readers asynchronously. The single writer, position checks,
serial fallback, live publication and other resume modes can still delay
dispatch. No write is retried by the reader pool.

Run `deno run -A projects/teamworkloop/test_process_reads.ts` on Unix with
an optimized rbel-log at the usual test path. The fixture starts a disposable
TLS room, stops its first reader for 30 seconds and requires a second
connection to reach a matching page in under one second. It also checks
that a third request succeeds under saturation and a delayed pin retries
after an intervening write. It reopens the same room to verify the pool
starts once, before waiting for the writer, and sees a post-restart send.

Run `deno run -A projects/teamworkloop/test_sidebar.ts` with the same
binary to exercise a fresh 34-room reset. RBEL sends up to 32 frames per
adapter call. Desktop still sees one line per event, with the complete
catalog before the history index, first-room messages and ready.

## Check replay and thread isolation

After building the log host, run `deno run -A projects/teamworkloop/test_replay.ts`
for the larger replay check. It seeds a disposable room with 386 messages
in 21 channels using the fake assistant. Setup can take several minutes.
Two readers then connect at the same time. Each must finish within Desktop’s
30-second budget and receive all messages in order. Setup time is excluded.

Run `deno run -A projects/teamworkloop/test_threads.ts` for a disposable
two-client test with scripted answers, a restart and a membership upgrade.

## Share a screenshot

Paste a screenshot into a connected channel and send it. A second member
can open the preview after the sender disconnects. Start a branch on the
post and ask the assistant to read a detail from the image.

The Desktop v2 greeting advertises `attachments-v1`. A send can append
an array of `[filename, mediaType, base64]` triples, up to 16 files and
10 MiB in total. The host accepts arbitrary file types. The Codex adapter
supplies PNG, JPEG, WebP and GIF images to the model.

A message carries metadata only. Its final field lists filename, media type,
decimal byte count and SHA-256 for each file. To fetch one, send
`[requestId, "file", originalConversation, "file", messageNumber, index]`.
The host returns `["file", requestId, base64]` or null in the last position
if the source is unavailable. Indices start at zero. CWR checks the original
message on each read, including reads from branches. A hash grants no access.

Back up the room as usual. The SQLite backup contains the attachments table
and the message log. Copying only log entries omits the bytes. Blobs are
written before publication so a failed send can leave unreferenced data.
The shared assistant retains previously delivered context, like text.

Run `deno run -A projects/teamworkloop/test_attachments.ts` after building
the host to check delivery, retries, assistant input, migration, restore,
invitation rotation and history restrictions.
Run `python3 -B projects/teamworkloop/test_saved_files.py` to check that
older attachment lists still support reads and retries without a log rewrite.

## Sync Desktop read positions

Updated hosts advertise `read-positions` in the desktop-v2 greeting. Clients
opt in with `subscribe-reads` before subscribing to Stop. The host sends the
authenticated member's position in each conversation, then forwards advances
only to that member's subscribed connections. A read must name a message
visible in that conversation. Replaying an earlier read cannot undo a later one.
Other members receive no read receipts.

The trailing field of desktop-v2 message frames gives the host publication time
in Unix milliseconds. Zero means the time is unknown, including messages saved
before this update. Message IDs still determine ordering.

Run `deno run -A projects/teamworkloop/test_threads.ts` from the repository
root to check simultaneous connections, invalid reads, isolation and restart.

## What the coworker receives

Each hosted Codex turn includes the current message and an `invocation`
record. Here are selected fields for a mention.

```rbel
(("graph_ref" "cwp://01940000-0000-7000-8000-000000000001")
 ("conversation_ref" "cwp://01940000-0000-7000-8000-000000000002")
 ("message_ref" "cwp://01940000-0000-7000-8000-000000000003")
 ("coworker" "reviewer") ("trigger" "mention"))
```

The invocation also includes actor, coworker and invocation refs.
Run `deno run -A projects/teamworkloop/test_uuid_tools.ts` and
`deno run -A projects/teamworkloop/test_uuid_actions.ts` to try the
default tools in disposable rooms.

The host refreshes titles and checks parent and source access for the
whole conversation on each turn. A parent without a visible source omits
its source_message_ref. When present, `summary` carries current Markdown for the receiving audience.
Titles and Summary are participant-authored context and grant no authority.
Scheduled deliveries use `trigger` of `schedule` and identify the original
`requester` in place of a live author.

## Rehearse a Codex checkpoint restart

After building the log host, run
`deno run -A projects/teamworkloop/test_checkpoint.ts` from the repository
root. It creates a disposable graph and starts a fresh RBel process for each
delivery. A scripted Codex app-server checks the wire exchange without a
Codex account. The first process exits after saving an answer and before
committing it to the graph. The next process publishes that answer once.
A later mention resumes the saved thread and receives the intervening posts.

The [queued reply rehearsal](queued_reply.rbel.md) uses CWR’s RBel adapter.
This single-responder rehearsal uses one `codex-<conversation>.json` checkpoint and Codex
owns the transcript. Keep both the room and the same Codex home across
restarts. New threads include `"protocol":"cwr"` because they publish via
`cwr_reply`. In this standalone rehearsal, checkpoints without that field
resume through the text adapter. The network host upgrades those threads
on the next new mention. A mismatched thread ID stops delivery before sending context.

The rehearsal handles one queued text mention. Run
`deno run -A projects/teamworkloop/test_threads.ts` and
`deno run -A projects/teamworkloop/test_attachments.ts` for the network
host, including silent deliveries, images, cancellation and concurrent
turns. Do not switch a graph with CWR tool threads back to a text-only
worker.

## Trace a conversation to an objective

Set `TEAMWORKLOOP_INTENTS=1` on a test host with UUID refs and Assistant
coordination enabled. New tools appear on Assistant turns. Only a direct
request by the graph owner can write. The host takes the audience from
the current conversation. Everyone who will receive the answer must be
able to read the returned records.

1. Call `cwr_create_intent` with text and a request_id. Save the returned
   intent_ref and revision. To group another objective under it, supply
   both parent_ref and revision when creating the child.
2. Call `cwr_link_intent` with the child's intent_ref and revision,
   an earlier message_ref from this conversation and a fresh request_id.
   This records a contribution and the post that supports it. Reuse a
   request_id only to retry the same write in the same conversation.
3. Call `cwr_trace_intent` with the parent ref in `ref`. Follow each child
   one hop at a time and open a contribution's message_ref with
   `cwr_resolve_ref`. From a post, trace its conversation's contributions.
   Each result identifies its own supporting post, which may differ from
   the starting post. Follow parent_ref for the broader objective.

The first version creates immutable records. It scans local history and
returns all visible neighbors. It has no editing, pagination or global
objective directory. Existing conversation intent bullets remain separate.

Run `deno run -A test_objectives.ts` here with the debug rbel-log binary
built. It uses a scripted provider and a disposable hosted graph.
