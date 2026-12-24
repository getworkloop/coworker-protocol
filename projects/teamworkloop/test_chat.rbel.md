# Terminal and Desktop delivery

Can a returning client pick up exactly where it left off? An invalid invitation
should reveal no history. Two members should see the same messages in
the same order before and after reconnecting.

[Build the host](README.md#start-the-host), then run
`deno run -A projects/teamworkloop/io.ts test_chat` from the repository
root. The test uses a temporary room.

## Read the catalog of a fresh room

The store starts with one conversation. Ask for the catalog without
creating the default channels.

```rbel code
(require "~@/projects/teamworkloop/fixtures.rbel.md")
(assert-equal (rbel/capability "write-call" '("messages")) "(messages)")
(assert-equal (rbel/capability "read-value" "((\"first\" \"\") () null)")
              '(("first" nil) empty-list null))
(let store (store/open (append root "/catalog.sqlite") nil)
  (assert-equal (store/query store "catalog-read")
                '((1 "#general" 0 0 "open" 0)))
  (assert-equal (store/query store "conversation-metadata" "assistant" "write" "invalid" 1 0)
                '("conversation-metadata-error" "write" "denied"))
  (assert-equal (store/query store "conversation-metadata" "randall" "read" "" 1 -1)
                '("conversation-metadata" "read" 1 "#general" 0 0 "" 0 "" t))
  (stop store))
```

The same JSON line is readable from an older peer and invalid as a
store greeting. A final RBel greeting confirms the connection stayed open.

```rbel code
(assert-equal (encode (decode "[]")) "[]")
(let peer (start-process (list "printf" "%s\\n" "[\"ready\"]" "[\"ready\"]" "(ready)"))
  (assert-equal (receive peer) '(array "ready"))
  (assert-equal (safe (store/read--reply peer)) nil)
  (assert-equal (store/read--reply peer) '("ready"))
  (stop peer))
```

## Read saved invitations and timestamps

The invitation contains escaped characters. The log must also preserve
the timestamp in a form that older hosts can read.

```rbel code
(io "create" (append root "/escaped.invite")
  "{\"cert\":\"a\\u002bb\",\"token\":\"\\u0061\"}")
(assert-equal (read-invitation (append root "/escaped.invite")) '(("cert" "a+b") ("token" "a")))

(io "create" (append root "/invalid.invite")
  "{\"cert\":\"a\",\"token\":false}")
(assert-equal (safe (read-invitation (append root "/invalid.invite"))) nil)

; Legacy records and new values agree before the adapter writes a reply.
(require "~@/projects/teamworkloop/directory.rbel.md")
(let time (rbel/integer/from-text "1797552000123")
  (assert-equal (room-store/posted-time '((posted_ms (number "1797552000123")))) time)
  (assert-equal (room-store/posted-time (record/create 'posted_ms time)) time)
  (let data (room-store/read--schedule '((due (number "1797552000123")) (interval (number "10"))))
    (assert-equal (record/get data 'due) time)
    (assert-equal (record/get data 'interval) 10))
  (assert-equal (record/get (room-store/read--schedule '((due 1))) 'interval) nil))

(let work '("work-v1" 1 "Reading the request.")
  (assert-equal (room-store/work-updates (record/create 'work_updates work)) work)
  (assert-equal (room-store/work-updates (record/create 'work_updates (prepend work 'array))) work)
  (assert-equal (room-store/work-updates nil) nil))

; Older graph hosts can only re-encode timestamps saved as tagged numbers.
(let db (append root "/timestamp.sqlite")
  (let process (store/open db nil)
    (let sent (store/query process "send" "randall" "key" "a" 1 (rbel/integer/from-text "1797552000123"))
      (assert-equal (second (second (first sent))) "a"))
    (stop process))
  (let packed (encode '(array "list" (array "symbol" "number") "1797552000123"))
    (assert-equal (sql db "SELECT 1 AS ok FROM log WHERE instr(entry, ?) LIMIT 1" packed)
                  '((("ok" 1))))))
```

## Reject an unknown member

The invitation has the room’s certificate but an unknown token.
The connection should close before the client receives a message.

```rbel code
(start-room nil)
(io "create" (invite "invalid")
  (json/encode (record/create "cert" (io "file" (path "host.pem")) "token" "not-a-member")
               invitation-schema))
(set rejected (client "invalid"))
(assert-equal (io "read" rejected) 'null)
(when (= 0 (io "wait" rejected)) (error 'accepted-invalid-invite))
```

## Agree on delivery order

Randall and Dan both send “yes”. Either message can arrive first.
Both clients must see the same order, including after Dan reconnects
and after the host restarts.

```rbel code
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

## Interpret a Desktop v1 post

A v1 client can send a v2 command name as text. A third field cannot
select a different conversation.

```rbel code
(let post (client/request "[\"café\",\"get-schedule\"]" t "running")
  (assert-equal (record/get post "operation") "send")
  (assert-equal (record/get post "receipt") "café")
  (assert-equal (record/get post "text") "get-schedule")
  (assert-equal (record/get post "conversation") 1)
  (assert-equal (record/get post "files") 'empty-list))
(assert-equal (client/request "[\"r\",\"hello\",2]" t "running") nil)
(assert-equal (client/request "[\"r\",false]" t "running") nil)
(assert-equal (client/request "{\"operation\":\"send\"}" t "running") nil)
(assert-equal (client/request "[" t "running") nil)
```

## Retry a send after restart

Randall loses the Desktop receipt after Dan sees the message. When
Randall retries after a restart, the host returns the original message
reference. Dan can use the same request ID for a different message.

```rbel code
(set sender (first (desktop "randall")))
(send-line sender '("request-1" "saved"))
(assert-equal (io "read" dan) "randall> saved")
(stop server)
(start-room nil)
(set snapshot (desktop "randall") sender (first snapshot) saved (second snapshot)
     observer (first (desktop "dan")) latest (first (reverse saved)))
(assert-equal (length saved) (+ 1 (length history)))
(assert-equal (fourth (rest latest)) "saved")
(send-line sender '("request-1" "saved"))
(assert-equal (row-fields (receive sender)) (list "replay" "request-1" (third latest)))
(send-line sender '("request-1" "changed"))
(assert-equal (receive sender) '(array "conflict" "request-1"))
(send-line observer '("request-1" "saved"))
(assert-equal (rest (drop (receive observer) 2)) '("dan" "saved" null "request-1"))
(send-line sender '("request-2" "saved"))
(assert-equal (rest (drop (receive observer) 2)) '("randall" "saved" null null))
(assert-equal (length (second (desktop "dan"))) (+ 2 (length saved)))
```

## Preserve a pasted message

A terminal user pastes two lines. Dan should see both lines with
the indentation on the second line intact.

```rbel code
(set paste-client (join-person "dan"))
(expect-lines paste-client (append history '("randall> saved" "dan> saved" "randall> saved")))
(io "write" paste-client "/paste")
(io "write" paste-client "line one")
(io "write" paste-client "  line two")
(io "write" paste-client "/send")
(expect-lines paste-client '("dan> line one" "  line two"))
```

## Replay a batch and one more message

The [adapter](io.ts) sends up to 32 messages in a batch. Capture 33
short messages as they arrive, then reconnect and compare the last 33
messages in the saved history. Both lists put the newest message first.
A missing or repeated message at the batch boundary changes the comparison.

```rbel code
; Compare live frames with replay across a full Desktop v2 batch and its tail.
(define-function open-v2 ()
  (let (p token) (dial "127.0.0.1" port (invite "randall") 'false)
    (io "write" p (append "desktop-v2 " token))
    (assert-equal (second (receive p)) "desktop-v2")
    p))
(define-function through-ready (p)
  (let line (receive p)
    (while (not (= (second line) "ready")) (set line (receive p)))))
(set live (open-v2))
(through-ready live)
(set frames nil remaining 33)
(while (> remaining 0)
  (io "write" paste-client "quoted \"text\" 🐈")
  (set frames (prepend frames (receive live)) remaining (- remaining 1)))
(set replay (open-v2) received nil item (receive replay))
(while (not (= (second item) "ready"))
  (when (= (second item) "message") (set received (prepend received item)))
  (set item (receive replay)))
(assert-equal (take received 33) frames)
(stop live)
(stop replay)
(stop paste-client)
(stop server)
(say "Passed terminal delivery, reconnect, restart, Desktop replay and actor isolation")
```
