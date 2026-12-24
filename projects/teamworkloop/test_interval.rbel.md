# A missed interval runs once and retains its original cadence

```rbel code
(require "~@/projects/teamworkloop/fixtures.rbel.md")
(set database (append root "/interval.sqlite"))
(set room nil)
(define-function reopen () (set room (store/open database "assistant")))
(define-function request args (apply store/query (prepend args room)))
(define-function job () (first (request "jobs")))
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
    (request "chat-schedule" (first (job)) (list "ten minutes" step "check" "600000") 1)
    (map '(("600000" "1380000" "1800000") ("1800000" "1790000" "2400000"))
      (function ((due finished expected))
        (assert-equal (length (request "wake" (rbel/integer/from-text due))) 1)
        (assert-equal (request "start-scheduled" (first (job))) '(t))
        (request "reply" (first (job)) "done" (rbel/integer/from-text finished))
        (assert-equal (request "next-time") (list (rbel/integer/from-text expected)))))
    (assert-equal (third (request "cancel-schedule" "dan" key)) "cancelled")))
```

## Recover a late hourly run after restart

```rbel code
(set posted (rbel/integer/from-text "1797880620000")
     due (rbel/integer/from-text "1797884220000")
     late (rbel/integer/from-text "1797892800000")
     next-slot (rbel/integer/from-text "1797895020000"))
(request "ask" "dan" "hour" "@assistant every hour, check" 1 posted)
(set key (text/join "chat:" (to-text (first (drop (job) 4)))))
(request "chat-schedule" (first (job)) (list "every hour" due "check" "3600000") posted)
(assert-equal (request "next-time") (list due))
(assert-equal (request "schedules" "randall") nil)
(assert-equal (request "schedules" "dan") (list (list 1 key "check" due (rbel/integer/from-text "3600000") "pending")))
(stop room)
(reopen)
(assert-equal (length (request "wake" late)) 1)
(assert-equal (third (job)) "scheduler")
(set current (first (job)))
(assert-equal (request "start-scheduled" current) '(t))
(assert-equal (request "wake" late) nil)
(assert-equal (request "next-time") '(null))
(request "reply" current "done" late)
(assert-equal (request "next-time") (list next-slot))
(stop room)
(reopen)
(assert-equal (request "wake" late) nil)
(assert-equal (length (request "wake" next-slot)) 1)
(assert-equal (length (request "schedules" "dan")) 1)
(when (= current (first (job))) (error 'duplicate-occurrence))
(assert-equal (first (request "cancel-schedule" "randall" key)) "conflict")
(assert-equal (third (request "cancel-schedule" "dan" key)) "cancelled")
(request "reply" (first (job)) "finished" next-slot)
(assert-equal (request "next-time") '(null))
(assert-equal (third (request "get-schedule" "dan" key)) "cancelled")
(assert-equal (request "schedules" "dan") nil)
(request "ask" "dan" "again" "@assistant every hour, check" 1 posted)
(set key (text/join "chat:" (to-text (first (drop (job) 4)))))
(request "chat-schedule" (first (job)) (list "every hour" due "check" "3600000") posted)
(request "ask" "dan" "cancel" (text/join "@assistant cancel schedule " key) 1 posted)
(request "chat-schedule" (first (job)) (list "cancel" 'null key) posted)
(assert-equal (third (request "get-schedule" "dan" key)) "cancelled")
(stop room)
(say "Passed interval catch-up, restart, distinct runs and cancellation during work")
```

## Remove a queued series when its branch closes before dispatch

Hold an ordinary turn until the subscriber sees the queued series. The
archived branch rejects dispatch. No future timer remains to clear the clock.

```rbel code
(set nl (list \lf))
(io "create" (append root "/codex")
  (text/join "#!/bin/sh" nl "while [ ! -f '" root "/release' ]; do sleep 0.1; done" nl
       "exec deno run -A '" project "/fake_codex.ts' \"$@\"" nl) 448)
(start-room t)
(stop server)
(set database (path "launch.sqlite"))
(reopen)
(set thread (first (request "create" "dan" "plan" "Plan" 1 0)))
(request "ask" "dan" "repeat" "@assistant every hour, check" thread posted)
(request "chat-schedule" (first (job)) (list "every hour" due "check" "3600000") posted)
(request "ask" "dan" "busy" "@assistant check first" thread posted)
(request "wake" late)
(stop room)
(start-room t)
(let (peer token) (dial "127.0.0.1" port (invite "dan") 'false)
  (io "write" peer (append "desktop-v2 " token))
  (while (not (= (second (receive peer)) "ready")) nil)
  (io "write" peer "subscribe-schedules")
  (assert-equal (first (reverse (second (third (receive peer))))) "queued")
  (send-event peer "close" "archive" thread "archive" 0)
  (assert-equal (second (receive peer)) "conversation")
  (io "create" (append root "/release") "")
  (assert-equal (second (receive peer)) "message")
  (assert-equal (receive peer) '(array "schedules" (array)))
  (stop peer))
(stop server)
(say "Passed schedule withdrawal on skipped dispatch behind an ordinary turn")
```
