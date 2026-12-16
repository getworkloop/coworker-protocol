# Search and list traversal

Reverse lookup returns the first matching pair, including after a write.

```rbel example=gets-entry-identity
(let first (join 'first "01")
  (id first (gets "01" (list first (join 'second "01")))))
=> t

(let entry (join 'first "01")
  (do (xdr entry "10") (id entry (gets "10" (list entry)))))
=> t
```

A custom comparison replaces structural equality.

```rbel example=gets-comparison
(bel/car (gets "01" '((first . "11") (second . "01")) (fn (key value) t)))
=> first

(bel/car (gets '(a b) '((first a b))))
=> first

(bel/car (gets nil '((first) (second))))
=> first

(gets "10" '((first . "01")))
=> nil
```

Deduplication keeps the first occurrence under the selected comparison.

```rbel example=dedup-first-occurrences
(bel/dedup "AéAaé")
=> "Aéa"

(bel/dedup "abc" (fn (left right) t))
=> "a"

(bel/dedup '(a (a) a (a)))
=> (a (a))

(bel/dedup nil)
=> nil
```

The predicate changes the search key after the first match. Only reached values appear in the log.

```rbel example=find-live-key
(bel/with (key 'b seen nil rows '((a x) (b y) (a x) (c z) (c w)))
  (let match (bel/find (fn ((k v)) (and (= key k)
                    (do (push v seen) (set key 'c) (id v 'z)))) rows)
    (list match seen)))
=> ((c z) (z y))
```

The first candidate edits a later row. The search returns that same row with its new value.

```rbel example=find-live-row
(bel/with (seen nil rows '(((a x) skip) ((b y) first) ((c x) skip) ((d y) second)))
  (let hit (bel/find (fn ((r value))
             (and (pair r) (id 'y (bel/cadr r))
                  (do (push value seen)
                      (if (id value 'first)
                          (do (xar (bel/cdr (bel/car (bel/caddr rows))) 'y)
                              (xar (bel/cdr (bel/caddr rows)) 'changed)
                              nil)
                          t)))) rows)
    (list (id hit (bel/caddr rows)) seen)))
=> (t (changed first))
```

Dynamic and lexical bindings can replace length or its composition helper.

```rbel example=len-shadowing
(dyn compose (fn fs (fn args 'shadow)) (bel/len '(a)))
=> shadow

(dyn bel/len (fn (xs) 'shadow) (bel/len '(a)))
=> shadow

(let bel/len (fn (xs) 'shadow) (bel/len '(a)))
=> shadow
```

Counting the list spine leaves a cycle inside an element untouched.

```rbel example=len-cyclic-element
(let payload (list 'cycle)
  (let changed (xdr payload payload)
    (let count (bel/len (list payload))
      (let restored (xdr payload nil) (= count (bel/len '(item)))))))
=> t
```

Spaces, tabs and line endings separate words. A nonbreaking space stays in the word.

```rbel example=tokens-whitespace
(tokens (append "  one" (list \tab) "two" (list \cr \lf) " three  "))
=> ("one" "two" " three")
```

An explicit comma skips empty fields. The same default call observes a new whitespace predicate.

```rbel example=tokens-delimiters
(tokens "one,two,,three" \,)
=> ("one" "two" "three")

(let split (fn () (tokens "one,two"))
  (list (split) (do (def whitec (character) (id character \,)) (split))))
=> (("one,two") ("one" "two"))
```
