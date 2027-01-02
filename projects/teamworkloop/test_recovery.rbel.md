# Restart the same graph in fresh processes

Only the temporary log receives the synthetic invalid suffix. Check the
actual stored entries around replay and the rejected revision.

```rbel code
(require "~@/projects/teamworkloop/fixtures.rbel.md")
(set database (append fixture/root "/graph.sqlite") doc (append project "/recovery.rbel.md"))
(define-function run-doc (file) (run-process (list binary database file) (append project "/../..")))
(define-function verify-run (file expected)
  (let (status output errors) (run-doc file)
    (unless (= status 0) (error errors))
    (fixture/assert-equal output expected)))
(define-function entries () (sql database "SELECT position, entry FROM log ORDER BY position"))
(verify-run doc "model 2")
(verify-run doc "model 4")
(set history (entries))
(unless (> (length history) 1) (error 'missing-entries))
(verify-run doc "4")
(fixture/assert-equal (entries) history)
(set wrong (append fixture/root "/wrong.rbel.md"))
(io "create" wrong (io "replace" (io "file" doc) "demo-v1" "demo-v2"))
(let (status output errors) (run-doc wrong)
  (when (or (= status 0) (= errors (io "replace" errors "wrong-graph-log" "")))
    (error 'revision-not-rejected)))
(fixture/assert-equal (entries) history)
(set incremental (append fixture/root "/incremental.rbel.md"))
(io "create" incremental (text/join (io "file" doc) (list \lf) (io "file" (append project "/incremental.rbel.md"))))
(verify-run incremental "4")
(say "Passed recovery, retries, stale writes, revision and incremental reader checks")
```

## Keep a private entity through a room checkpoint

Run the [mixed room](entity-room.rbel.md) twice. Reading the budget and
retrying the post in a fresh process must leave the entire log unchanged.

```rbel code
(set database (append fixture/root "/entity-room.sqlite")
     mixed (append project "/entity-room.rbel.md"))
(verify-run mixed "preserved")
(let saved (entries)
  (verify-run mixed "preserved")
  (fixture/assert-equal (entries) saved))
```

## Recover a room with unfinished work

Use the project protocol directly with no worker. Seed one message before
Justin joins so that comparing histories exercises different access. The
placeholder certificate is only copied into a disposable invitation.
The original log stays intact. In the copy, only the revision header
changes before the new commit.

