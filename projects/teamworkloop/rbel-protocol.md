# Use RBel with a running graph

Connect with the same TLS certificate and invitation as Workloop Desktop
Graph. Send `cwr-rbel-v1`, a space, the invitation token and a newline.
Read the greeting, conversations and messages through `(ready)`. The
[TypeScript client](remote.ts) does this when it connects.

Build the [host](README.md#start-the-host) and upgrade it before switching
clients. A host can serve RBel and desktop-v2 connections at the same time.
Each connection keeps its own format for replies, history and live updates.

## Create a channel

Send one form per line. Use a new request ID for each operation. A retry
uses the same ID on the same graph as the same member.

```rbel
(request "channel-1" (create-channel (name "#design")))
```

The sender gets a `conversation` event with the ID and the saved row.
Other connected members receive the update without the sender’s ID.

## Duplicate Assistant and edit the copy

Take the first two forms from the [Builder file](../runtime-coworkers/builder.rbel)
and wrap each in a request. Wait for each reply before sending the next
request. The session supplies the member.

```rbel
(request "copy-1" (duplicate-coworker (from assistant) (name builder)))
```

The host returns the copy’s reference.

```rbel
(coworker-created (id "copy-1") (ref "builder"))
```

Builder can be edited immediately.

```rbel
(request "edit-1" (edit-coworker (name builder) (instructions "Run the tests after each change.")))
```

The host confirms the edit.

```rbel
(coworker-edited (id "edit-1") (ref "builder"))
```

Send the final form on its own for the [current roster](README.md#read-the-same-roster-in-rbel).

```rbel
(list-coworkers)
```

The [disposable graph test](test_rbel_protocol.py) runs the file, retries
the copy, checks the saved instructions, exchanges a multiline message with
a terminal and creates a channel.

## Invite Builder and ask for a reply

Creating Builder leaves existing conversations alone. In a room with the
assistant worker enabled, invite Builder to one conversation by its number.

```rbel
(request "invite-1" (invite-coworker (name builder) (conversation 1)))
```

Wait for the invitation receipt. Reusing the request ID with the same
coworker and conversation returns the original receipt after a restart.

```rbel
(coworker-invited (id "invite-1") (ref "builder") (conversation 1))
```

Start the message with the coworker's name. Each reply has its own
author and links back to the message that requested it.

```rbel
(request "ask-1" (send-message (conversation 1) (text "@builder Review the change.")))
(request "ask-2" (send-message (conversation 1) (text "@assistant What would you test?")))
```

Builder sees messages from the invitation onward. Earlier messages keep
their original readers. In another channel or branch, `@builder` is an
ordinary message until someone invites Builder there too.

The first invitation to conversation 1 moves the room directory to
a separate graph resource. Its original readers keep access. Use a host
with invitation support when reopening that graph. Older hosts would
look for the directory in conversation 1 and miss existing channels.

The worker handles one turn at a time in each conversation. Each responder
resumes its own Codex session and can read the other's published replies.
Scheduled turns and the optional personal observation tools still belong
to Assistant.

Run `python3 -B projects/teamworkloop/test_invite.py -v` from the repository
root with the log host built. The test uses simulated Codex and a temporary
graph.

## Work with messages and branches

The examples use conversation 1 and message 5. Replace those numbers
with references from your graph. The [adapter](graph_protocol.ts) lists
the request fields and the names on each event. Incoming events can
arrive while a request is outstanding.

Send `(subscribe-reads)` before using `read-through`. To stop a reply
when workers are enabled, send `(subscribe-stop)` and wait for
`(stops-ready)` before using `stop`. The host ignores these requests
until you subscribe on the same connection.

| Action | Example |
| --- | --- |
| Send | `(request "m" (send-message (conversation 1) (text "Ready")))` |
| Read a file | `(request "f" (read-file (conversation 1) (message 5) (index 0)))` |
| Create a branch | `(request "b" (create-branch (parent 1) (source 5) (title "Plan")))` |
| Rename | `(request "n" (rename (conversation 2) (title "Next steps")))` |
| Archive | `(request "a" (archive (conversation 2)))` |
| Restore | `(request "r" (restore (conversation 2)))` |
| Mark read | `(request "s" (read-through (conversation 1) (message 5)))` |
| Stop a reply | `(request "x" (stop (conversation 1) (message 5)))` |
| Read reactions | `(request "r" (read-reactions (conversation 1) (message 5)))` |
| React to a message | `(request "a" (react (conversation 1) (message 5) (operation "add") (emoji "👀")))` |
| Remove your reaction | `(request "b" (react (conversation 1) (message 5) (operation "remove") (emoji "👀")))` |
| Read observations | `(request "o" (read-observations (conversation 1) (message 5)))` |
| Save a score for version 6 | `(request "g" (observe (conversation 1) (message 5) (version 6) (score 1)))` |

Use `(subscribe-progress)` and
`(subscribe-typing)` to follow activity. A typing update looks like
`(typing (conversation 1) (active t))`. Send `false` when typing ends.

## Read the data

Read forms as data. Keep each frame on one line. Strings use double quotes.
Escape a quote or backslash with a backslash. A multiline string can use
`(text "first" lf "second")`. The `cr` and `lf` parts preserve carriage returns
and line feeds separately.

The existing client data format uses `(array ...)` and
`(object ("key" value) ...)`. The values `t`, `false`, `null` and `""` are
distinct. Graph requests accept integer IDs.

## Talk directly to the store

Use the matching host binary, documents and adapter together. On their
private pipes, a command starts with the operation name. Lists use plain
parentheses, including `()` for an empty list. Integers travel as decimal
digits. Private fractions and exponents also use bare tokens. The host
reads them as exact values and writes terminating decimals. The Deno
adapter rejects unsafe integers and decimals whose value changes when
JavaScript prints them again. For example, `0.10` can return as `0.1`,
but `1e-400` would become zero and is rejected.
The RBel reader keeps editable unary integers through magnitude
65,535 and returns compact integers for larger values. A quoted ID stays
text. Saved room timestamps retain their older spelling for replay.
The [TypeScript](wire.ts) and [Rust](../../coworkers/rbel-bootstrap/wire.rs)
readers treat the input as data.

A fresh store sends `(ready)`. Wait for it before sending any command.
Read one reply per command. This example uses a disposable room.

| Command | Reply |
| --- | --- |
| `(catalog-read)` | `(conversations (1 "#general" 0 0 "open" 0))` |
| `(history (member "dan") (conversation 1))` | `(messages)` |
| `(history-page (member "dan") (conversation 1) (offset 0))` | `(history-page 0)` |

For `history-page`, start at offset zero. The first reply field gives
the next offset, or zero for the final page. The remaining fields are
up to 32 ordinary message rows. Offsets count visible messages in one
append-only conversation for the same member.

Store callers can request a bounded page across adjacent conversations.
For example, `(history-pages (member "dan") (conversations (1 2)) (offset 0) (limit 8))`
can return `(history-pages (1 0) (2 0))` for two empty rooms. Each group
starts with the conversation ID and next visible offset, followed by its
message rows. Only the first requested room uses the supplied offset. A
positive next offset ends the turn. Continue there, or at the first room
without a group when all returned groups are complete.

Desktop uses `(history-turn (member "dan") (conversations (1 2)) (offset 0) (mode "normal"))`.
The reply carries a continuation followed by the same page groups.
For two empty rooms it is `(history-turn (() 0) (1 0) (2 0))`.
An empty list of pending rooms finishes the task. Otherwise supply the
pending rooms and offset on the next turn, even if that offset is zero.

RBel partitions the visible catalog into tasks of up to eight rooms.
It allows 32 messages per normal turn. When the writer is alternating
with other work the host signals `"busy"` and RBel limits that turn to
two rooms and eight messages. Each turn checks access at one checkpoint.
For snapshot replay the host checks every leased reader's `(pin)` against
one writer log position before dispatch. Readers may finish out of order.
Desktop receives the groups in catalog order.

The host takes the member from the authenticated connection. After
message 9 appears in conversation 2, the host can send
`(read-through (member "dan") (conversation 2) (message 9))`.
The store returns `(read-position 9)` if it advances to 9. Field order
does not matter for `history`, `history-page`, `history-pages`, `history-turn`, `read-position`, `read-through` and `stop`.
Other commands such as `send` still take positional arguments.

Older releases greeted direct tools with `["ready"]` or `(array "ready")`.
The new store rejects those command formats. See the
[Python fixtures](store_wire.py) and [read checks](test_rosters.py).

## Other connections

- The terminal sends `terminal-rbel-v1` and the token, then one RBel text
  value per message. The host sends RBel arrays for history and new posts.
- The chat host, store, I/O adapter and hosted worker exchange RBel data.
  Worker deliveries name the checkpoint, model, instructions and context.
  Codex still receives JSON-RPC. Its message text and conversation discovery
  results contain RBel.
- The status tool and [release operator](switch.py) read RBel status from
  `s.rbel` and control replies from `c.rbel`. They connect to the older
  `status.sock` or `control.sock` only when the RBel socket is missing
  or refuses the connection. They never resend a command after a bad reply.
  Control commands stay binary and exit still returns `exiting`.
  For RBel output from the status tool, put `--rbel` before the room path.
  The [graph CLI](../../coworkers/cwr/README.md#run-a-file-of-rbel-requests)
  accepts the flag after the database path.

Existing invitations, saved graphs, checkpoints, recovery files and JSON
diagnostics retain their formats. Keep JSON Schema checks where an adapter
reads or writes a JSON contract, such as an invitation or a Codex request.

The [native host](../../coworkers/rbel-bootstrap/native.rs) passes RBel
values directly to the reader and writer. For example, the store gives
the writer `("ready")` and the host reads `(ready)` back as `("ready")`.
Neither step serializes JSON. RBel uses `nil` for both empty text and
an empty list. In an outgoing field, `empty-list` selects `()` and `nil`
selects `""`. The private reader returns those same values and keeps
`null` as a separate symbol. A nonempty list starts with its first item
at every depth. For example, `(messages ("dan" "hello"))` becomes
`("messages" ("dan" "hello"))` in RBel.

Rebuild the log binary and update the host documents together. The
private readers accept ordinary lists and bare numbers. Tagged arrays,
objects and numbers are reserved for the public data format.
