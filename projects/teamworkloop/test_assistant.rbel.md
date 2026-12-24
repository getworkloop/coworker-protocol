# Finish admitted work while both laptops are offline

A temporary executable stands in for Codex. Block the first answer until
the host has stopped, then verify that exactly one reply survives restart.

```rbel code
(require "~@/projects/teamworkloop/fixtures.rbel.md")
(set nl (list \lf))
(io "create" (append fixture/root "/codex")
  (text/join "#!/bin/sh" nl "exec deno run -A '" project "/fake_codex.ts' \"$@\" block" nl) 448)
(fixture/start-room t)
(set laptop (fixture/join-person "randall")
     initial '("randall> ignore @assistant" "randall> @assistant review the launch"))
(io "write" laptop "ignore @assistant")
(io "write" laptop "@assistant review the launch")
(fixture/expect-lines laptop initial)
(set started (io "read" fixture/server))
(unless (starts-with? started "Started ") (error 'no-turn))
(fixture/stop laptop)
(set dan (fixture/join-person "dan"))
(fixture/expect-lines dan initial)
(io "write" dan "still live")
(fixture/assert-equal (io "read" dan) "dan> still live")
(fixture/stop dan)
(fixture/stop fixture/server)
(io "create" (append fixture/root "/continue") "")
(fixture/start-room t)
(fixture/assert-equal (io "read" fixture/server) started)
(fixture/assert-equal (io "read" fixture/server) (io "replace" started "Started" "Completed"))
(set request (io "file" (append fixture/root "/request")))
(unless (starts-with? request "You are the primary assistant serving TeamWorkloop")
  (error 'missing-declared-role))
(when (= request (io "replace" request "Continue any independent work." ""))
  (error 'missing-assembled-instructions))
(set turn (io "file" (append fixture/root "/last")))
(when (= turn (io "replace" turn "ignore @assistant" "")) (error 'missing-history))
(fixture/assert-equal (io "replace" turn "still live" "") turn)
(fixture/stop fixture/server)
(fixture/start-room t)
(set laptop (fixture/join-person "randall"))
(io "write" laptop "back")
(fixture/expect-lines laptop (append initial '("dan> still live" "  ↳ @assistant review the launch"
                                      "assistant> Reviewed the launch." "randall> back")))
(fixture/assert-equal (io "file" (append fixture/root "/calls")) (append "done" nl))
(fixture/stop laptop)
(fixture/stop fixture/server)
```

Migrate a populated log twice. The newcomer sees only messages committed
after joining. Existing participants retain their own authorized histories.

```rbel code
(define-function expand-room (name)
  (let (status output errors) (run-process (list "deno" "run" "-A" fixture/driver "add_member" fixture/folder name))
    (unless (= 0 status) (error errors))))
(expand-room "justin")
(fixture/start-room t)
(set justin (fixture/join-person "justin"))
(io "write" justin "hello")
(fixture/assert-equal (io "read" justin) "justin> hello")
(fixture/stop justin)
(fixture/stop fixture/server)
(expand-room "jose")
(fixture/start-room t)
(set newcomer (fixture/desktop "jose"))
(fixture/assert-equal (second newcomer) nil)
(fixture/assert-equal (third newcomer) '("randall" "dan" "justin" "jose"))
(fixture/assert-equal (length (second (fixture/desktop "justin"))) 1)
(fixture/assert-equal (length (second (fixture/desktop "randall"))) 6)
(fixture/stop fixture/server)
(say "Passed offline completion, reply links, restart and both membership upgrades")
```
