# Compact integers and the public printer

A dynamically bound numeric printer sees the compact number. Its effect
happens once. After the binding ends, ordinary printing resumes.

```rbel example=compact-print-scoped-printer
(let calls nil
  (let custom (dyn bel/prsimple
                (fn (number stream) (set calls (bel/join 'seen calls)) (bel/prc \Y stream))
                (bel/prs 1000))
    (list custom calls (bel/prs 1000))))
=> ("Y" (seen) "1000")
```

Changing descriptor digits through an alias must affect the next integer
conversion. Noncanonical spellings and a cyclic digit tail make the
descriptor invalid. Restoring its original cells restores its value.

```rbel example=compact-print-live-descriptor
(with (number (rbel/integer/from-text "1000")
       digits (second (first (drop number 4))) tail (rest digits))
  (list (rbel/integer/to-text number)
        (do (bel/xar digits \2) (rbel/integer/to-text number))
        (do (bel/xar digits \0) (rbel/integer/compact? number))
        (do (bel/xar digits \1) (bel/xdr digits digits) (rbel/integer/compact? number))
        (do (bel/xdr digits tail) (rbel/integer/to-text number))))
=> ("1000" "2000" nil nil "1000")
```

The ordinary formatter preserves decimal spellings and labels an aliased
list containing a compact integer. The same evaluator reads a small result
after the graph-valued result.

```rbel example=compact-print-ranking-and-shared-list
'((4 999) (3 4) (2 5) (1 1) (0 0))
=> ((4 999) (3 4) (2 5) (1 1) (0 0))

'((4 1000) (3 4) (2 5) (1 1) (0 0))
=> ((4 1000) (3 4) (2 5) (1 1) (0 0))

(let row (list -1000) (list row row))
=> (#1=(-1000) #1)

7
=> 7
```
