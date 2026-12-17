# Terminal and Desktop delivery

A rejected invitation must fail before history. Two live clients then
compare the order of concurrent sends, disconnect and read the log again.

```rbel code
(namespace nil)
(require "~@/projects/teamworkloop/fixtures.rbel.md")
(start-room nil)
(io "create" (invite "invalid")
  (encode (list 'object (list "cert" (io "file" (path "host.pem"))) '("token" "not-a-member"))))
(set rejected (client "invalid"))
(assert-equal (io "read" rejected) 'null)
(when (= 0 (io "wait" rejected)) (error 'accepted-invalid-invite))
(set randall (join-person "randall") dan (join-person "dan")
     greeting "Launch “today” 🐈 (err 'never-evaluate)"
     first-line (append "randall> " greeting))
(io "write" randall greeting)
(assert-equal (io "read" dan) first-line)
(assert-equal (io "read" randall) first-line)
(io "write" dan "yes")
(io "write" randall "yes")
(set replies (list (io "read" dan) (io "read" dan)))
(expect-lines randall replies)
(unless (and (contains? replies "dan> yes") (contains? replies "randall> yes")) (error 'missing-reply))
(stop dan)
(io "write" randall "offline")
(assert-equal (io "read" randall) "randall> offline")
(set dan (join-person "dan"))
(io "write" randall "back")
(set history (append (list first-line) replies '("randall> offline" "randall> back")))
(expect-lines dan history)
(assert-equal (io "read" randall) "randall> back")
(stop server)
(assert-equal (io "wait" randall) 0)
(assert-equal (io "wait" dan) 0)
(start-room nil)
(set dan (join-person "dan") randall (join-person "randall"))
(io "write" dan "after restart")
(set history (append history '("dan> after restart")))
(expect-lines dan history)
(expect-lines randall history)
```

Lose a Desktop receipt after the terminal sees the commit. On restart,
replay returns the original ref. A different actor can reuse the same ID.

```rbel code
(set sender (first (desktop "randall")))
(send-line sender '(array "request-1" "saved"))
(assert-equal (io "read" dan) "randall> saved")
(stop server)
(start-room nil)
(set snapshot (desktop "randall") sender (first snapshot) saved (second snapshot)
     observer (first (desktop "dan")) latest (first (reverse saved)))
(assert-equal (length saved) (+ 1 (length history)))
(assert-equal (fourth (rest latest)) "saved")
(send-line sender '(array "request-1" "saved"))
(assert-equal (receive sender) (arr "replay" "request-1" (third latest)))
(send-line sender '(array "request-1" "changed"))
(assert-equal (receive sender) '(array "conflict" "request-1"))
(send-line observer '(array "request-1" "saved"))
(assert-equal (rest (drop (receive observer) 2)) '("dan" "saved" null "request-1"))
(send-line sender '(array "request-2" "saved"))
(assert-equal (rest (drop (receive observer) 2)) '("randall" "saved" null null))
(assert-equal (length (second (desktop "dan"))) (+ 2 (length saved)))
(stop server)
(say "Passed terminal delivery, reconnect, restart, Desktop replay and actor isolation")
```
