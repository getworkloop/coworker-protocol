# Disposable terminal sessions

Each test owns a private temporary directory. Start separate RBel processes
for the server and clients and observe only their public terminal or TLS
output. The adapter removes fixtures and stops children on exit.

```rbel code
(namespace nil)
(require "~@/projects/teamworkloop/common.rbel.md")
(set root (io "temp") folder (append root "/room")
     driver (append project "/io.ts")
     env (record/create "TEAMWORKLOOP_CODEX_HOME" root
                        "PATH" (text/join root ":" (io "env" "PATH"))))
(define-function assert-equal (actual expected)
  (unless (= actual expected) (error (list 'unexpected actual 'wanted expected))))
```

## Read replies as an older client

Desktop tests read both JSON and RBel replies. Preserve the difference
between an empty array and empty text so a change to the public format
fails the test.

```rbel code
(define-function encode (value) (std/json/encode-tagged value))
(define-function decode (value) (std/json/decode-tagged value))
(define-function receive (peer)
  (let line (read-peer peer)
    (if (starts-with? line "(") (rbel/capability "read-rbel" line) (decode line))))
(define-function field (object key) (second (get key (rest object))))
(define-function row-fields (row)
  (assert-equal (first row) 'array)
  (rest row))
```

## Start a room and connect clients

```rbel code
(define-function start-chat args
  (start-process (append (list "deno" "run" "-A" driver "chat") args) project env))
(define-function start-room (assistant)
  (set server (apply start-chat (append (list "host" folder "--port" "0")
                                      (when assistant '("--assistant")))))
  (let line (io "read" server)
    (unless (starts-with? line "Listening on 127.0.0.1 ") (error 'failed-to-start))
    (set port (io "replace" line "Listening on 127.0.0.1 " ""))))
(define-function client (person)
  (start-chat "join" "127.0.0.1" (invite person) "--port" port))
(define-function join-person (person)
  (let p (client person)
    (assert-equal (io "read" p) (append "Joined as " person))
    p))
(define-function stop (p) (io "stop" p))
(define-function expect-lines (p lines)
  (map lines (function (line) (assert-equal (io "read" p) line))))
(define-function desktop (person)
  (let (p token) (dial "127.0.0.1" port (invite person) 'false)
    (io "write" p (append "desktop-v1 " token))
    (let (_ protocol who roster enabled count) (receive p)
      (assert-equal protocol "desktop-v1")
      (assert-equal who person)
      (let rows nil
        (while (> count 0)
          (set rows (bel/cons (receive p) rows) count (- count 1)))
        (list p (reverse rows) roster)))))
```
