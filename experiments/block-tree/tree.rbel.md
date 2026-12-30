# Persistent ordered blocks

Rows are pairs of text. Internal rows map inclusive maxima to opaque
child handles. The empty root is nil. Keys use code point order.

```rbel code
(namespace bt)
(def bt-less (x y)
  (if (not y) nil
      (not x) t
      (bel/id (first x) (first y)) (bt-less (rest x) (rest y))
      (< (rbel/char-codepoint (first x)) (rbel/char-codepoint (first y)))))

(def bt-read (ref) (rbel/capability "read" ref))
(def bt-pack (kind rows)
  (list (first (first (reverse rows)))
        (rbel/capability "append" (prepend rows kind))))

(def bt-seek (rows key)
  (if (and rows (bt-less (first (first rows)) key))
      (bt-seek (rest rows) key)
      rows))

(def bt-get (root key)
  (if root
      (with (node (bt-read root) row (first (bt-seek (rest node) key)))
        (if row
            (if (= (first node) "b") (bt-get (second row) key)
                (= (first row) key) (second row))))))
```

A replacement returns zero, one or two descriptors. Empty children
disappear. A right-edge insertion descends through the last child even
when the new key exceeds its maximum.

```rbel code
(def bt-edit (kind rows key val)
  (if (and rows (rest rows) (bt-less (first (first rows)) key))
      (bel/join (first rows) (bt-edit kind (rest rows) key val))
      (= kind "b")
      (bel/append (bt/bt-change (second (first rows)) key val) (rest rows))
      (with (row (list key val) old (first (first rows)))
        (if (not rows) (if val (list row))
            (= old key) (if val (bel/join row (rest rows)) (rest rows))
            (not val) rows
            (bt-less old key) (list (first rows) row)
            (bel/join row rows)))))

(def bt-change (root key val)
  (with (node (if root (bt-read root) (list "l"))
         kind (first node)
         rows (bt-edit kind (rest node) key val))
    (if (drop rows 16)
        (list (bt-pack kind (take rows 8)) (bt-pack kind (drop rows 8)))
        rows (list (bt-pack kind rows)))))

(def bt-put (root key val)
  (let parts (bt/bt-change root key val)
    (if (rest parts) (second (bt-pack "b" parts)) (second (first parts)))))
(def bt-delete (root key) (bt-put root key nil))
```

The cursor keeps pending right siblings at each level. Stop at the
exclusive upper bound, first prefix mismatch or requested page size.

```rbel code
(def bt-walk (root low high prefix left pending)
  (with (node (bt-read root) rows (bt-seek (rest node) low))
    (if (= (first node) "l")
        (bt/bt-emit rows high prefix left pending)
        rows (bt-walk (second (first rows)) low high prefix left
                      (bel/join (rest rows) pending)))))
(def bt-next (pending high prefix left)
  (if pending
      (let rows (first pending)
        (if rows (bt-walk (second (first rows)) nil high prefix left
                          (bel/join (rest rows) (rest pending)))
            (bt-next (rest pending) high prefix left)))))
(def bt-emit (rows high prefix left pending)
  (if (> left 0)
      (if (not rows) (bt-next pending high prefix left)
          (let key (first (first rows))
            (if (and (or (not high) (bt-less key high))
                     (or (not prefix) (starts-with? key prefix)))
                (bel/join (first rows)
                  (bt/bt-emit (rest rows) high prefix (- left 1) pending)))))))
(def bt-range (root low high count)
  (if root (bt-walk root low high nil count nil)))
(def bt-prefix (root prefix count)
  (if root (bt-walk root prefix nil prefix count nil)))
```

Bulk input is strictly increasing and unique, in batches of 256 with
one possibly short final batch. Keep a reversed partial level per height.
Carry full levels upward. Flush short levels only at the end.

```rbel code
(def bt-leaves (rows)
  (if rows (bel/join (bt-pack "l" (take rows 16)) (bt-leaves (drop rows 16)))))
(def bt-carry (levels item)
  (let level (bel/join item (first levels))
    (if (drop level 15)
        (bel/join nil (bt-carry (rest levels) (bt-pack "b" (reverse level))))
        (bel/join level (rest levels)))))
(def bt-batch (levels rows)
  (bt-carry levels (bt-pack "b" (bt-leaves rows))))
(def bt-finish (levels)
  (let level (first levels)
    (if (not levels) nil
        (not level) (bt-finish (rest levels))
        (and (not (rest levels)) (not (rest level))) (second (first level))
        (bt-finish (bt-carry (rest levels) (bt-pack "b" (reverse level)))))))

(def bt-visit (root)
  (if root
      (let node (bt-read root)
        (if (= (first node) "l") (rbel/capability "check" (rest node))
            (bt/bt-children (rest node))))))
(def bt-children (rows)
  (if rows (do (bt-visit (second (first rows))) (bt/bt-children (rest rows)))))
```

```rbel code
(export bt-less)
(export bt-children)
(export bt-change)
(export bt-emit)
(export bt-put)
(export bt-delete)
(export bt-range)
(export bt-prefix)
(export bt-get)
(export bt-batch)
(export bt-finish)
(export bt-visit)
```
