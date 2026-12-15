# Talk in the launch conversation

Randall and Dan can join from separate terminals. One host runs CWR and
keeps the SQLite log. Each terminal shows the saved conversation, then
prints new messages as they arrive. The conversation stays open when
someone leaves.

## Start the host

Use Python 3.11 or newer on macOS or Linux. The host also needs OpenSSL
and the repository development shell. From the repository root run

```sh
cargo build --locked --manifest-path projects/rbel-log/Cargo.toml \
  --target-dir projects/rbel-log/target --config 'profile.dev.package.rbel-host.opt-level=3'
export ROOM="$HOME/.teamworkloop-launch"
python3 projects/teamworkloop/chat.py host "$ROOM" --bind 192.168.1.20
```

Replace the example address with the host's private IP on a trusted network.
Both computers need to reach that address on TCP port 8142. For a test on
one Mac, omit `--bind` and connect to `127.0.0.1`. To override the port, add
`--port NUMBER` to all three commands that run chat.py.

The first start creates a new private directory. Give each person only
their own `.invite` file through a private channel. Anyone with that file
can join as that person and read the whole conversation. Keep the host
key and plaintext SQLite log on the host. Each invitation includes the
TLS certificate for this room, valid for 30 days. This demo has no
certificate renewal or individual invitation revocation.

## Join

The client only needs Python, a copy of `chat.py` and its invitation.
For example, Randall can run this on the host in a second terminal

```sh
python3 projects/teamworkloop/chat.py join 192.168.1.20 "$HOME/.teamworkloop-launch/randall.invite"
```

Dan can run this from the folder containing his two files

```sh
python3 chat.py join 192.168.1.20 dan.invite
```

Type a line and press Return. A line with your name appears after the
host commits your message. Use up to 1,000 printable characters per line.
Press Ctrl-C to leave. Send another message from the other terminal, then
rejoin to see it. Restart the host with the same directory to reopen
the log. If disconnected during a send, check history before resending.
Each new line counts as a separate request.

## Check the demo

After building the host, run `python3 projects/teamworkloop/test_chat.py`.
It uses a temporary directory, a loopback TLS listener and two separate
clients. It checks rejected invitations, concurrent sends, ordering,
reconnection and recovery. The [CWR project](cwr.rbel.md) handles
authorship and reads. The Python host serializes sends and joins so a
reader cannot miss a message between history and live delivery.

This is the two-person part of the [launch milestone](INTENT.md). Each
join reads the complete history, so use a short demo conversation.

## Leave work with the Studio

For an assistant room, start a **new** directory on a Mac that stays
awake. Sign in to Codex there first. From the built checkout run

```sh
python3 -B projects/teamworkloop/chat.py host "$HOME/.launch-assistant" --assistant --port 18142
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
ask questions and see the answers. Only the addressed line and the three
repository excerpts in [assistant.py](assistant.py) are supplied as the
question and project context. Each turn starts a fresh read-only Codex
process with shell tools, apps, plugins, multi-agent work and web search
disabled. The assistant uses the host's Codex account. Only invite people
you trust with the room history, excerpts and use of that account's quota.

CWR commits the question and response request together. The worker checks
pending work on startup and after each mention. An interrupted inference
can run again. A committed reply closes the request and links to its
source. A failed Codex command produces a visible failure reply, so retry
with a new mention. Run `python3 projects/teamworkloop/test_assistant.py`
to test interruption, offline completion and restart with a local fixture.

## Add Justin to an assistant room

Stop the host when there is no pending turn. Run
`python3 projects/teamworkloop/add_justin.py "$ROOM"` from the repository
root, then restart the same host with `--assistant`. Connected clients
will need to rejoin. The migration creates `launch-v3.sqlite` and verifies
both original histories before writing `justin.invite`. The host selects
the new log when that invitation exists. Keep it in the room directory.

Randall and Dan keep their invitations and full history. Justin can read
messages sent after he joins the membership list and ask the assistant
questions. Give him his invitation privately. The old log remains a
snapshot and does not receive subsequent writes.
