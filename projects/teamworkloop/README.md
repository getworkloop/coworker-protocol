# Talk in the launch conversation

Randall and Dan can join from separate terminals. One host runs CWR and
keeps the SQLite log. Each terminal shows the saved conversation, then
prints new messages as they arrive. The conversation stays open when
someone leaves.

The [RBel program](chat.rbel.md) handles chat, membership and assistant
work. [io.ts](io.ts) runs the named RBel document with the local log
binary and supplies TLS, filesystem, SQLite and process operations.
Run it only from a trusted checkout. It has full local permissions.
The host accepts the existing invitations and supports both Desktop protocols. Update any launch scripts to use the new host command.

See [channels and threads](channels-and-threads.md) for the connected Desktop workflow.

## Start the host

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
one JSON object. The graph is identified by its resolved room path and the
host instance by a UUID that changes on restart.

- `durableJobs` includes both `activeMentions` and `queuedMentions`.
- `activeSlots` includes active mentions, ordinary deliveries and
  `interruptedSlots` still awaiting worker results. `waitingDeliveries`
  counts conversations with ordinary deliveries waiting to start.
- `pendingWritesAtConnect` counts potentially mutating store requests awaiting
  acknowledgement when the operator connects. The host samples the other
  counts between events, after store replies, so `pendingWrites` is zero
  at that point. A blocked store can delay the sample.

A running host can accept work immediately after a snapshot. Even all zeros
do not authorize a restart. An unavailable host or a five-second timeout
returns a nonzero exit code and leaves the host alone.

Run `deno run -A projects/teamworkloop/test_status.ts` to exercise two
disposable hosts and a fake assistant.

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

These events omit addresses, identities, tokens, and message contents.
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
Desktop sends multiline text directly. The host accepts JSON frames up to
16 Mi UTF-16 code units and preserves the complete reply.
Press Ctrl-C to leave. Send another message from the other terminal, then
rejoin to see it. Restart the host with the same directory to reopen
the log. If disconnected during a send, check history before resending.
Outside paste mode each line starts a separate request.

## Check the demo

After building the host, run `deno run -A projects/teamworkloop/io.ts test_chat`.
It uses a temporary directory, a loopback TLS listener and two separate
clients. It checks rejected invitations, concurrent sends, ordering,
reconnection and recovery. The [CWR project](cwr.rbel.md) handles
authorship and reads. The [RBel host](chat.rbel.md) serializes sends and joins so a
reader cannot miss a message between history and live delivery.

This is the two-person part of the [launch milestone](INTENT.md). Each
join reads the complete history, so use a short demo conversation.

Run all three checks with no live room or Codex account required.

```sh
for test in test_chat test_assistant test_recovery; do
  deno run -A projects/teamworkloop/io.ts "$test" || exit 1
done
```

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

CWR commits the question and response request together. Up to four conversations
can run concurrently. Within a conversation, requests run in order.
Each provider event resets a 30-minute inactivity timer. Live commentary
appears in the terminal and on subscribed Desktop connections through
`onProgress`. Only final answers enter the conversation history.
The worker checks
pending work on startup and after each mention. An interrupted inference
can run again. A committed reply closes the request and links to its
source. A failed Codex command produces a visible failure reply, so retry
with a new mention. Run `deno run -A projects/teamworkloop/io.ts test_assistant`
to test interruption, offline completion and restart with a local fixture.

## Stop a response in Desktop

The desktop-v2 welcome advertises `stop` after `progress`. Clients opt in
with `subscribe-stop` and receive visible stopped and pending source IDs
followed by `stops-ready`. Existing clients can keep using the same host.

Only the original requester can withdraw a pending response. CWR commits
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

Start the host with `--assistant`. The first Desktop v2 connection adds
**#customer-success** and **#engineering** beside the original **#general**.
Terminal and desktop-v1 clients stay in #general. All channels share the
room roster. Thread names are visible to everyone who joins the room.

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

Each conversation has a persistent Codex thread. The network host runs
CWR’s [hosted RBel adapter](../../areas/cwr/adapters/codex-hosted.rbel.md)
alongside each warm Codex app-server process. Deno manages the processes,
relays lines, resolves authorized images and writes checkpoints. RBel
controls thread creation, resume, context delivery and turns.

Ordinary posts enter the thread silently. Only an explicit mention starts
a turn. After a restart the host resumes the thread and delivers any missed posts on
the next delivery. Keep the room’s `codex-<conversation>.json` files
with its database and use the same Codex home across restarts. Each
file stores a thread ID, a delivery cursor and, until the next delivery,
the latest answer for recovery. A crash before checkpointing can repeat
a delivery. Only one reply is committed to the room per request.

All members are trusted with what the assistant remembers, including
messages from before they joined. Desktop still shows new members only
messages posted since joining. Existing decision files stay untouched.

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

## Rehearse a Codex checkpoint restart

After building the log host, run
`deno run -A projects/teamworkloop/test_checkpoint.ts` from the repository
root. It creates a disposable graph and starts a fresh RBel process for each
delivery. A scripted Codex app-server checks the wire exchange without a
Codex account. The first process exits after saving an answer and before
committing it to the graph. The next process publishes that answer once.
A later mention resumes the saved thread and receives the intervening posts.

The [queued reply rehearsal](queued_reply.rbel.md) uses CWR’s RBel adapter.
The room still owns one `codex-<conversation>.json` checkpoint and Codex
owns the transcript. Keep both the room and the same Codex home across
restarts. New threads include `"protocol":"cwr"` because they publish via
`cwr_reply`. Existing checkpoints lack this field. Those threads resume
through the RBel text adapter because their original tool set lacks
`cwr_reply`. A mismatched thread ID stops delivery before sending context.

The rehearsal handles one queued text mention. Run
`deno run -A projects/teamworkloop/test_threads.ts` and
`deno run -A projects/teamworkloop/test_attachments.ts` for the network
host, including silent deliveries, images, cancellation and concurrent
turns. Do not switch a graph with CWR tool threads back to a text-only
worker.
