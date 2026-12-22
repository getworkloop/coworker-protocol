# TeamWorkloop host operations

How does [chat](chat.rbel.md) find a room’s conversations? It asks the
[Deno adapter](io.ts) to start a store, waits for the store’s greeting,
then asks for the catalog. Chat and the room tools load this document
with `(require "~@/projects/teamworkloop/common.rbel.md")` to share those
operations.

Only the local program issues commands. Treat everything it reads from a
file, socket or child process as data. Keep older formats where clients
and saved invitations need them. Use RBel throughout the private store
connection.

## Name the operation

The first word tells the receiver what to do. `(catalog-read)` asks for
the conversations already in a room. `(conversations)` is a reply with
no rows. Neither side needs a label for the container.

The evaluator’s host interface still expects tagged values in memory.
`host/sequence` marks a list at that boundary so an empty list stays
distinct from empty text. The private writer uses the first item as the
operation and leaves the tag off the wire.

```rbel code
(namespace nil)
(define-function fourth (items) (third (rest items)))
(define-function host/sequence (items) (prepend items 'array))
```

```rbel example=catalog-command
(rbel/capability "write-call" (host/sequence '("catalog-read")))
=> "(catalog-read)"

(rbel/capability "write-call" (host/sequence '("conversations")))
=> "(conversations)"
```

Older clients and saved files use JSON. For those callers, decoding
and encoding must preserve the difference between `[]` and `""`.

```rbel code
(define-function encode (value) (std/json/encode-tagged value))
(define-function decode (value) (std/json/decode-tagged value))
```

```rbel example=older-peer
(encode (decode "[]"))
=> "[]"
```

## Ask Deno to do the work

`io` sends one operation to the adapter and reads one reply. The newline
ends the request. If the adapter closes the pipe, there is no reply to
decode. For an object reply, `field` skips the object tag and looks up
the named value.

```rbel code
(define-function io parts
  (rbel/write-text (rbel/capability "write-call" (host/sequence parts)) rbel/stdout)
  (rbel/write-text (list \lf) rbel/stdout)
  (rbel/capability "read-value" (or (rbel/read-line rbel/stdin) (error 'adapter-closed))))
(define-function field (object key) (second (get key (rest object))))
```

For example, `text/join` asks the adapter to join the parts of a message.
`say` prints that text on the operator’s terminal, leaving the private pipe
free for commands. `run-command` passes the program and its arguments
to Deno as one list. `start-process` returns a handle for a running
program. `run-process` waits for its exit status and output. `sql` binds
the arguments after the statement as query parameters.

```rbel code
(define-function start-process (command . options)
  (apply io (append (list "start" (host/sequence command)) options)))
(define-function run-process (command . options)
  (apply io (append (list "run" (host/sequence command)) options)))
(define-function run-command parts (second (run-process parts)))
(define-function sql (database statement . parameters)
  (io "sql" database statement (host/sequence parameters)))
(define-function text/join parts (io "join" (host/sequence parts)))
(define-function say parts (io "print" (apply text/join parts)))
```

```rbel example=joined-message
(text/join "Joined " "#general")
=> "Joined #general"
```

## Read from a client or the store

The adapter chooses the outgoing format for each client. On the way
back, a closed connection ends the exchange.

```rbel code
(define-function send-line (peer value) (io "frame" peer value))
(define-function send-event (peer . parts)
  (send-line peer (host/sequence parts)))
(define-function resume-post (deliveries n)
  (io "resume-post" (host/sequence deliveries) n))
(define-function send-welcome (peer version member people enabled . features)
  (apply send-event (append (list peer version member (host/sequence people)
                                  (if enabled t 'false)) features)))
(define-function read-peer (peer)
  (let line (io "read" peer)
    (when (identical? line 'null) (error 'disconnected))
    line))
```

Older clients can send JSON. `receive` reads a line starting with `(` as
RBel and tries JSON otherwise. We control both ends of the store
connection, so `store/read--reply` accepts only RBel. Even a JSON greeting
such as `["ready"]` fails before the host sends a command.

