# One scheduled request across restarts

Use the same disposable TLS host and fake coworker as the assistant suite.
Supply absolute times to the store so no clock sleeps are needed.

```rbel code
(namespace nil)
(require "~@/projects/teamworkloop/fixtures.rbel.md")
(set nl (list \lf))
(io "create" (append root "/codex")
  (text/join "#!/bin/sh" nl "exec deno run -A '" project "/fake_codex.ts' \"$@\"" nl) 448)
(start-room t)
(define-function connect-v2 (name (optional endpoint port))
  (let (peer token) (dial "127.0.0.1" endpoint (invite name) 'false)
    (io "write" peer (append "desktop-v2 " token))
    (assert-equal (second (receive peer)) "desktop-v2")
    (while (not (= (second (receive peer)) "ready")) nil)
    peer))
(set socket (connect-v2 "randall")
     due (rbel/integer/from-text "4102444800000")
     create (list "release" "schedule" 1 due "check the build"))
(define-function send (request)
  (apply send-event (prepend request socket))
  (receive socket))
(set receipt (send create))
(assert-equal (row-fields receipt) (list "schedule" "release" "pending" (decode "4102444800000") 1 "check the build" 'null 'null))
(assert-equal (send create) receipt)
(assert-equal (send (list "release" "schedule" 1 due "different")) '(array "conflict" "release"))
(stop socket)
(set socket (connect-v2 "dan"))
(assert-equal (send '("release" "cancel-schedule")) '(array "conflict" "release"))
(stop socket)
(stop server)

(set database (path "launch.sqlite"))
(define-function reopen () (set room (store/open database "assistant")))
(define-function request args (apply store/query (prepend args room)))
(define-function status (key) (third (request "get-schedule" "randall" key)))
(reopen)
(assert-equal (request "next-time") (list (rbel/integer/from-text "4102444800000")))
(assert-equal (request "wake" (rbel/integer/from-text "4102444799999")) nil)
(assert-equal (request "jobs") nil)
(assert-equal (length (request "wake" due)) 1)
(assert-equal (request "wake" due) nil)
(assert-equal (request "next-time") '(null))
(set jobs (request "jobs"))
(assert-equal (length jobs) 1)
(assert-equal (status "release") "queued")
(stop room)
(reopen)
(assert-equal (request "jobs") jobs)
(assert-equal (third (request "cancel-schedule" "randall" "release")) "queued")
(stop room)
; The host never received the enqueue notification. It must find this work.
(start-room t)
(set started (io "read" server))
(unless (starts-with? started "Started ") (error 'no-turn))
(assert-equal (io "read" server) (io "replace" started "Started" "Completed"))
(stop server)
(start-room t)
(set laptop (join-person "randall"))
(io "write" laptop "back")
(expect-lines laptop '("randall> [Scheduled for @assistant] check the build"
                       "  ↳ [Scheduled for @assistant] check the build"
                       "assistant> Reviewed the launch." "randall> back"))
(stop laptop)
(stop server)
(reopen)
(assert-equal (status "release") "completed")
(assert-equal (request "jobs") nil)
(assert-equal (request "wake" due) nil)
(assert-equal (io "file" (append root "/calls")) (append "done" nl))
(say "Passed authenticated scheduling, duplicate wake, offline reply and restart")
```

## Cancellation, archival and overdue startup

```rbel code
(request "schedule" "randall" "cancel" "cancel this" 1 20 10)
(assert-equal (third (request "cancel-schedule" "randall" "cancel")) "cancelled")
(set branch (first (request "create" "randall" "branch" "Plan" 1 0)))
(request "schedule" "randall" "archive" "do not run" branch 20 10)
(request "schedule" "randall" "waiting" "waiting" branch 15 10)
(request "wake" 15)
(set queued (first (request "jobs")))
(request "archive" "randall" "" "" branch)
(assert-equal (request "wake" 20) nil)
(assert-equal (status "archive") "skipped")
(assert-equal (request "start-scheduled" (first queued)) nil)
(assert-equal (status "waiting") "skipped")
(assert-equal (request "jobs") nil)
(assert-equal (length (store/query-fields room "history" "member" "randall" "conversation" branch)) 1)
(request "schedule" "randall" "another" "second skip" 1 22 20)
(request "wake" 22)
(set next-job (first (request "jobs")))
(assert-equal (store/query-fields room "stop" "member" "randall" "conversation" 1 "message" (first (drop next-job 4)) "receipt" "withdraw") '("stopped"))
(assert-equal (status "another") "cancelled")
(request "schedule" "randall" "late" "overnight" 1 30 20)
(stop room)
(start-room t)
(set started (io "read" server))
(unless (starts-with? started "Started ") (error 'no-overdue-turn))
(assert-equal (io "read" server) (io "replace" started "Started" "Completed"))
(stop server)
(reopen)
(assert-equal (status "late") "completed")
(assert-equal (status "cancel") "cancelled")
(stop room)
(say "Passed cancellation, archived branch before admission and dispatch, and overdue startup")
```

