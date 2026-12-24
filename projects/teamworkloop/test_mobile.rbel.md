# The iPhone directory

A live edit keeps the original position of the thread. Reopening its
parent restores the thread even if the thread itself never changed.

```rbel code
(namespace nil)
(require "~@/projects/teamworkloop/mobile.rbel.md")
(define-function check-order (ids)
  (unless (= ids (mobile/publish)) (error 'wrong-order)))
(check-order nil)
(mobile/update "1" "0" "open")
(mobile/update "2" "0" "open")
(mobile/update "3" "1" "open")
(mobile/update "4" "2" "open")
(check-order '("1" "3" "2" "4"))
(unless (identical? t (mobile/can-send? "1")) (error 'send))
(when (mobile/can-send? "8") (error 'unknown))
(mobile/update "3" "1" "archived")
(check-order '("1" "2" "4"))
(when (mobile/can-send? "3") (error 'archived))
(mobile/update "3" "1" "open")
(mobile/update "1" "0" "archived")
(check-order '("2" "4"))
(when (mobile/can-send? "3") (error 'hidden-thread))
(mobile/update "1" "0" "open")
(check-order '("1" "3" "2" "4"))
```

A resume replaces the whole directory. A thread can arrive before its
parent. Neither is a valid destination before publication.

```rbel code=resume
(mobile/begin-resume)
(mobile/update "65536" "4087" "open")
(mobile/update "2" "0" "open")
(mobile/update "4087" "0" "open")
(when (mobile/can-send? "2") (error 'partial-catalog))
(check-order '("2" "4087" "65536"))
(when (mobile/can-send? "1") (error 'stale-room))
(unless (mobile/can-send? "4087") (error 'root-id))
(unless (mobile/can-send? "65536") (error 'large-id))
(when (mobile/can-send? "65537") (error 'unknown-large-id))
(mobile/update "65536" "4087" "archived")
(check-order '("2" "4087"))
(when (mobile/can-send? "65536") (error 'archived-large-id))
(mobile/begin-resume)
(check-order nil)
(when (mobile/can-send? "2") (error 'empty-catalog))
```