```rbel code
(io "mkdir" fixture/folder)
(io "create" (fixture/room-file "host.pem") "unused")
(set database (fixture/room-file "launch.sqlite") original (store/open database "assistant"))
(store/query original "send" "dan" "early" "before joining" 1 1)
(fixture/stop original)
(set prior-entries (entries))
(let (status output errors) (run-process (list "deno" "run" "-A" fixture/driver "add_member" fixture/folder "justin"))
  (unless (= 0 status) (error errors)))

(fixture/assert-equal (entries) prior-entries)
(set database (fixture/room-file "launch-v3.sqlite"))
(let upgraded (entries)
  (fixture/assert-equal (length upgraded) (+ 1 (length prior-entries)))
  (fixture/assert-equal (rest (take upgraded (length prior-entries))) (rest prior-entries))
  (fixture/assert-equal (record/get (first upgraded) "entry")
                "[\"list\",[\"symbol\",\"cwr-log-v1\"],[\"symbol\",\"launch\"],\"launch-v3\"]"))
(set room (store/open database "team"))
(define-function request args (apply store/query (prepend args room)))
(define-function visible-state (stops)
  (let catalog (request "catalog")
    (list catalog (request "jobs")
      (map '("randall" "dan" "justin") (function (person)
        (fixture/assert-equal (request "stops" person) stops)
        (list (request "pending" person)
          (map catalog (function (row)
            (store/query-fields room "history" "member" person "conversation" (first row))))))))))
(define-function restart-room (stops)
  (let expected (visible-state stops)
    (fixture/stop room)
    (let prior (entries)
      (set room (store/open database "team"))
      (let actual (visible-state stops)
        (fixture/assert-equal (second actual) (second expected))
        (fixture/assert-equal actual expected))
      (fixture/assert-equal (entries) prior))))
(define-function finish-one (answer time)
  (let ((key text author thread source)) (request "jobs")
    (request "reply" key answer time)))
(define-function messages (person) (store/query-fields room "history" "member" person "conversation" 1))
(define-function message-ref (row) (first (drop row 3)))
(define-function reply-source (row) (second (drop row 3)))
(define-function message-id (row) (third (message-ref row)))

(request "catalog")
(fixture/assert-equal (messages "justin") nil)
(fixture/assert-equal (length (messages "dan")) 1)
(request "ask" "dan" "done" "first" 1 2)
(finish-one "first answer" 3)
(request "ask" "dan" "waiting" "second" 1 4)
(request "ask" "dan" "cancel" "third" 1 5)
(request "ask" "dan" "later" "fourth" 1 6)
(let (_ first-post answer waiting cancelled later) (messages "dan")
  (fixture/assert-equal (reply-source answer) (message-ref first-post))
  (set pending-ref (message-ref waiting) pending-id (message-id waiting)
       cancelled-id (message-id cancelled) later-id (message-id later)))
(fixture/assert-equal (store/query-fields room "stop" "member" "randall" "conversation" 1 "message" cancelled-id "receipt" "stop1") '("stopped"))
(fixture/assert-equal pending-ref (list "launch" "message" pending-id))
(set prefix (entries))
(set first-stop (list 1 cancelled-id "randall" "stop1"))
(restart-room (list first-stop))
(fixture/assert-equal (request "pending" "dan") (list (list 1 pending-id) (list 1 later-id)))
(fixture/assert-equal (map (request "jobs") (function (job) (first (drop job 4))))
              (list pending-id later-id))
(fixture/assert-equal (store/query-fields room "stop" "member" "randall" "conversation" 1 "message" cancelled-id "receipt" "stop1") '("replay"))
(fixture/assert-equal (store/query-fields room "stop" "member" "randall" "conversation" 1 "message" later-id "receipt" "stop1") '("denied"))
(fixture/assert-equal (request "ask" "dan" "waiting" "second" 1 6)
              (list "replay" pending-ref))
(fixture/assert-equal (entries) prefix)
(fixture/assert-equal (store/query-fields room "stop" "member" "dan" "conversation" 1 "message" later-id "receipt" "stop2") '("stopped"))
(fixture/assert-equal (request "pending" "dan") (list (list 1 pending-id)))
(finish-one "second answer" 7)
(request "send" "justin" "new" "after restart" 1 8)
(set written (entries))
(unless (> (length written) (length prefix)) (error 'missing-new-writes))
(fixture/assert-equal (take written (length prefix)) prefix)
(restart-room (list first-stop (list 1 later-id "dan" "stop2")))
(fixture/assert-equal (request "jobs") nil)
(fixture/assert-equal (store/query-fields room "stop" "member" "dan" "conversation" 1 "message" later-id "receipt" "stop2") '("replay"))
(set all-posts (messages "dan"))
(fixture/assert-equal (map all-posts second)
  '("before joining" "first" "first answer" "second" "third" "fourth" "second answer" "after restart"))
(let (answer new-post) (drop all-posts 6)
  (fixture/assert-equal (reply-source answer) pending-ref)
  (fixture/assert-equal (request "send" "justin" "new" "after restart" 1 9)
                (list "replay" (message-ref new-post))))
(fixture/assert-equal (messages "justin") (rest all-posts))
(fixture/assert-equal (messages "randall") all-posts)
(fixture/stop room)
(fixture/assert-equal (entries) written)
(fixture/assert-equal (sql database "PRAGMA integrity_check") '((("integrity_check" "ok"))))
(say "Passed room recovery, stop permissions, retries, visibility and post-restart writes")
```

## Keep the invited responder through a room upgrade

Invite Builder before José joins. Leave a Builder turn pending through
another restart and check the saved author and reply link.

```rbel code
(set room (store/open database "team"))
(request "duplicate-coworker" "dan" "copy" "builder" "assistant")
(fixture/assert-equal (request "invite-coworker" "dan" "invite" "builder" 1)
              '("coworker-invited" "invite" "builder" 1))
(fixture/stop room)
(let (status output errors) (run-process (list "deno" "run" "-A" fixture/driver "add_member" fixture/folder "jose"))
  (unless (= 0 status) (error errors)))
(set database (fixture/room-file "launch-v4.sqlite") room (store/open database "launch"))
(fixture/assert-equal (messages "jose") nil)
(fixture/assert-equal (first (request "ask" "jose" "builder-turn" "@builder hello" 1 9 'empty-list "builder"))
              "queued")
(fixture/stop room)
(set room (store/open database "launch"))
(finish-one "hello from Builder" 10)
(let (post reply) (messages "jose")
  (fixture/assert-equal (first reply) "builder")
  (fixture/assert-equal (reply-source reply) (message-ref post)))
(fixture/assert-equal (request "jobs") nil)
(fixture/stop room)
(say "Passed invited coworker upgrade and pending reply recovery")
```
