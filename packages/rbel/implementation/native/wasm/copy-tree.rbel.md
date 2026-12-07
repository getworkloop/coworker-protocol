# Copying a tree

Copy each pair recursively and leave its atoms alone. The result has the same shape, including any dotted tails, but each pair is freshly allocated.

```rbel code
; Reconstruct pairs recursively, preserving every atom unchanged.
(def copy-tree (x)
  (if (id (type x) 'pair)
      (join (copy-tree (car x)) (copy-tree (cdr x)))
      x))
```

```rbel example
(copy-tree '(a (b) . c))
=>
(a (b) . c)

(let original '(a . b) (id original (copy-tree original)))
~=>
t
```
