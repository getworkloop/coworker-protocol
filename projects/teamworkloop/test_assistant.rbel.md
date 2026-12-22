# Finish admitted work while both laptops are offline

A temporary executable stands in for Codex. Block the first answer until
the host has stopped, then verify that exactly one reply survives restart.

```rbel code
(namespace nil)
(require "~@/projects/teamworkloop/fixtures.rbel.md")
(set nl (list \lf))
(io "create" (append root "/codex")
  (text/join "#!/bin/sh" nl "exec deno run -A '" project "/fake_codex.ts' \"$@\" block" nl) 448)
(start-room t)
(set laptop (join-person "randall")
     initial '("randall> ignore @assistant" "randall> @assistant review the launch"))
(io "write" laptop "ignore @assistant")
(io "write" laptop "@assistant review the launch")
(expect-lines laptop initial)
(set started (io "read" server))
(unless (starts-with? started "Started ") (error 'no-turn))
(stop laptop)
(set dan (join-person "dan"))
(expect-lines dan initial)
(io "write" dan "still live")
(assert-equal (io "read" dan) "dan> still live")
(stop dan)
(stop server)
(io "create" (append root "/continue") "")
(start-room t)
(assert-equal (io "read" server) started)
(assert-equal (io "read" server) (io "replace" started "Started" "Completed"))
(set request (io "file" (append root "/request")))
(unless (starts-with? request "You are the primary assistant serving TeamWorkloop")
  (error 'missing-declared-role))
(when (= request (io "replace" request "Continue any independent work." ""))
  (error 'missing-assembled-instructions))
(set turn (io "file" (append root "/last")))
(when (= turn (io "replace" turn "ignore @assistant" "")) (error 'missing-history))
(assert-equal (io "replace" turn "still live" "") turn)
(stop server)
(start-room t)
(set laptop (join-person "randall"))
(io "write" laptop "back")
(expect-lines laptop (append initial '("dan> still live" "  ↳ @assistant review the launch"
                                      "assistant> Reviewed the launch." "randall> back")))
(assert-equal (io "file" (append root "/calls")) (append "done" nl))
(stop laptop)
(stop server)
```

Migrate a populated log twice. The newcomer sees only messages committed
after joining. Existing participants retain their own authorized histories.

```rbel code
(define-function expand-room (name)
  (let (_ status output errors) (io "run" (array/create "deno" "run" "-A" driver "add_member" folder name))
    (unless (= 0 status) (error errors))))
(expand-room "justin")
(start-room t)
(set justin (join-person "justin"))
(io "write" justin "hello")
(assert-equal (io "read" justin) "justin> hello")
(stop justin)
(stop server)
(expand-room "jose")
(start-room t)
(set newcomer (desktop "jose"))
(assert-equal (second newcomer) nil)
(assert-equal (third newcomer) '(array "randall" "dan" "justin" "jose"))
(assert-equal (length (second (desktop "justin"))) 1)
(assert-equal (length (second (desktop "randall"))) 6)
(stop server)
(say "Passed offline completion, reply links, restart and both membership upgrades")
```
