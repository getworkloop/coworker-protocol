# Public sorting, fold and closure calls

Start with lists of one and two elements. Sorting by length puts
the longer lists first. Compare that public call with the separate
closure and fold examples below.

```rbel id=repeat-bel-sort-by-length example calls=1000
(sort (of > len) '((a b) (c) (d e) (f)))
=> ((a b) (d e) (c) (f))
```

```rbel id=repeat-vm-captured-fixed-two example timing=closure calls=8000
(((rbel-closure (result) (rbel-closure (first second) result)) 'answer)
 'answer 'second)
=> answer
```

```rbel id=repeat-foldl-eight example calls=1000
(foldl cons nil '(a b c d e f g h))
=> (h g f e d c b a)
```

```rbel id=repeat-foldr-eight example calls=1000
(foldr cons nil '(a b c d e f g h))
=> (a b c d e f g h)
```