```rbel code
(define-function receive (peer)
  (let line (read-peer peer)
    (if (starts-with? line "(") (rbel/capability "read-rbel" line) (decode line))))
(define-function store/read--reply (store)
  (rest (rbel/capability "read-call" (read-peer store))))
```

## Worker and operator messages

A worker delivery holds the conversation, its history and the current
request together. The host also expects one list of counts for each
maintenance decision. Keep the ordering and encoding here so a worker
can count jobs without handling the transport format.

```rbel code
(define-function deliver-to-codex parts (io "codex" (host/sequence parts)))
(define-function transition (id admission frozen counts)
  (io "transition" id admission frozen (host/sequence counts)))
(define-function report-status (id admission counts frozen)
  (io "status" id admission (host/sequence counts) frozen))
(define-function activity? (value)
  (and (pair? value) (identical? (first value) 'array)))
(define-function work-summary (count notes)
  (host/sequence (when count (append (list "work-v1" count) notes))))
```

## What a member asked for

Desktop v2 and RBel clients share the same validation in [io.ts](io.ts).
The adapter returns one record per request. For example, a read update
has `operation`, `receipt`, `conversation` and `message` fields. The host
gets the member from the connection.

Earlier Desktop clients send a receipt and text. Terminal readers send
only text, so the host supplies a receipt. Both post to conversation 1
without attachments.

```rbel code
(define-function initial-post (receipt text)
  (record/create "operation" "send" "receipt" receipt "text" text
                 "conversation" 1 "files" (host/sequence nil)))
(define-function client/request (line desktop admission)
  (if (identical? desktop 'v2)
      (let request (io "request" line admission)
        (when (pair? request) (rest request)))
      desktop
      (let post (safe (decode line))
        (when (and (pair? post) (identical? (first post) 'array) (= (length post) 3))
          (initial-post (second post) (third post))))
      (initial-post (io "random" 16) (io "terminalText" line))))
```

An earlier client sends no files. The attachment field still needs to
reach the store as an empty collection.

```rbel example=empty-attachments
(encode (record/get (initial-post "r1" "hello") "files"))
=> "[]"
```

## Check paths and message text

`path/exists?` answers a yes-or-no question. For a message, the caller
gets the trimmed text if it is printable. Blank or invalid input gives
`nil`, so chat can skip it.

```rbel code
(define-function path/exists? (path) (identical? t (io "exists" path)))
(define-function trim--printable-text (text)
  (and (string? text) text
       (identical? t (io "printable" text)) (io "trim" text)))
```

```rbel example=message-text
(trim--printable-text "  hello  ")
=> "hello"

(trim--printable-text "   ")
=> nil
```

## Find the room

