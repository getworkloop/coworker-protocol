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
