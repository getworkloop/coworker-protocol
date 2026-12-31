# Resolve a citation for a coworker

The caller supplies the authenticated session and the full audience of the
answer. Check both current conversation access and the original snapshot.
A grant can cite the result without changing the operations it authorizes.

```rbel code
(namespace intent)
(require "~cwr")
(define-function read--snapshot (session audience target revision)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
         checkpoint (first (cwr/get--graph-state graph))
         shared (function (ref)
           (let row (safe (cwr/read--application graph actor ref checkpoint))
             (when (and row (all? audience (function (reader) (contains? (third row) reader))))
               (third (rest row)))))
         snapshot (and (> revision 0) (shared target)
                       (shared (cwr/create--ref graph 'intent revision))))
    (when (and snapshot (= target (record/get snapshot 'conversation_ref))
               (= revision (record/get snapshot 'revision)))
      snapshot)))
(export read--snapshot)
```

## Change one bullet

The host checks the expected revision before looking up IDs. A move
removes the selected row first, then inserts it before the named row.
Zero means the end. Copy the list so a pinned snapshot keeps its order.

```rbel code=move
(define-function move--bullet (rows row before)
  (with (remaining (filter rows (function (item) (not (= (first item) (first row)))))
         prefix nil)
    (if (= before (first row)) "invalid-position"
        (and (> before 0) (not (get before remaining))) "unknown-bullet"
        (do (while (and remaining (not (= before (first (first remaining)))))
              (set prefix (prepend prefix (first remaining)) remaining (rest remaining)))
            (append (reverse prefix) (prepend remaining row))))))
```

The input adapter checks the new section and text. Check the size of the
result here, where the other bullets are available. Keep ID allocation in
the same store operation Desktop uses.

```rbel code=change
(define-function change--bullet (rows action fields)
  (with (id (record/get fields 'bullet)
         row (when id (get id rows))
         section (record/get fields 'section)
         text (record/get fields 'text))
    (if (identical? action 'add--intent_bullet) (append rows (list (list 0 section text)))
        (not row) "unknown-bullet"
        (identical? action 'remove--intent_bullet)
        (filter rows (function (item) (not (= id (first item)))))
        (identical? action 'move--intent_bullet) (move--bullet rows row (record/get fields 'before))
        (identical? action 'edit--intent_bullet)
        (map rows (function (item)
          (if (= id (first item))
              (list id (or section (second item)) (or text (third item)))
              item)))
        "invalid-input")))

(define-function bullet-request (rows action fields)
  (let changed (change--bullet rows action fields)
    (if (and changed (string? changed)) changed
        (or (> (length changed) 128)
            (> (or (reduce (map changed (function (item) (length (third item)))) +) 0)
               (rbel/integer/from-text "16384"))) "intent-too-large"
        (prepend changed "save"))))
(export bullet-request)
```
