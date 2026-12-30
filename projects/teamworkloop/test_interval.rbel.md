# A missed interval runs once and retains its original cadence

```rbel code
(require "~@/projects/teamworkloop/fixtures.rbel.md")
(set database (append fixture/root "/interval.sqlite"))
(set room nil)
(define-function reopen () (set room (store/open database "assistant")))
(define-function request args (apply store/query (prepend args room)))
(define-function job () (first (request "jobs")))
(define-function action (address fields time)
  (let (work question author thread source) (job)
    (let result (request "worker-action" "assistant" source
                  (list source 1 address fields) thread 'false time)
      (fixture/assert-equal (first result) 200))
    (request "reply" work "done" time)))
(define-function repeat-task (due step time)
  (action "@scheduler--create--schedule"
    (record/create "due_ms" due "instruction" "check" "interval_ms" step) time))
(reopen)
```

## Keep the next deadline on the original clock

A ten-minute series starts at 9:10. A late reply at 9:23 skips the
9:20 slot. When the clock moves back ten seconds during the 9:30 run,
the next deadline must still advance to 9:40.

```rbel code
(let step (rbel/integer/from-text "600000")
  (request "ask" "dan" "clock" "@assistant every ten minutes, check" 1 1)
  (let key (text/join "chat:" (to-text (first (drop (job) 4))))
    (repeat-task step step 1)
    (map '(("600000" "1380000" "1800000") ("1800000" "1790000" "2400000"))
      (function ((due finished expected))
        (fixture/assert-equal (length (request "wake" (rbel/integer/from-text due))) 1)
        (fixture/assert-equal (request "start-scheduled" (first (job))) '(t))
        (let (work question author thread source) (job)
          (let (status offers) (request "worker-action" "assistant" source
                                (list source 1 'null nil) thread 'false 1)
            (fixture/assert-equal status 200)
            (unless offers (error 'missing-worker-offers))))
        (request "reply" (first (job)) "done" (rbel/integer/from-text finished))
        (fixture/assert-equal (request "next-time") (list (rbel/integer/from-text expected)))))
    (fixture/assert-equal (third (request "cancel-schedule" "dan" key)) "cancelled")))
```

## Recover a late hourly run after restart

```rbel code
(set posted (rbel/integer/from-text "1797880620000")
     due (rbel/integer/from-text "1797884220000")
     late (rbel/integer/from-text "1797892800000")
     next-slot (rbel/integer/from-text "1797895020000"))
(request "ask" "dan" "hour" "@assistant every hour, check" 1 posted)
(set key (text/join "chat:" (to-text (first (drop (job) 4)))))
(repeat-task due (rbel/integer/from-text "3600000") posted)
(fixture/assert-equal (request "next-time") (list due))
(fixture/assert-equal (request "schedules" "randall") nil)
(fixture/assert-equal (request "schedules" "dan") (list (list 1 key "check" due (rbel/integer/from-text "3600000") "pending")))
(fixture/stop room)
(reopen)
(fixture/assert-equal (length (request "wake" late)) 1)
(fixture/assert-equal (third (job)) "scheduler")
(set current (first (job)))
(fixture/assert-equal (request "start-scheduled" current) '(t))
(fixture/assert-equal (request "wake" late) nil)
(fixture/assert-equal (request "next-time") '(null))
(request "reply" current "done" late)
(fixture/assert-equal (request "next-time") (list next-slot))
(fixture/stop room)
(reopen)
(fixture/assert-equal (request "wake" late) nil)
(fixture/assert-equal (length (request "wake" next-slot)) 1)
(fixture/assert-equal (length (request "schedules" "dan")) 1)
(when (= current (first (job))) (error 'duplicate-occurrence))
(fixture/assert-equal (first (request "cancel-schedule" "randall" key)) "conflict")
(fixture/assert-equal (third (request "cancel-schedule" "dan" key)) "cancelled")
(request "reply" (first (job)) "finished" next-slot)
(fixture/assert-equal (request "next-time") '(null))
(fixture/assert-equal (third (request "get-schedule" "dan" key)) "cancelled")
(fixture/assert-equal (request "schedules" "dan") nil)
(request "ask" "dan" "again" "@assistant every hour, check" 1 posted)
(set key (text/join "chat:" (to-text (first (drop (job) 4)))))
(repeat-task due (rbel/integer/from-text "3600000") posted)
(request "ask" "dan" "cancel" (text/join "@assistant cancel schedule " key) 1 posted)
(action "@scheduler--cancel--schedule" (record/create "id" key) posted)
(fixture/assert-equal (third (request "get-schedule" "dan" key)) "cancelled")
(fixture/stop room)
(reopen)
(request "ask" "dan" "shared" "@assistant every hour, check" 1 posted)
(set key (text/join "chat:" (to-text (first (drop (job) 4)))))
(repeat-task due (rbel/integer/from-text "3600000") posted)
(request "wake" due)
(fixture/assert-equal
  (store/query-fields room "stop-at" "member" "randall" "conversation" 1
    "message" (first (drop (job) 4)) "receipt" "stop-series" "time" due)
  '("stopped"))
(fixture/stop room)
(reopen)
(fixture/assert-equal (third (request "get-schedule" "dan" key)) "cancelled")
(fixture/assert-equal (request "wake" next-slot) nil)
(fixture/assert-equal (request "jobs") nil)
(fixture/stop room)
(say "Passed interval catch-up, restart, distinct runs and cancellation during work")
```

## Remove a queued series when its branch closes before dispatch

Hold an ordinary turn until the subscriber sees the queued series. The
archived branch rejects dispatch. No future timer remains to clear the clock.

```rbel code
(set nl (list \lf))
(io "create" (append fixture/root "/codex")
  (text/join "#!/bin/sh" nl "while [ ! -f '" fixture/root "/release' ]; do sleep 0.1; done" nl
       "exec deno run -A '" project "/fake_codex.ts' \"$@\"" nl) 448)
(fixture/start-room t)
(fixture/stop fixture/server)
(set database (fixture/room-file "launch.sqlite"))
(reopen)
(set thread (first (request "create" "dan" "plan" "Plan" 1 0)))
(request "ask" "dan" "repeat" "@assistant every hour, check" thread posted)
(repeat-task due (rbel/integer/from-text "3600000") posted)
(request "ask" "dan" "busy" "@assistant check first" thread posted)
(request "wake" late)
(fixture/stop room)
(fixture/start-room t)
(let (peer token) (dial "127.0.0.1" fixture/port (fixture/ticket "dan") 'false)
  (io "write" peer (append "desktop-v2 " token))
  (while (not (= (first (fixture/receive peer)) "ready")) nil)
  (io "write" peer "subscribe-schedules")
  (fixture/assert-equal (first (reverse (first (second (fixture/receive peer))))) "queued")
  (send-event peer "close" "archive" thread "archive" 0)
  (fixture/assert-equal (first (fixture/receive peer)) "conversation")
  (io "create" (append fixture/root "/release") "")
  (fixture/assert-equal (first (fixture/receive peer)) "message")
  (fixture/assert-equal (fixture/receive peer) '("schedules" empty-list))
  (fixture/stop peer))
(fixture/stop fixture/server)
(say "Passed schedule withdrawal on skipped dispatch behind an ordinary turn")
```
