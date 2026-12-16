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
host commits your message. Use up to 1,000 printable characters per line.
Press Ctrl-C to leave. Send another message from the other terminal, then
rejoin to see it. Restart the host with the same directory to reopen
the log. If disconnected during a send, check history before resending.
Each new line counts as a separate request.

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
awake. Sign in to Codex there first. From the built checkout run

```sh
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
example, ask `@assistant What does the homepage say about retries?`
Wait for the line with your name before disconnecting. Both people can
ask questions and see the answers. The assistant receives the addressed line, three
repository excerpts and, after channel setup, shared context as described below.
By default each turn starts a fresh read-only Codex
process with shell tools, apps, plugins, multi-agent work and web search
disabled. The assistant uses the host's Codex account. Only invite people
you trust with the room history, excerpts and use of that account's quota.

CWR commits the question and response request together. The worker checks
pending work on startup and after each mention. An interrupted inference
can run again. A committed reply closes the request and links to its
source. A failed Codex command produces a visible failure reply, so retry
with a new mention. Run `deno run -A projects/teamworkloop/io.ts test_assistant`
to test interruption, offline completion and restart with a local fixture.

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
Retry a lost receipt with the same request ID and text. The host returns
the original message reference to that sender without broadcasting or
invoking the assistant again. A different text for the same actor and ID
returns a conflict. Use a fresh ID for each intentional new post.
Ordinary posts complete at admission. Explicit @assistant requests
complete when a linked response arrives.

By default the assistant still uses one Codex CLI process per turn.
To try a continuing thread, set TEAMWORKLOOP_CODEX_SOURCE to an absolute
path to the trusted rbel-desktop checkout (tested at a1bb5f42), RBEL_WASM
to its compiled Wasm file, and optionally TEAMWORKLOOP_CODEX_MODEL to a
model supported by the host account. Put deno and codex on PATH. This
development mode uses the checkout's Hello Assistant app-server adapter
and the host's Codex configuration. Use an isolated test room and review
the host's configured integrations before sharing it.

Switching conversations resets the optional continuing worker. The host
rebuilds context from the log on each mention. It uses the latest member's
history because this room only adds members, in order, to all channels.
That history is the intersection everyone can read. A different membership
model would need an explicit intersection.

On a turn where the model identifies clear agreement, the host records
the decision in `decisions/<conversation>-<message>.json` under the room
directory. The model receives up to 60 recent visible decisions, 25 local
or linked messages and 12 keyword matches, prioritizing the same channel.
It should cite the record and flag conflicting evidence. The model decides
what counts as agreement. Check the files before relying on that judgment.
The host only runs the model on an explicit mention. Keep the decision
directory private alongside the log.

Run `deno run -A projects/teamworkloop/test_threads.ts` for a disposable
two-client test with scripted answers, a restart and a membership upgrade.