The adapter supplies the project directory and command arguments.
Relative paths start in the operator’s working directory. Each row of
`rooms` lists the store role, graph revision, database file and members.
[Chat](chat.rbel.md#host) searches from the end for an existing database
and uses the first row for a new room.

```rbel code
(set project (io "root")
     binary (append project "/../rbel-log/target/debug/rbel-log")
     arguments (rest (io "args"))
     rooms '(("assistant" "launch-v2" "launch.sqlite" ("randall" "dan"))
             ("team" "launch-v3" "launch-v3.sqlite" ("randall" "dan" "justin"))
             ("launch" "launch-v4" "launch-v4.sqlite" ("randall" "dan" "justin" "jose"))
             ("protocol-prod" "protocol-prod-v1" "protocol-prod.sqlite" ("dan" "jose"))
             ("protocol-eng" "protocol-eng-v1" "protocol-eng.sqlite" ("randall" "jose"))))
```

```rbel example=first-room
(fourth (first rooms))
=> ("randall" "dan")
```

## Read and issue invitations

The caller sets `folder` to the room directory. Each member’s invitation
lives there in a separate file. It needs two strings, the certificate
for the host and the token for that member.

```rbel code
(define-function path (file) (append folder "/" file))
(define-function invite (name) (path (append name ".invite")))
(set invitation-schema
  (list (std/json/schema/types/object)
        (std/json/schema/properties
          (std/json/schema/property "cert" (std/json/schema/types/string))
          (std/json/schema/property "token" (std/json/schema/types/string)))
        (std/json/schema/required "cert" "token")))
```

Existing invitations can contain JSON Unicode escapes. Decode them
before checking the fields. When issuing a new invitation, reuse the
room certificate and generate a fresh token.

```rbel code
(define-function read-invitation (file)
  (let ticket (decode (io "file" file))
    (unless (and ticket (identical? (first ticket) 'object)) (error 'invalid-invitation))
    (let fields (rest ticket)
      (std/json/check-required fields invitation-schema)
      (unless (and (string? (record/get fields "cert")) (string? (record/get fields "token")))
        (error 'invalid-invitation))
      fields)))
(define-function issue--invitation (name)
  (io "create" (invite name)
    (std/json/encode (list (list "cert" (io "file" (path "host.pem")))
                           (list "token" (io "random" 32)))
                     invitation-schema)))
```

## Open the store and ask for the catalog

`store/open` returns a process handle once the store sends `(ready)`.
The role selects the room configuration. Pass `nil` for a room without
an assistant.

```rbel code
(define-function store/open (database role)
  (let command (append (list binary "--project" project database) (when role (list role)))
    (let store (start-process command)
      (unless (= (store/read--reply store) '("ready")) (error 'room-not-ready))
      store)))
```

`store/query` sends one command and waits for its reply. The adapter
uses the operation name to track writes awaiting acknowledgement.
`store/query-fields` names the arguments when their roles matter. For
example, the member comes from the authenticated connection.

The caller gets the values after the operation name. An empty history
returns `nil`. A read position is a single value, so the caller takes
`first`. When another process needs the whole reply as one field,
`store/frame` preserves the distinction between an empty list and text.

```rbel code
(define-function exchange (store command writer)
  (let operation (first command)
    (io "write" store (rbel/capability writer (host/sequence command)) operation)
    (let (kind . values) (store/read--reply store)
      (unless (= kind (if (= operation "history") "messages"
                          (= operation "catalog-read") "conversations"
                          (= operation "read-through") "read-position"
                          operation))
        (error 'unexpected-store-reply))
      values)))
(define-function store/query (store . command)
  (exchange store command "write-call"))
(define-function store/frame (store . command)
  (host/sequence (exchange store command "write-call")))
(define-function store/query-fields (store . command)
  (exchange store command "write-fields"))
```

```rbel example=mark-read
(rbel/capability "write-fields"
  (host/sequence '("read-through" "member" "dan" "conversation" 2 "message" 9)))
=> "(read-through (member \"dan\") (conversation 2) (message 9))"
```

## Connect with an invitation

On the client side, `dial` uses the certificate to connect to the host.
It returns the connection and the token together so the caller can
identify the member in the first message.

```rbel code
(define-function dial (host port file live)
  (let ticket (read-invitation file)
    (list (io "connect" host port (record/get ticket "cert") "launch.local" live)
          (record/get ticket "token"))))
```

## Try a fresh room

A fresh store sends `(ready)`. The host asks for `(catalog-read)` and
gets `(conversations (1 "#general" 0 0 "open" 0))`. The host checks the
reply name, then hands the rows to its caller in the evaluator’s format.
This example closes the disposable store after reading the reply.

```rbel example=fresh-catalog
(let store (store/open (append (io "temp") "/catalog.sqlite") nil)
  (let catalog (store/query store "catalog-read")
    (io "stop" store)
    catalog))
=> ((array 1 "#general" 0 0 "open" 0))
```

After [building the host](README.md#start-the-host), run the
[catalog and greeting checks](test_chat.rbel.md#read-the-catalog-of-a-fresh-room)
from the repository root. The test also connects two clients and checks
what they see after reconnecting.

```sh
deno run -A projects/teamworkloop/io.ts test_chat
```
