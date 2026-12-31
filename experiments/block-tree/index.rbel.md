# CWR immutable index adapter

Install after the runtime and before enabling block roots on a graph.
Only tagged entity and relationship trees use blocks. Retries, session
dependencies and count contributions keep their normal representation.

```rbel code
(namespace blocks)
(require "tree.rbel.md")
(def encode (x) (rbel/capability "write-datum" x))
(def decode (s) (rbel/capability "read-datum" s))
(def empty () (list 'blocks nil))


; The printed routing characters in postings are redundant. Keep
; the original tuple, column identities, pin and relationship target.
(def route (path)
  (if (character? (first path))
      (if (string? path) (prepend path \i)
          (append (take path 4) (encode (drop path 4))))
      (encode (filter path (function (x) (not (character? x)))))))

; Keep large postings outside the path-copy leaves. Split on characters
; so even a four-byte scalar fits the store's one MiB limit.
(def seal (value path)
  (with (s (encode value) parts nil)
    (set parts (if (> (length s) 240000)
                   (rbel/capability "split-text" s) (list s)))
    (list (map parts (function (part) (rbel/capability "append" part)))
      (when (and (character? (first path)) (pair? value))
        (filter (map (second value) (function ((field links)) (second (second links))))
                (function (id) id))))))
(def open-value (descriptor)
  (let parts (first descriptor)
    (when parts
      (if (not (rest parts)) (decode (rbel/capability "read" (first parts)))
          (decode (rbel/capability "join-text"
                    (map parts (function (part) (rbel/capability "read" part)))))))))
(def fetch (tree path)
  (open-value (bt/bt-get (second tree) (route path))))
(def put (tree path value)
  (list 'blocks (bt/bt-put (second tree) (route path) (when value (seal value path)))))

; Offline import from a validated checkpoint. No schema inference here.
; CWR has already resolved revisions and built every declared posting.
(def rows (tree prefix entities)
  (with (pending tree result nil)
    (while pending
      (let (k v) (bel/pop pending)
        (if (identical? k 'entry)
            (when v
              (let path (reverse prefix)
                (when (and entities (character? (first path)))
                  (set v (list (first v)
                    (map (second v) (function ((field links))
                      (list field (list (first links) (blocks/import-tree (second links) nil)
                                        (third links)))))
                    (third v))))
                (bel/push (list (route path) (seal v path)) result)))
            (set result (append (rows v (prepend prefix k) entities) result)))))
    result))
; Bulk import orders the same text keys as bt-less. Keep the leaf
; layout, row encoding, branch construction and all point reads in RBel.
(def ordered (items)
  (if (< (length items) 9)
      (sort items (function (a b) (bt/bt-less (first a) (first b))))
      (rbel/capability "sort-text-rows" items)))
(def progress (phase count)
  (rbel/write-text (append phase " " (to-text count) (list \lf)) rbel/stderr))
(def import-tree (tree entities)
  (with (pending (rows tree nil entities) levels nil)
    (progress "collected" (length pending))
    (set pending (ordered pending))
    (progress "sorted" (length pending))
    (while pending
      (set levels (bt/bt-batch levels (take pending 256))
           pending (drop pending 256)))
    (progress "packed" (length levels))
    (list 'blocks (bt/bt-finish levels))))
(def migrate (state)
  (append (take state 4)
    (list (map (third (drop state 2))
      (function ((kind tree)) (list kind (import-tree tree t)))))
    (drop state 5)))
(export import-tree)
(export migrate)
(export empty)

(export fetch)
(export put)
```
