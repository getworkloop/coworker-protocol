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

## Build a request

An RBel call puts the function first. In `(array/create "catalog-read")`,
`array/create` puts the symbol `array` before its arguments. The tag lets
the adapter distinguish an empty array from empty text. When the parts
already form a list, `prepend` adds the tag in one step. To read an item
by position, `fourth` extends the familiar `first`, `second`, `third` sequence.

```rbel code
(namespace nil)
(define-function fourth (items) (third (rest items)))
(define-function array/create values (prepend values 'array))
```

```rbel example=catalog-command
(array/create "catalog-read")
=> (array "catalog-read")

(array/create)
=> (array)
```

Older peers and saved files use JSON. Decoding a JSON array adds the
same `array` tag. Encoding it removes the tag again.

```rbel code
(define-function encode (value) (std/json/encode-tagged value))
(define-function decode (value) (std/json/decode-tagged value))
```

```rbel example=older-greeting
(decode "[\"ready\"]")
=> (array "ready")
```

## Ask Deno to do the work

`io` writes one array to the adapter and reads one reply. The newline
ends the request. If the adapter closes the pipe, there is no reply to
decode. For an object reply, `field` skips the object tag and looks up
the named value.

```rbel code
(define-function io parts
  (rbel/write-text (rbel/capability "write-rbel" (prepend parts 'array)) rbel/stdout)
  (rbel/write-text (list \lf) rbel/stdout)
  (rbel/capability "read-rbel" (or (rbel/read-line rbel/stdin) (error 'adapter-closed))))
(define-function field (object key) (second (get key (rest object))))
```

For example, `text/join` asks the adapter to join the parts of a message.
`say` prints that text on the operator’s terminal, leaving the private pipe
free for commands.

```rbel code
(define-function text/join parts (io "join" (prepend parts 'array)))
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
(def read-peer (peer)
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
  (rbel/capability "read-rbel" (read-peer store)))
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

`store/open` returns a process handle once the store sends `(array "ready")`.
The role selects the room configuration. Pass `nil` for a room without
an assistant.

```rbel code
(define-function store/open (database role)
  (let command (append (list binary "--project" project database) (when role (list role)))
    (let store (io "start" (prepend command 'array))
      (unless (= (store/read--reply store) '(array "ready")) (error 'room-not-ready))
      store)))
```

`store/query` sends one command and waits for its reply. In
`(array "catalog-read")`, the second item names the operation. The
adapter uses that name to track writes still awaiting a reply.

```rbel code
(define-function store/query (store request)
  (io "write" store (rbel/capability "write-rbel" request) (second request))
  (store/read--reply store))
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

Open a disposable database and list its conversations without creating
channels. The only row describes `#general`. Stop the process after
reading the reply.

```rbel example=fresh-catalog
(let store (store/open (append (io "temp") "/catalog.sqlite") nil)
  (let catalog (store/query store (array/create "catalog-read"))
    (io "stop" store)
    catalog))
=> (array (array 1 "#general" 0 0 "open" 0))
```

After [building the host](README.md#start-the-host), run the
[catalog and greeting checks](test_chat.rbel.md#read-the-catalog-of-a-fresh-room)
from the repository root. The test also connects two clients and checks
what they see after reconnecting.

```sh
deno run -A projects/teamworkloop/io.ts test_chat
```
