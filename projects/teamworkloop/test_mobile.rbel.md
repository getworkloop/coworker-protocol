# Replay Desktop room frames on mobile

```rbel code
(namespace nil)
(require "~@/projects/teamworkloop/mobile.rbel.md")
(set rows nil)
(define-function ingest (line)
  (set rows (mobile/update rows (std/json/decode-tagged line))))
(define-function check-order (ids)
  (unless (= ids (map (mobile/list rows) first)) (error 'wrong-order)))
(check-order nil)
(ingest "[\"conversation\",[1,\"#general\",0,0,\"open\",0],null]")
(ingest "[\"conversation\",[2,\"#engineering\",0,0,\"open\",0],null]")
(ingest "[\"conversation\",[3,\"Release\",1,8,\"open\",9],null]")
(ingest "[\"conversation\",[4,\"Release\",2,6,\"open\",7],null]")
(check-order '(1 3 2 4))
(ingest "[\"conversation\",[3,\"Ship\",1,8,\"archived\",9],null]")
(check-order '(1 2 4))
(ingest "[\"conversation\",[3,\"Ship\",1,8,\"open\",9],null]")
(ingest "[\"message\",12,\"dan\",\"hi\"]")
(check-order '(1 3 2 4))
(unless (= (second (mobile/list rows)) '(3 "Ship" 1 8 "open" 9))
  (error 'wrong-row))
```

```rbel code=exchange
(mobile/receive "[\"conversation\",[1,\"#general\",0,0,\"open\",0],null]")
(unless (mobile/can-send? "1") (error 'send))
(when (mobile/can-send? "8") (error 'unknown))
(unless (= (mobile/receive "[\"message\",[\"launch\",\"message\",2],\"dan\",\"Hi\",null,\"r\",1]")
           '(array "post" 1 (array "launch" "message" 2) "dan" "Hi" null "r"))
  (error 'post))
```

Desktop v2 can append a publication timestamp after the room ID.

```rbel code=timestamp
(unless (= (mobile/receive "[\"message\",[\"launch\",\"message\",2],\"dan\",\"Hi\",null,\"r\",1,1710000000000]")
           '(array "post" 1 (array "launch" "message" 2) "dan" "Hi" null "r"))
  (error 'timestamped-post))
```

The resume catalog replaces the last directory and emits one ordered list
at ready. Subsequent edits update that same directory.

```rbel code=resume
(mobile/receive "[\"sync\",\"delta\"]")
(unless (= (mobile/receive "[\"conversation\",[3,\"Thread\",2,8,\"open\",9],null]")
           '(array "staged")) (error 'partial-list))
(mobile/receive "[\"conversation\",[2,\"Root\",0,0,\"open\",0],null]")
(when (mobile/can-send? "2") (error 'partial-catalog))
(unless (= (mobile/receive "[\"ready\"]")
           '(array "ready" (array (array 2 "Root" 0 0 "open" 0)
                                  (array 3 "Thread" 2 8 "open" 9))))
  (error 'wrong-resume-list))
(when (mobile/can-send? "1") (error 'stale-room))
(unless (mobile/can-send? "3") (error 'thread))
(unless (= (mobile/receive "[\"conversation\",[3,\"Thread\",2,8,\"archived\",9],null]")
           '(array "list" (array (array 2 "Root" 0 0 "open" 0))))
  (error 'live-edit))
(when (mobile/can-send? "3") (error 'archived))
(mobile/receive "[\"conversation\",[3,\"Thread\",2,8,\"open\",9],null]")
(mobile/receive "[\"conversation\",[2,\"Root\",0,0,\"archived\",0],null]")
(when (mobile/can-send? "3") (error 'hidden-thread))
```

A destination can exceed the incoming decoder's small integer range.

```rbel code=destinations
(mobile/receive "[\"conversation\",[4087,\"Root\",0,0,\"open\",0],null]")
(mobile/receive "[\"conversation\",[65536,\"Thread\",4087,8,\"open\",9],null]")
(unless (mobile/can-send? "4087") (error 'root-id))
(unless (mobile/can-send? "65536") (error 'large-id))
(when (mobile/can-send? "65537") (error 'unknown-large-id))
(mobile/receive "[\"conversation\",[65536,\"Thread\",4087,8,\"archived\",9],null]")
(when (mobile/can-send? "65536") (error 'archived-large-id))
```