## Drain before the due time and resume tomorrow

Only the disposable host sees this clock. The test advances it while
the control socket reports the log is frozen.

```rbel code
(set clock (append root "/clock.ts"))
(io "create" clock
  (text/join "Date.now = () => { try { Deno.statSync(import.meta.dirname + '/tomorrow'); return 4102531200000; }"
       " catch { return 4102444790000; } };" nl "await import('" driver "');" nl))
(set control-host (start-process (list "deno" "run" "-A" clock "chat" "host" folder "--port" "0"
                              "--assistant" "--control") project env)
     control-port (io "replace" (io "read" control-host) "Listening on 127.0.0.1 " "")
     socket (connect-v2 "randall" control-port))
(assert-equal (fourth (send (list "drain-test" "schedule" 1 due "morning"))) "pending")
(stop socket)
(define-function control (action)
  (let (code output errors) (run-process (list "deno" "run" "-A" (append project "/status.ts") folder action))
    (unless (= code 0) (error errors))
    (decode output)))
(set drained (control "drain"))
(assert-equal (field drained "state") "drained")
(io "create" (append root "/tomorrow") "")
(assert-equal (field (control "status") "frozenPosition") (field drained "frozenPosition"))
(assert-equal (field (control "resume") "state") "running")
(set started (io "read" control-host))
(unless (starts-with? started "Started ") (error 'no-resumed-turn))
(assert-equal (io "read" control-host) (io "replace" started "Started" "Completed"))
(stop control-host)
(reopen)
(assert-equal (status "drain-test") "completed")
(assert-equal (request "jobs") nil)
(stop room)
(say "Passed overnight drain and resume")
```

## Keep scheduled work behind the current turn

```rbel code
(reopen)
(request "ask" "dan" "busy" "@assistant hold" 1 1)
(set held (first (request "jobs")))
(request "schedule" "dan" "same" "wait here" 1 3 1)
(request "schedule" "dan" "other" "run elsewhere" 2 3 1)
(stop room)
(start-room t)
(assert-equal (io "read" server) (text/join "Started " (first held)))
(set concurrent (io "read" server))
(unless (starts-with? concurrent "Started ") (error 'blocked-other-room))
(assert-equal (io "read" server) (io "replace" concurrent "Started" "Completed"))
(stop server)
(reopen)
(assert-equal (third (request "get-schedule" "dan" "other")) "completed")
(assert-equal (third (request "get-schedule" "dan" "same")) "queued")
(assert-equal (store/query-fields room "stop" "member" "dan" "conversation" 1 "message" (first (drop held 4)) "receipt" "release-slot") '("stopped"))
(stop room)
(start-room t)
(set started (io "read" server))
(unless (starts-with? started "Started ") (error 'no-waiting-turn))
(assert-equal (io "read" server) (io "replace" started "Started" "Completed"))
(stop server)
(reopen)
(assert-equal (third (request "get-schedule" "dan" "same")) "completed")
(assert-equal (request "jobs") nil)
(stop room)
(say "Passed conversation ordering and concurrent work in another channel")
```

## Preserve creation order and recheck the worker's permission to reply

