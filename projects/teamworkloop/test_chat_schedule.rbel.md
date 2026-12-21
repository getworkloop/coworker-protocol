# Schedule in chat and disconnect before the due time

The test clock starts at 2 pm Eastern on December 21, 2026. The second
host starts at 3 pm with no clients. Only the scheduled turn calls Codex.

```rbel code
(namespace nil)
(require "~@/projects/teamworkloop/fixtures.rbel.md")
(set nl (list \lf) clock (append root "/clock.ts"))
(io "create" (append root "/codex")
  (cat "#!/bin/sh" nl "exec deno run -A '" project "/fake_codex.ts' \"$@\"" nl) 448)
(io "create" clock
  (cat "Date.now = () => Number(Deno.env.get('TEST_MS'));" nl "await import('" driver "');" nl))
(define-function host-at (instant)
  (let host (io "start" (arr "deno" "run" "-A" clock "chat" "host" folder "--port" "0"
                             "--assistant") project (append env (list (list "TEST_MS" instant))))
    (list host (io "replace" (io "read" host) "Listening on 127.0.0.1 " ""))))
(set first-host (host-at "1797879600000"))
(let (peer token) (dial "127.0.0.1" (second first-host) (invite "dan") 'false)
  (io "write" peer (append "desktop-v2 " token))
  (while (not (= (second (receive peer)) "ready")) nil)
  (send-line peer '(array "missing" "@assistant at 3 pm, check the build" 1))
  (receive peer)
  (unless (starts-with? (first (drop (receive peer) 4)) "Nothing scheduled.") (error 'missing-zone))
  (send-line peer '(array "past" "@assistant at 1 pm Eastern, check the build" 1))
  (receive peer)
  (unless (starts-with? (first (drop (receive peer) 4)) "Nothing scheduled. That time has passed.")
    (error 'past-time))
  (set ask '(array "release" "@assistant at 3 pm Eastern, check the build and report here." 1))
  (send-line peer ask)
  (set source (third (receive peer)) confirmation (receive peer)
       id (cat "chat:" (to-text (fourth source))))
  (assert-equal (second (drop confirmation 4)) source)
  (assert-equal (first (drop confirmation 4))
    (cat "Scheduled @assistant for 2026-12-21 at 3:00 PM Eastern (America/New_York) in #general (conversation 1). Schedule " id "."))
  (send-line peer ask)
  (assert-equal (receive peer) (arr "replay" "release" source))
  (stop peer))
(stop (first first-host))
(when (exists (path "../calls")) (error 'ran-early))
(set second-host (host-at "1797883200000")
     started (io "read" (first second-host)))
(unless (starts-with? started "Started ") (error 'missing-start))
(assert-equal (io "read" (first second-host)) (io "replace" started "Started" "Completed"))
(stop (first second-host))
(set room (open-log (path "launch.sqlite") "assistant")
     history (rest (query room '(array "history" "dan" "" "" 1)))
     turn (first (drop history 6)) answer (first (drop history 7)))
(assert-equal (length history) 8)
; A replacement provider thread must also omit locally handled requests.
(let replay (third (query room (arr "undelivered" 0 (fourth (first (drop turn 4))) "upgrade" 1)))
  (assert-equal (map (rest replay) second) '("assistant" "assistant" "assistant")))
(assert-equal (take turn 3) '(array "dan" "[Scheduled for @assistant] check the build and report here."))
(assert-equal (second answer) "assistant")
(assert-equal (first (drop turn 4)) (second (drop answer 4)))
(assert-equal (fourth (query room (arr "get-schedule" "dan" id))) "completed")
(assert-equal (query room '(array "next-time")) '(array null))
(assert-equal (query room '(array "jobs")) '(array))
(assert-equal (io "file" (append root "/calls")) (append "done" nl))
(assert-equal (field (decode (io "file" (append root "/last"))) "seen") "")
(stop room)
(say "Passed chat confirmation, missing zone, past time, replay and one offline reply")
```

## Processing after the deadline still honors a timely request

At 2:59 a held turn occupies the thread. The worker recovers the pending
chat request at 3:01 after the held turn is stopped. Admission should
catch up immediately without a second host restart.

```rbel code
(set room (open-log (path "launch.sqlite") "assistant")
     before (decode "1797883140000"))
(query room (arr "ask" "dan" "busy" "@assistant hold" 1 before))
(query room (arr "ask" "dan" "delayed" "@assistant at 3 pm Eastern, report the build" 1 before))
(let (_ held delayed) (query room '(array "jobs"))
  (set late-id (cat "chat:" (to-text (first (drop delayed 5)))))
  (assert-equal (query room (arr "stop" "dan" (first (drop held 5)) "release" 1)) '(array "stopped")))
(stop room)
(set recovered (host-at "1797883260000")
     started (io "read" (first recovered)))
(unless (starts-with? started "Started ") (error 'missing-catch-up))
(assert-equal (io "read" (first recovered)) (io "replace" started "Started" "Completed"))
(stop (first recovered))
(set room (open-log (path "launch.sqlite") "assistant"))
(assert-equal (fourth (query room (arr "get-schedule" "dan" late-id))) "completed")
(assert-equal (query room '(array "jobs")) '(array))
(assert-equal (io "file" (append root "/calls")) (cat "done" nl "done" nl))
(assert-equal (field (decode (io "file" (append root "/last"))) "seen") "")
(stop room)
(say "Passed delayed chat admission and clean provider history")
```
