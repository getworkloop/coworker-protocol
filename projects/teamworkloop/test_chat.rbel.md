# Terminal and Desktop delivery

Can a returning client pick up exactly where it left off? An invalid invitation
should reveal no history. Two members should see the same messages in
the same order before and after reconnecting.

[Build the host](README.md#start-the-host), then run
`deno run -A projects/teamworkloop/io.ts test_chat` from the repository
root. The test uses a temporary room.

## Read the catalog of a fresh room

The store starts with one conversation. Opening the Desktop catalog
must leave the log position unchanged.

```rbel code
(require "~@/projects/teamworkloop/fixtures.rbel.md")
(fixture/assert-equal (rbel/capability "write-call" '("messages")) "(messages)")
(fixture/assert-equal (rbel/capability "read-value" "((\"first\" \"\") () null)")
              '(("first" nil) empty-list null))
(let store (store/open (append fixture/root "/catalog.sqlite") nil)
  (let position (store/query store "log-position")
    (fixture/assert-equal (map (second (store/query store "desktop-catalog" "randall")) second)
                          '("#general"))
    (fixture/assert-equal (map (store/query store "catalog") second) '("#general"))
    (fixture/assert-equal (store/query store "log-position") position))
  (fixture/assert-equal (store/query store "catalog-read")
                '((1 "#general" 0 0 "open" 0)))
  (fixture/assert-equal (store/query store "conversation-metadata" "assistant" "write" "invalid" 1 0)
                '("conversation-metadata-error" "write" "denied"))
  (fixture/assert-equal (store/query store "conversation-metadata" "randall" "read" "" 1 -1)
                '("conversation-metadata" "read" 1 "#general" 0 0 "" 0 "" t))
  (fixture/stop store))
```

The same JSON line is readable from an older peer and invalid as a
store greeting. A final RBel greeting confirms the connection stayed open.

```rbel code
(let peer (start-process (list "printf" "%s\\n"
                               "[\"values\",[],{},\"\",null]" "(array \"values\" (array) (object) \"\" null)"
                               "[\"ready\"]" "[\"ready\"]" "(ready)"))
  (fixture/assert-equal (fixture/receive peer) '("values" empty-list empty-object nil null))
  (fixture/assert-equal (fixture/receive peer) '("values" empty-list empty-object nil null))
  (fixture/assert-equal (fixture/receive peer) '("ready"))
  (fixture/assert-equal (safe (store/read--reply peer)) nil)
  (fixture/assert-equal (store/read--reply peer) '("ready"))
  (fixture/stop peer))
```

## Read saved invitations and timestamps

The invitation contains escaped characters. The log must also preserve
the timestamp in a form that older hosts can read.

```rbel code
(io "create" (append fixture/root "/escaped.invite")
  "{\"cert\":\"a\\u002bb\",\"token\":\"\\u0061\"}")
(fixture/assert-equal (read-invitation (append fixture/root "/escaped.invite")) '(("cert" "a+b") ("token" "a")))

(io "create" (append fixture/root "/invalid.invite")
  "{\"cert\":\"a\",\"token\":false}")
(fixture/assert-equal (safe (read-invitation (append fixture/root "/invalid.invite"))) nil)

; Legacy records and new values agree before the adapter writes a reply.
(require "~@/projects/teamworkloop/directory.rbel.md")
(let time (rbel/integer/from-text "1797552000123")
  (fixture/assert-equal (room-store/posted-time (record/create 'posted_ms time)) time)
  (let data (room-store/read--schedule
              (record/create 'due (rbel/capability "room/saved-time" time)
                             'interval (rbel/capability "room/saved-interval" 10)))
    (fixture/assert-equal (record/get data 'due) time)
    (fixture/assert-equal (record/get data 'interval) 10))
  (fixture/assert-equal (record/get (room-store/read--schedule '((due 1))) 'interval) nil))

(let work '("work-v1" 1 "Reading the request.")
  (fixture/assert-equal (room-store/work-updates (record/create 'work_updates work)) work)
  (fixture/assert-equal (room-store/work-updates (record/create 'work_updates 'empty-list)) nil)
  (fixture/assert-equal (room-store/work-updates nil) nil))

; Older graph hosts can only re-encode timestamps saved as tagged numbers.
(let db (append fixture/root "/timestamp.sqlite")
  (let process (store/open db nil)
    (let sent (store/query process "send" "randall" "key" "a" 1 (rbel/integer/from-text "1797552000123"))
      (fixture/assert-equal (second (second (first sent))) "a"))
    (fixture/stop process))
  (let packed "[\"list\",[\"symbol\",\"number\"],\"1797552000123\"]"
    (fixture/assert-equal (sql db "SELECT 1 AS ok FROM log WHERE instr(entry, ?) LIMIT 1" packed)
                  '((("ok" 1))))))
```

## Reject an unknown member

The invitation has the room’s certificate but an unknown token.
The connection should close before the client receives a message.

```rbel code
(fixture/start-room nil)
(io "create" (fixture/ticket "invalid")
  (json/encode (record/create "cert" (io "file" (fixture/room-file "host.pem")) "token" "not-a-member")
               invitation-schema))
(set rejected (fixture/client "invalid"))
(fixture/assert-equal (io "read" rejected) 'null)
(when (= 0 (io "wait" rejected)) (error 'accepted-invalid-invite))
```

## Agree on delivery order

Randall and Dan both send “yes”. Either message can arrive first.
Both clients must see the same order, including after Dan reconnects
and after the host restarts.

```rbel code
(set randall (fixture/join-person "randall") dan (fixture/join-person "dan")
     greeting "Launch “today” 🐈 (err 'never-evaluate)"
     first-line (append "randall> " greeting))
(io "write" randall greeting)
(fixture/assert-equal (io "read" dan) first-line)
(fixture/assert-equal (io "read" randall) first-line)
(io "write" dan "yes")
(io "write" randall "yes")
(set replies (list (io "read" dan) (io "read" dan)))
(fixture/expect-lines randall replies)
(unless (and (contains? replies "dan> yes") (contains? replies "randall> yes")) (error 'missing-reply))
(fixture/stop dan)
(io "write" randall "offline")
(fixture/assert-equal (io "read" randall) "randall> offline")
(set dan (fixture/join-person "dan"))
(io "write" randall "back")
(set history (append (list first-line) replies '("randall> offline" "randall> back")))
(fixture/expect-lines dan history)
(fixture/assert-equal (io "read" randall) "randall> back")
(fixture/stop fixture/server)
(fixture/assert-equal (io "wait" randall) 0)
(fixture/assert-equal (io "wait" dan) 0)
(fixture/start-room nil)
(set dan (fixture/join-person "dan") randall (fixture/join-person "randall"))
(io "write" dan "after restart")
(set history (append history '("dan> after restart")))
(fixture/expect-lines dan history)
(fixture/expect-lines randall history)
```

## Interpret a Desktop v1 post

A v1 client can send a v2 command name as text. A third field cannot
select a different conversation.

```rbel code
(let post (client/request "[\"café\",\"get-schedule\"]" t "running")
  (fixture/assert-equal (record/get post 'operation) 'send)
  (fixture/assert-equal (record/get post 'receipt) "café")
  (fixture/assert-equal (record/get post 'text) "get-schedule")
  (fixture/assert-equal (record/get post 'conversation) 1)
  (fixture/assert-equal (record/get post 'files) nil)
  (fixture/assert-equal (rbel/capability "write-call" (list "files" (store/files (record/get post 'files))))
                        "(files ())"))
(let invalid (client/request "[\"r\",\"invite-coworker\",\"builder\",0]" 'v2 "running")
  (fixture/assert-equal (record/get invalid 'receipt) "r")
  (fixture/assert-equal (record/get invalid 'payload) nil))
(fixture/assert-equal (client/request "[\"r\",\"hello\",2]" t "running") nil)
(fixture/assert-equal (client/request "[\"r\",false]" t "running") nil)
(fixture/assert-equal (client/request "{\"operation\":\"send\"}" t "running") nil)
(fixture/assert-equal (client/request "[" t "running") nil)
```

## Route a read update

A v2 client can advance its read position. An observer cannot. A terminal
client sending the same operation name posts it as ordinary text.

```rbel code
(let line "[\"r\",\"read-through\",3,\"read-through\",7]"
  (fixture/assert-equal (client/request line 'v2 "running")
    '((receipt "r") (operation read-through) (conversation 3) (message 7)))
  (fixture/assert-equal (client/request line 'v2 "observer") nil))
(let post (client/request "read-through" nil "running")
  (fixture/assert-equal (record/get post 'operation) 'send)
  (fixture/assert-equal (record/get post 'text) "read-through"))
```

## Retry a send after restart

Randall loses the Desktop receipt after Dan sees the message. When
Randall retries after a restart, the host returns the original message
reference. Dan can use the same request ID for a different message.

```rbel code
(set sender (first (fixture/desktop "randall")))
(send-line sender '("request-1" "saved"))
(fixture/assert-equal (io "read" dan) "randall> saved")
(fixture/stop fixture/server)
(fixture/start-room nil)
(set snapshot (fixture/desktop "randall") sender (first snapshot) saved (second snapshot)
     observer (first (fixture/desktop "dan")) latest (first (reverse saved)))
(fixture/assert-equal (length saved) (+ 1 (length history)))
(fixture/assert-equal (fourth latest) "saved")
(send-line sender '("request-1" "saved"))
(fixture/assert-equal (fixture/receive sender) (list "replay" "request-1" (second latest)))
(send-line sender '("request-1" "changed"))
(fixture/assert-equal (fixture/receive sender) '("conflict" "request-1"))
(send-line observer '("request-1" "saved"))
(fixture/assert-equal (drop (fixture/receive observer) 2) '("dan" "saved" null "request-1"))
(send-line sender '("request-2" "saved"))
(fixture/assert-equal (drop (fixture/receive observer) 2) '("randall" "saved" null null))
(fixture/assert-equal (length (second (fixture/desktop "dan"))) (+ 2 (length saved)))
```

## Preserve a pasted message

A terminal user pastes two lines. Dan should see both lines with
the indentation on the second line intact.

```rbel code
(set paste-client (fixture/join-person "dan"))
(fixture/expect-lines paste-client (append history '("randall> saved" "dan> saved" "randall> saved")))
(io "write" paste-client "/paste")
(io "write" paste-client "line one")
(io "write" paste-client "  line two")
(io "write" paste-client "/send")
(fixture/expect-lines paste-client '("dan> line one" "  line two"))
```

## Replay a batch and one more message

The [adapter](io.ts) sends up to 32 messages in a batch. Capture 33
short messages as they arrive, then reconnect and compare the last 33
messages in the saved history. Both lists put the newest message first.
A missing or repeated message at the batch boundary changes the comparison.

```rbel code
; Compare live frames with replay across a full Desktop v2 batch and its tail.
(define-function open-v2 ()
  (let (p token) (dial "127.0.0.1" fixture/port (fixture/ticket "randall") 'false)
    (io "write" p (append "desktop-v2 " token))
    (fixture/assert-equal (first (fixture/receive p)) "desktop-v2")
    p))
(define-function through-ready (p)
  (let line (fixture/receive p)
    (while (not (= (first line) "ready")) (set line (fixture/receive p)))))
(set live (open-v2))
(through-ready live)
(set frames nil remaining 33)
(while (> remaining 0)
  (io "write" paste-client "quoted \"text\" 🐈")
  (set frames (prepend frames (fixture/receive live)) remaining (- remaining 1)))
(set replay (open-v2) received nil item (fixture/receive replay))
(while (not (= (first item) "ready"))
  (when (= (first item) "message") (set received (prepend received item)))
  (set item (fixture/receive replay)))
(fixture/assert-equal (take received 33) frames)
(fixture/stop live)
(fixture/stop replay)
(fixture/stop paste-client)
(fixture/stop fixture/server)
(say "Passed terminal delivery, reconnect, restart, Desktop replay and actor isolation")
```
