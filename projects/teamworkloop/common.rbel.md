# TeamWorkloop host operations

Run from the Deno adapter. The document exchanges RBel data with io.ts
over private pipes. Only this program issues operations. Text from a socket,
file or subprocess is never evaluated. Paths supplied by a local operator
refer to that operator's working directory.

```rbel code
(namespace nil)
(define-function fourth (xs) (third (rest xs)))
(define-function array/create values (bel/cons 'array values))
(define-function encode (value) (std/json/encode-tagged value))
(define-function decode (value) (std/json/decode-tagged value))
(define-function io args
  (rbel/write-text (rbel/capability "write-rbel" (bel/cons 'array args)) rbel/stdout)
  (rbel/write-text (list \lf) rbel/stdout)
  (rbel/capability "read-rbel" (or (rbel/read-line rbel/stdin) (error (quote adapter-closed)))))
(define-function field (obj key) (second (get key (rest obj))))
(define-function text/join parts (io "join" (bel/cons (quote array) parts)))
(define-function say parts (io "print" (apply text/join parts)))
(define-function send-line (peer value) (io "frame" peer value))
```

## Read from a client or the store

Both connections deliver one line at a time. A closed connection ends
the exchange. Older clients can send JSON, so `receive` accepts either
JSON or RBel. We control both ends of the store connection. From the
first greeting onward, `store/read--reply` reads only RBel.

```rbel code
(define-function read-peer (peer)
  (let line (io "read" peer)
    (when (identical? line 'null) (error 'disconnected))
    line))
(define-function receive (peer)
  (let line (read-peer peer)
    (if (starts-with? line "(") (rbel/capability "read-rbel" line) (decode line))))
(define-function store/read--reply (p)
  (rbel/capability "read-rbel" (read-peer p)))
```

## Prepare the room and its invitations

```rbel code
(define-function path/exists? (path) (identical? t (io "exists" path)))
(define-function trim--printable-text (text)
  (and (string? text) text
       (identical? t (io "printable" text)) (io "trim" text)))
(set project (io "root")
     binary (append project "/../rbel-log/target/debug/rbel-log")
     arguments (rest (io "args"))
     rooms '(("assistant" "launch-v2" "launch.sqlite" ("randall" "dan"))
             ("team" "launch-v3" "launch-v3.sqlite" ("randall" "dan" "justin"))
             ("launch" "launch-v4" "launch-v4.sqlite" ("randall" "dan" "justin" "jose"))
             ("protocol-prod" "protocol-prod-v1" "protocol-prod.sqlite" ("dan" "jose"))
             ("protocol-eng" "protocol-eng-v1" "protocol-eng.sqlite" ("randall" "jose"))))
(define-function path (file) (append folder "/" file))
(define-function invite (name) (path (append name ".invite")))
(set invitation-schema
  (list (std/json/schema/types/object)
        (std/json/schema/properties
          (std/json/schema/property "cert" (std/json/schema/types/string))
          (std/json/schema/property "token" (std/json/schema/types/string)))
        (std/json/schema/required "cert" "token")))
(define-function read-invitation (file)
  ; Existing invitations can contain JSON Unicode escapes.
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

## Ask the store for a room’s conversations

`store/open` starts the store and returns its process handle once it reads
`(array "ready")`. A JSON greeting such as `["ready"]` fails at the reader.
`store/query` writes one command and waits for its reply. It also gives the
adapter the operation name so it can track outstanding writes.

```rbel code
(define-function store/open (db role)
  (let p (io "start" (bel/cons 'array
            (append (list binary "--project" project db) (when role (list role)))))
    (unless (= (store/read--reply p) '(array "ready")) (error 'room-not-ready))
    p))
(define-function store/query (p request)
  (io "write" p (rbel/capability "write-rbel" request) (second request))
  (store/read--reply p))
```

In a fresh room, `(store/query store (array/create "catalog-read"))` lists just
`#general`. The read leaves the room unchanged. After
[building the host](README.md#start-the-host), run the
[example and greeting check](test_chat.rbel.md#read-the-catalog-of-a-fresh-room)
from the repository root.

```sh
deno run -A projects/teamworkloop/io.ts test_chat
```

## Connect with an invitation

```rbel code
(define-function dial (host port file live)
  (let ticket (read-invitation file)
    (list (io "connect" host port (record/get ticket "cert") "launch.local" live)
          (record/get ticket "token"))))
```
