# Repeated public sort and closure callers

The setup prepares a list of five integers. The first benchmark
sorts those same values repeatedly. The following calls exercise
other ways to pass a function over a collection.

```rbel code
(set bench-sort-integers (read '("(5 1 3 2 4)")))
```

```rbel id=repeat-bel-sort-integers example calls=8000
(sort < bench-sort-integers)
=> ((lit num (+ (t) (t)) (+ nil (t)))
    (lit num (+ (t t) (t)) (+ nil (t)))
    (lit num (+ (t t t) (t)) (+ nil (t)))
    (lit num (+ (t t t t) (t)) (+ nil (t)))
    (lit num (+ (t t t t t) (t)) (+ nil (t))))
```

```rbel id=repeat-map-two-lists example calls=1000
(map cons '(a b c) '(1 2))
=> ((a . 1) (b . 2))
```

```rbel id=repeat-capture-and-branch example calls=1000
((fn (k) (map (fn (x) (if (id x k) 'found x)) '(a b c d))) 'c)
=> (a b found d)
```

```rbel id=repeat-capture-and-rest example calls=1000
((fn (k) (map (fn (x . ys) (if (id x k) ys x)) '(a b c) '(d e f) '(g h i))) 'b)
=> (a (e h) c)
```