```rbel code
(set database (path "permissions.sqlite"))
(reopen)
(request "schedule" "randall" "first" "first" 1 10 1)
(request "schedule" "randall" "second" "second" 1 10 1)
(request "schedule" "randall" "later" "later" 1 20 1)
(stop room)
(reopen)
(assert-equal (status "second") "pending")
(request "schedule" "randall" "second" "second" 1 10 1)
(request "wake" 10)
(set ordered (request "jobs"))
(assert-equal (map ordered second) '("[Scheduled for @assistant] first" "[Scheduled for @assistant] second"))
(request "ask" "randall" "chat" "@assistant at 3 pm UTC, check" 1 10)
(set pending-chat (first (reverse (request "jobs"))))
(stop room)
; Reopen only this disposable graph with the worker's reply grant withdrawn.
(set restricted (append root "/restricted"))
(io "mkdir" restricted)
(map '("/assistant.rbel.md" "/pack.rbel.md" "/directory.rbel.md")
  (function (file) (io "create" (append restricted file) (io "file" (append project file)))))
(io "create" (append restricted "/cwr.rbel.md")
  (io "replace" (io "file" (append project "/cwr.rbel.md"))
    "worker assistant (read-resource reply_to--message" "worker assistant (read-resource"))
(set room (start-process (list binary "--project" restricted database "assistant")))
(assert-equal (store/read--reply room) '("ready"))
(assert-equal (request "schedule" "randall" "new" "new" 1 30 1) '("conflict" "new"))
(assert-equal (request "chat-schedule" (first pending-chat) (list "3 pm UTC" 30 "check") 15) nil)
(map ordered (function (job) (assert-equal (request "start-scheduled" (first job)) nil)))
(assert-equal (request "wake" 20) nil)
(assert-equal (map '("first" "second" "later") status) '("skipped" "skipped" "skipped"))
(assert-equal (request "jobs") nil)
(stop room)
(reopen)
(assert-equal (request "jobs") nil)
; Skipped requests must also stay out of a new branch's parent context.
(set child (first (request "create" "randall" "child" "Follow up" 1 (first (drop pending-chat 4)))))
(assert-equal (fourth (request "undelivered" 0 0 "" child)) 'empty-list)
(stop room)
(say "Passed equal deadlines and revoked worker reply permission")
```

## Fire a timer without a restart or resume

Keep the host clock just before both deadlines until the earlier request
has been cancelled. Only an actual timer callback can wake this host.

```rbel code
(set live-clock (append root "/live.ts"))
(io "create" live-clock
  (text/join "Date.now = () => { try { Deno.statSync(import.meta.dirname + '/again'); return 4102444801000; } catch {}"
       " try { Deno.statSync(import.meta.dirname + '/advance'); return 4102444800000; }"
       " catch { return 4102444799000; } };" nl "await import('" driver "');" nl))
(set live-host (start-process (list "deno" "run" "-A" live-clock "chat" "host" folder "--port" "0"
                                "--assistant") project env)
     live-port (io "replace" (io "read" live-host) "Listening on 127.0.0.1 " "")
     socket (connect-v2 "randall" live-port))
(assert-equal (fourth (send (list "live" "schedule" 1 due "live timer"))) "pending")
(assert-equal (fourth (send (list "early" "schedule" 1 (rbel/integer/from-text "4102444799500") "earlier"))) "pending")
(assert-equal (fourth (send '("early" "cancel-schedule"))) "cancelled")
(stop socket)
(io "create" (append root "/advance") "")
(set started (io "read" live-host))
(unless (starts-with? started "Started ") (error 'missing-live-timer))
(assert-equal (io "read" live-host) (io "replace" started "Started" "Completed"))
; Start from an empty timer again. No cancellation or restart can rearm it.
(set socket (connect-v2 "randall" live-port))
(assert-equal (fourth (send (list "only" "schedule" 1 (rbel/integer/from-text "4102444801000") "creation only"))) "pending")
(stop socket)
(io "create" (append root "/again") "")
(set started (io "read" live-host))
(unless (starts-with? started "Started ") (error 'missing-create-timer))
(assert-equal (io "read" live-host) (io "replace" started "Started" "Completed"))
(stop live-host)
(set database (path "launch.sqlite"))
(reopen)
(assert-equal (status "live") "completed")
(assert-equal (status "only") "completed")
(assert-equal (status "early") "cancelled")
(assert-equal (request "jobs") nil)
(stop room)
(say "Passed live host timer after creation and cancellation")
```
