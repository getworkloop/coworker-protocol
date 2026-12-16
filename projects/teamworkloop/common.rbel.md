# TeamWorkloop host operations

Run from the Deno adapter. The document exchanges JSON arrays with io.ts
over private pipes. Only this program issues operations. Text from a socket,
file or subprocess is never evaluated. Paths supplied by a local operator
refer to that operator's working directory.

```rbel code
(namespace nil)
(def fourth (xs) (third (rest xs)))
(def arr values (bel/cons 'array values))
(def encode (value) (rbel/json (list 'encode value)))
(def decode (value) (rbel/json (list 'decode value)))
(def io args
  (rbel/write-text (encode (bel/cons 'array args)) rbel/stdout)
  (rbel/write-text (list \lf) rbel/stdout)
  (decode (or (rbel/read-line rbel/stdin) (error (quote adapter-closed)))))
(def field (obj key) (second (get key (rest obj))))
(def cat parts (io "join" (bel/cons (quote array) parts)))
(def say parts (io "print" (apply cat parts)))
(def send-line (peer value) (io "write" peer (encode value)))
(def receive (peer)
  (let line (io "read" peer)
    (when (identical? line 'null) (error 'disconnected))
    (decode line)))
(def exists (path) (identical? t (io "exists" path)))
(def valid-text (text limit)
  (and (string? text) text (identical? t (io "limit" text limit))
       (identical? t (io "printable" text)) (io "trim" text)))
(set project (io "root")
     binary (append project "/../rbel-log/target/debug/rbel-log")
     arguments (rest (io "args"))
     rooms '(("assistant" "launch-v2" "launch.sqlite" ("randall" "dan"))
             ("team" "launch-v3" "launch-v3.sqlite" ("randall" "dan" "justin"))
             ("launch" "launch-v4" "launch-v4.sqlite" ("randall" "dan" "justin" "jose"))))
(def path (file) (append folder "/" file))
(def invite (name) (path (append name ".invite")))
(def issue (name)
  (io "create" (invite name)
    (encode (list 'object (list "cert" (io "file" (path "host.pem")))
                          (list "token" (io "random" 32))))))
(def open-log (db role)
  (let p (io "start" (bel/cons 'array
            (append (list binary "--project" project db) (when role (list role)))))
    (unless (= (receive p) '(array "ready")) (error 'room-not-ready))
    p))
(def query (p request)
  (send-line p request)
  (receive p))
(def dial (host port file live)
  (let ticket (decode (io "file" file))
    (list (io "connect" host port (field ticket "cert") "launch.local" live)
          (field ticket "token"))))
```
