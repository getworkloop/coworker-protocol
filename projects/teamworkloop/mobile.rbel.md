# TeamWorkloop on iPhone

Start with an empty directory on each authenticated desktop-v2 connection.
Pass decoded frames to mobile/update. Keep the returned directory for the
next frame. Each row retains the conversation ID, title, parent, source,
status and announcement from the room. An update replaces a row in place.

```rbel code=directory
(namespace nil)
(define-function mobile/update (rows frame)
  (if (= "conversation" (second frame))
    (with (row (rest (third frame))
           matches (function (old) (= (first old) (first row))))
      (if (find rows matches)
          (map rows (function (old) (if (matches old) row old)))
          (append rows (list row))))
    rows))
```

Render mobile/list in order. Indent rows with a nonzero parent. Use the
first field as the navigation target, even if two titles match. Keep
archived rows in the directory for links and restoration.

```rbel code=list
(define-function mobile/list (rows)
  (with (active (filter rows (function (row)
                   (= "open" (second (drop row 3)))))
         roots (filter active (function (row) (= 0 (third row)))))
    (apply append (map roots (function (root)
      (bel/cons root (filter active (function (row)
        (= (first root) (third row))))))))))
```

## Room events

The native host passes an incoming JSON line as data. Return the visible
directory after an edit and route posts by conversation ID.

During a resume handshake the host sends each catalog entry once before
ready. Accumulate these entries in reverse order and render the directory
once. Ordinary joins and subsequent live edits still publish each update.

```rbel code=events
(set mobile/rows nil mobile/batching nil)
(define-function mobile/directory ()
  (bel/cons 'array (map (mobile/list mobile/rows) (function (row) (bel/cons 'array row)))))
(define-function mobile/receive (line)
  (with (frame (std/json/decode-tagged line) kind (second frame))
    (if (= kind "sync")
          (do (set mobile/rows nil mobile/batching t) frame)
        (and mobile/batching (= kind "conversation"))
          (do (set mobile/rows (bel/cons (rest (third frame)) mobile/rows))
              '(array "staged"))
        (and mobile/batching (= kind "ready"))
          (do (set mobile/rows (reverse mobile/rows) mobile/batching nil)
              (list 'array "ready" (mobile/directory)))
        (= kind "conversation")
          (do (set mobile/rows (mobile/update mobile/rows frame))
              (list 'array "list" (mobile/directory)))
        (= kind "message")
          (let (_ _ ref author text source receipt room) (take frame 8)
            (list 'array "post" room ref author text source receipt))
        frame)))
```

## Sending a message

Swift passes the decimal conversation ID before writing a message. The
destination must appear in the current directory. An open thread under
an archived parent is hidden. During resume the directory is incomplete
until ready arrives.

The incoming decoder keeps large IDs as decimal text to avoid allocating
a long unary integer. Compare both forms using their decimal digits.

```rbel code=send
(define-function mobile/id-text (id)
  (if (and (pair? id) (identical? 'number (first id)))
      (second id)
      (rbel/integer/to-text id)))

(define-function mobile/can-send? (room)
  (and (not mobile/batching)
       (if (find (mobile/list mobile/rows)
                 (function (row) (= room (mobile/id-text (first row)))))
           t nil)))
```
