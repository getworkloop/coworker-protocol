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
(namespace mobile)
(set rows nil batching nil)

(define-function visible ()
  (with (active (filter rows (function (row) (= "open" (third row))))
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
(define-function begin-resume ()
  (set rows nil batching t))
(export begin-resume)

(define-function add (id parent status)
  (let row (list id parent status)
    (set rows
      (if batching (bel/cons row rows)
          (append rows (list row))))))
(export add)

(define-function edit (id parent status)
  (let row (list id parent status)
    (set rows
      (map rows (function (old) (if (= (first old) id) row old))))))
(export edit)

(define-function publish ()
  (when batching
    (set rows (reverse rows) batching nil))
  (visible))
(export publish)
```

## Sending a message

Only a visible destination in a complete directory can receive a message.

```rbel code=send
(define-function can-send? (room)
  (and (not batching) (contains? (visible) room)))
(export can-send?)
```
