# Ordered source matching

Locate a clause in prepared text through the same public Bel call used by the
writing reviewer's proposed RBel matcher. Both sources contain 1,006 characters.
The first match starts at zero and the second starts after 1,000 characters.
The benchmark checks the exact offsets and times the search in a warm evaluator.

```rbel code
(namespace nil)
(def voice/prefix (needle haystack)
  (if (no needle) t
      (no haystack) nil
      (id (car needle) (car haystack))
      (voice/prefix (cdr needle) (cdr haystack))
      nil))

(def voice/find-clause (needle remaining offset)
  (if (voice/prefix needle remaining)
      offset
      (no remaining) (err 'clause-not-in-source)
      (voice/find-clause needle (cdr remaining) (+ offset 1))))

(set bench/source-match-zero (read '("0"))
     bench/source-match-early "targetxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
     bench/source-match-late "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxtarget")
```

```rbel id=source-match-early-1006 example
(voice/find-clause "target" bench/source-match-early bench/source-match-zero)
=> (lit num (+ nil (t)) (+ nil (t)))
```

```rbel id=source-match-late-1006 example
(voice/find-clause "target" bench/source-match-late bench/source-match-zero)
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t
  t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```
