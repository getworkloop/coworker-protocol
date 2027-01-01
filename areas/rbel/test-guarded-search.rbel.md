# Guarded searches over versioned rows

Two separately allocated keys compare equal. Both rows at checkpoint two
qualify, so their physical order decides which object the caller receives.
Repeat the search before editing its list and one nested key through aliases.

```rbel example=guarded-find-keeps-first-row-identity
(with (key (list 'resource 'a)
       equal-key (list 'resource 'a)
       other (list 'resource 'b)
       old (list key 1 nil 'old)
       left (list equal-key 2 nil 'left 'metadata)
       right (list key 2 nil 'right)
       rows (list left right old)
       split nil legacy nil
       lookup (function (wanted at)
         (find rows (function ((ref version readers data . metadata))
           (and (= wanted ref) (<= version at)
                (or (not split) (if legacy (not metadata) metadata))))))
       spine rows key-tail (rest equal-key))
  (repeat 8 (lookup key 2))
  (list (identical? key equal-key)
        (identical? left (lookup key 2)) (identical? old (lookup equal-key 1))
        (do (bel/xar spine right) (bel/xar (rest spine) left)
            (identical? right (lookup equal-key 2)))
        (do (bel/xar key-tail 'b) (identical? left (lookup other 2)))
        (identical? right (lookup key 2))
        (do (bel/xar key-tail 'a) (lookup other 2))
        (do (set split t) (identical? left (lookup key 2)))
        (do (set legacy t) (identical? right (lookup key 2)))
        (do (set split nil) (identical? old (lookup key 1)))))
=> (nil t t t t t nil t t t)
```

The residual runs only after the key and bound pass. Its first invocation
edits a later row's key. The second invocation sees that edit.

```rbel example=guarded-find-residual-edits-later-row
(with (key 'a limit 2 seen nil
       changed (list 'b 1 nil 'second)
       rows (list (list 'b 0 nil 'wrong-key) (list 'a 3 nil 'too-new)
                  (list 'a 1 nil 'first) changed)
       hit (find rows (function ((ref version readers data . metadata))
             (and (= key ref) (<= version limit)
                  (do (set seen (prepend seen data))
                      (if (identical? data 'first)
                          (do (bel/xar changed 'a) nil)
                          t))))))
  (list (identical? changed hit) seen))
=> (t (second first))
```

A replacement comparison records its arguments and changes eligibility.
A shadowed negation also runs when the captured split flag is empty.

```rbel example=guarded-find-observes-shadowed-operators
(with (calls nil rows '((no 3 () first) (yes 1 () second)) key 'yes at 1
       split nil legacy nil)
  (list
    (let = (function (wanted ref) (set calls (prepend calls ref)) t)
      (let <= (function (version bound) (set calls (prepend calls version)) t)
        (find rows (function ((ref version readers data . metadata))
          (and (= key ref) (<= version at)
               (or (not split) (if legacy (not metadata) metadata)))))))
    calls
    (let not (function (value) (set calls (prepend calls 'negated)) nil)
      (find rows (function ((ref version readers data . metadata))
        (and (= key ref) (<= version at)
             (or (not split) (if legacy (not metadata) metadata))))))
    calls))
=> ((no 3 nil first) (3 no) nil (negated 3 no))
```

A row binding can hide a capture with the same name. The first row has a
true split field and no metadata. Only the second row passes its residual.

```rbel example=guarded-find-respects-row-binding
(with (split nil legacy nil key 'x at 2
       first-row (list 'x 2 t 'skip) second-row (list 'x 1 nil 'keep)
       rows (list first-row second-row))
  (identical? second-row
    (find rows (function ((ref version split data . metadata))
      (and (= key ref) (<= version at)
           (or (not split) (if legacy (not metadata) metadata)))))))
=> t
```

Dungeon Crawler reads a different resource through the public session API.
Read an old version by its exact checkpoint, revoke the grant for the next
call, then read the latest version with the grant restored.

```rbel example=guarded-find-dungeon-historical-grant
(do (require "~@/areas/rbel/benchmark-graph-setup.rbel.md")
    (with (base dungeon-crawler/graph ref dungeon-crawler/inbox-ref
           prior (second (cwr/get--graph-state base))
           next (list ref 1 '(gm) '((items (updated))))
           graph (list (first base) (list (list 1 (prepend prior next) nil)))
           session (cwr/open--session graph 'gm 'gm-person-integration)
           read (function (at grants)
                  (record/get (cwr/read--resource-version session ref at grants) 'data)))
      (list (read 0 '(gm-read-grant))
            (try msg (read 0 nil) msg 'unexpected)
            (read 'latest '(gm-read-grant)))))
=> (((items nil)) permission-denied ((items (updated))))
```
