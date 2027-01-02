# Schedule in chat and disconnect before the due time

The fake provider answers an ordinary question and explicitly invokes
the Scheduler for the next turn. Restart at the deadline with no clients.
This fixture checks legacy numeric chat receipts. The
[UUID action test](test_uuid_actions.ts) covers current schedule references.

```rbel string bind=once
("@scheduler--create--schedule" (("due_ms" 1797883200000) ("instruction" "check the build and report here.")))
```

```rbel string bind=series
("@scheduler--create--schedule" (("due_ms" 1797886860000) ("interval_ms" 3600000) ("instruction" "check the build")))
```

```rbel code
(require "~@/projects/teamworkloop/fixtures.rbel.md")
(set nl (list \lf) clock (append fixture/root "/clock.ts"))
(io "create" (append fixture/root "/codex")
  (text/join "#!/bin/sh" nl "exec deno run -A '" project "/fake_codex.ts' \"$@\"" nl) 448)
(io "create" clock
  (text/join "Date.now = () => Number(Deno.env.get('TEST_MS'));" nl "await import('" fixture/driver "');" nl))
(define-function host-at (instant)
  (let host (start-process (list "deno" "run" "-A" clock "chat" "host" fixture/folder "--port" "0"
                             "--assistant") project (append fixture/env (list (list "TEST_MS" instant)
                               (list "TEAMWORKLOOP_UUID_REFS" "0"))))
    (list host (io "replace" (io "read" host) "Listening on 127.0.0.1 " ""))))
(set first-host (host-at "1797879600000"))
(let (peer token) (dial "127.0.0.1" (second first-host) (fixture/ticket "dan") 'false)
  (io "write" peer (append "desktop-v2 " token))
  (while (not (= (first (fixture/receive peer)) "ready")) nil)
  (send-line peer '("ordinary" "@assistant every hour, the build fails. Why?" 1))
  (fixture/receive peer)
  (fixture/assert-equal (first (drop (fixture/receive peer) 3)) "Reviewed the launch.")
  (io "create" (append fixture/root "/action") once)
  (set ask '("release" "@assistant test participant action" 1))
  (send-line peer ask)
  (set source (second (fixture/receive peer)) confirmation (fixture/receive peer)
       id (text/join "chat:" (to-text (third source))))
  (fixture/assert-equal (second (drop confirmation 3)) source)
  (let body (first (drop confirmation 3))
    (when (= body (io "replace" body id "")) (error (list 'missing-id body))))
  (send-line peer ask)
  (fixture/assert-equal (fixture/receive peer) (list "replay" "release" source))
  (fixture/stop peer))
(fixture/stop (first first-host))
(fixture/assert-equal (io "file" (append fixture/root "/calls")) (text/join "done" nl "done" nl))
(set second-host (host-at "1797883200000")
     started (io "read" (first second-host)))
(unless (starts-with? started "Started ") (error 'missing-start))
(fixture/assert-equal (io "read" (first second-host)) (io "replace" started "Started" "Completed"))
(fixture/stop (first second-host))
(set room (store/open (fixture/room-file "launch.sqlite") "assistant")
     history (store/query-fields room "history" "member" "dan" "conversation" 1)
     turn (first (drop history 4)) answer (first (drop history 5)))
(fixture/assert-equal (length history) 6)
(fixture/assert-equal (take turn 2) '("scheduler" "[Scheduled by dan for @assistant] check the build and report here."))
(fixture/assert-equal (first (drop turn 9)) "dan")
(fixture/assert-equal (first answer) "assistant")
(fixture/assert-equal (first (drop turn 3)) (second (drop answer 3)))
(fixture/assert-equal (third (store/query room "get-schedule" "dan" id)) "completed")
(fixture/assert-equal (store/query room "next-time") '(null))
(fixture/assert-equal (store/query room "jobs") nil)
(fixture/assert-equal (io "file" (append fixture/root "/calls")) (text/join "done" nl "done" nl "done" nl))
(define-function last-turn ()
  (json/decode (io "file" (append fixture/root "/last"))
    (list (json/schema/types/object)
          (json/schema/properties
            (json/schema/property "seen" (json/schema/types/string)))
          (json/schema/required "seen"))))
(set captured (last-turn)
     input (record/get captured "input") context (record/get input "invocation"))
(fixture/assert-equal (record/get input "requester") "dan")
(fixture/assert-equal (get "author" input) nil)
(fixture/assert-equal (record/get context "trigger") "schedule")
(fixture/assert-equal (record/get context "coworker") "assistant")
(fixture/assert-equal (record/get context "conversation_id") 1)
(fixture/assert-equal (record/get context "message_id") (third (first (drop turn 3))))
(fixture/stop room)
(say "Passed ordinary chat, explicit scheduling, replay and one offline reply")
```

## A subscriber can cancel a series after the first offline catch-up

```rbel code
(define-function watch-clock (host)
  (let (peer token) (dial "127.0.0.1" (second host) (fixture/ticket "dan") 'false)
    (io "write" peer (append "desktop-v2 " token))
    (while (not (= (first (fixture/receive peer)) "ready")) nil)
    (io "write" peer "subscribe-schedules")
    peer))
(define-function expect-schedule (socket key due)
  (let update (fixture/receive socket)
    (fixture/assert-equal (length update) 2)
    (fixture/assert-equal (first update) "schedules")
    (fixture/assert-equal (second update)
                  (list (list 1 key "check the build" (rbel/integer/from-text due) (rbel/integer/from-text "3600000") "pending")))))
(set initial (host-at "1797883260000") socket (watch-clock initial))
(fixture/assert-equal (fixture/receive socket) '("schedules" empty-list))
(io "rename" (append fixture/root "/action") (append fixture/root "/once"))
(io "create" (append fixture/root "/action") series)
(send-line socket '("repeat" "@assistant test participant action" 1))
(set key (text/join "chat:" (to-text (third (second (fixture/receive socket))))))
(expect-schedule socket key "1797886860000")
(fixture/assert-equal (first (fixture/receive socket)) "message")
(fixture/stop socket)
(fixture/stop (first initial))
(set catch-up (host-at "1797894000000") started (io "read" (first catch-up)))
(unless (starts-with? started "Started ") (error 'missing-interval))
(fixture/assert-equal (io "read" (first catch-up)) (io "replace" started "Started" "Completed"))
(set socket (watch-clock catch-up))
(expect-schedule socket key "1797894060000")
(send-event socket key "cancel-schedule")
(fixture/assert-equal (third (fixture/receive socket)) "cancelled")
(fixture/assert-equal (fixture/receive socket) '("schedules" empty-list))
(fixture/stop socket)
(fixture/stop (first catch-up))
(say "Passed recurring chat, live schedule snapshots, offline catch-up and cancellation")
```
