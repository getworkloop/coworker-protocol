# The iPhone directory

A live edit keeps the original position of the thread. Reopening its
parent restores the thread even if the thread itself never changed.

```rbel code
(namespace nil)
(require "~@/projects/teamworkloop/mobile.rbel.md")
(define-function check-order (ids)
  (unless (= ids (mobile/publish)) (error 'wrong-order)))
(check-order nil)
(mobile/add "1" "0" "open")
(mobile/add "2" "0" "open")
(mobile/add "3" "1" "open")
(mobile/add "4" "2" "open")
(check-order '("1" "3" "2" "4"))
(unless (identical? t (mobile/can-send? "1")) (error 'send))
(when (mobile/can-send? "8") (error 'unknown))
(mobile/edit "3" "1" "archived")
(check-order '("1" "2" "4"))
(when (mobile/can-send? "3") (error 'archived))
(mobile/edit "3" "1" "open")
(mobile/edit "1" "0" "archived")
(check-order '("2" "4"))
(when (mobile/can-send? "3") (error 'hidden-thread))
(mobile/edit "1" "0" "open")
(check-order '("1" "3" "2" "4"))
```

A resume replaces the whole directory. A thread can arrive before its
parent. Neither is a valid destination before publication.

```rbel code=resume
(mobile/begin-resume)
(mobile/add "65536" "4087" "archived")
(mobile/add "2" "0" "open")
(mobile/add "4087" "0" "open")
(mobile/add "5" "4087" "open")
(mobile/edit "65536" "4087" "open")
(when (mobile/can-send? "2") (error 'partial-catalog))
(check-order '("2" "4087" "65536" "5"))
(when (mobile/can-send? "1") (error 'stale-room))
(unless (mobile/can-send? "4087") (error 'root-id))
(unless (mobile/can-send? "65536") (error 'large-id))
(when (mobile/can-send? "65537") (error 'unknown-large-id))
(mobile/edit "65536" "4087" "archived")
(check-order '("2" "4087" "5"))
(when (mobile/can-send? "65536") (error 'archived-large-id))
(mobile/begin-resume)
(check-order nil)
(when (mobile/can-send? "2") (error 'empty-catalog))
```
