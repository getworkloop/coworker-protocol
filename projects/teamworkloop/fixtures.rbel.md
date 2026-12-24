# Disposable terminal sessions

Each test owns a private temporary directory. Start separate RBel processes
for the server and clients and observe only their public terminal or TLS
output. The adapter removes fixtures and stops children on exit.

```rbel code
(namespace fixture)
(require "~@/projects/teamworkloop/common.rbel.md")
(set server nil port nil
     root (io "temp") folder (append root "/room")
     driver (append project "/io.ts")
     env (record/create "TEAMWORKLOOP_CODEX_HOME" root
                        "PATH" (text/join root ":" (io "env" "PATH"))))
(export root)
(export folder)
(export driver)
(export env)
(export server)
(export port)

(define-function room-file (file) (append folder "/" file))
(export room-file)
(define-function ticket (name) (room-file (append name ".invite")))
(export ticket)

(define-function assert-equal (actual expected)
  (unless (= actual expected) (error (list 'unexpected actual 'wanted expected))))
(export assert-equal)
```

## Read replies as an older client

Desktop peers can send JSON or public RBel frames. Convert each frame
to ordinary lists, records and integers. Keep empty lists, empty objects
and absent references distinct from empty text, which RBel reads as `nil`.

```rbel code
(define-function unpack (value)
  (if (not (pair? value)) value
      (identical? (first value) 'array)
        (if (rest value) (map (rest value) unpack) 'empty-list)
      (identical? (first value) 'number) (rbel/integer/from-text (second value))
      (identical? (first value) 'object)
        (if (rest value)
            (map (rest value) (function ((key item)) (list key (unpack item))))
            'empty-object)
      value))

(define-function receive (peer)
  (let line (read-peer peer)
    (let frame (if (starts-with? line "(")
                   (rbel/capability "read-rbel" line)
                   (std/json/decode-tagged line))
      (unless (and (pair? frame) (identical? (first frame) 'array))
        (error 'expected-desktop-frame))
      (unpack frame))))
(export receive)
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
(export start-room)
(define-function client (person)
  (start-chat "join" "127.0.0.1" (ticket person) "--port" port))
(export client)
(define-function join-person (person)
  (let p (client person)
    (assert-equal (io "read" p) (append "Joined as " person))
    p))
(export join-person)
(define-function stop (p) (io "stop" p))
(export stop)
(define-function expect-lines (p lines)
  (map lines (function (line) (assert-equal (io "read" p) line))))
(export expect-lines)
(define-function desktop (person)
  (let (p token) (dial "127.0.0.1" port (ticket person) 'false)
    (io "write" p (append "desktop-v1 " token))
    (let (protocol who roster enabled count) (receive p)
      (assert-equal protocol "desktop-v1")
      (assert-equal who person)
      (let rows nil
        (while (> count 0)
          (set rows (bel/cons (receive p) rows) count (- count 1)))
        (list p (reverse rows) roster)))))
(export desktop)
```
