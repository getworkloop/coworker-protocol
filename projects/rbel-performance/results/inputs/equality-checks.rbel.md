# Binary and variadic equality checks

Check public comparison with distinct, separately constructed pair spines,
including shared tails and a mutation after an earlier successful comparison.

```rbel example=public-equality
(=)
=> t

(= '(x . y))
=> t

(= nil 'x)
=> nil

(= 'x nil)
=> nil

(= \a \a \a)
=> t

(= 'x (join 'x nil))
=> nil

(= (join 'x nil) 'x)
=> nil

(= (join '(a b) 'tail) (join '(a b) 'tail))
=> t

(= '(a (b . c)) '(a (b . d)))
=> nil

(= '(x (y . z)) '(x (y . z)) '(x (y . different)))
=> nil

(= '(x (y . z)) '(x (y . z)) '(x (y . z)))
=> t

(let tail (join 'b 'c)
  (let left (join 'a tail)
    (let right (join 'a (join 'b 'c))
      (let before (= left right)
        (let changed (xdr tail 'different)
          (list before (= left right) (= left (join 'a tail))))))))
=> (t nil t)
```

The bootstrap runtime's equality also handles pairs and mixed argument counts.

```rbel code runtime
(if (and (=)
         (= 'singleton)
         (= \a \a)
         (no (= 'x (join 'x nil)))
         (no (= (join 'x nil) 'x))
         (no (= 'a 'b))
         (= '(first . last) (join 'first 'last))
         (no (= '(head (left . tail)) '(head (right . tail))))
         (= '(a b) '(a b) '(a b))
         (no (= '(a b) '(a b) '(a c))))
    t (err 'runtime-tree-equality))
```
