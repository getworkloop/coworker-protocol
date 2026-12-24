# TeamWorkloop on iPhone

Swift keeps the title and message history for each conversation. The
directory decides which conversations appear, in what order, and where a
member can send. Each connection starts with a fresh directory.

## Visible conversations

A row holds a conversation ID, its parent ID and its status. IDs are
decimal text throughout the directory. An open channel appears with its
open threads immediately below it. Archiving a channel hides its threads
without losing their positions.

```rbel code=directory
(namespace nil)
(set mobile/rows nil mobile/batching nil)

(define-function mobile/visible ()
  (with (active (filter mobile/rows (function (row) (= "open" (third row))))
         roots (filter active (function (row) (= "0" (second row)))))
    (apply append (map roots (function (root)
      (bel/cons (first root)
        (map (filter active (function (row) (= (first root) (second row))))
             first)))))))
```

## Directory changes

Swift knows which IDs it has seen on this connection. During resume,
collect new rows in reverse order until Swift accepts the ready frame.
A thread can arrive before its parent. A live edit can also arrive during
replay. Replace the row in place so the first publication restores the
original order with the latest status for each conversation.

```rbel code=changes
(define-function mobile/begin-resume ()
  (set mobile/rows nil mobile/batching t))

(define-function mobile/add (id parent status)
  (let row (list id parent status)
    (set mobile/rows
      (if mobile/batching (bel/cons row mobile/rows)
          (append mobile/rows (list row))))))

(define-function mobile/edit (id parent status)
  (let row (list id parent status)
    (set mobile/rows
      (map mobile/rows (function (old) (if (= (first old) id) row old))))))

(define-function mobile/publish ()
  (when mobile/batching
    (set mobile/rows (reverse mobile/rows) mobile/batching nil))
  (mobile/visible))
```

## Sending a message

Only a visible destination in a complete directory can receive a message.

```rbel code=send
(define-function mobile/can-send? (room)
  (and (not mobile/batching) (contains? (mobile/visible) room)))
```
