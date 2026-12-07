# Building lists from arguments

A rest parameter gathers all arguments into a list. `cons` uses that
list to build nested pairs, and `append` copies the pairs in its earlier
arguments before attaching the last argument as the tail. `map` can
walk several lists together. It stops when any input list runs out.

```rbel code
(def cons args
  (reduce join args))

(def append args
  (if (no (cdr args)) (car args)
      (no (car args)) (apply append (cdr args))
                      (cons (car (car args))
                            (apply append (cdr (car args))
                                          (cdr args)))))

(def snoc args
  (append (car args) (cdr args)))

(def list args
  (append args nil))

(def map (f . ls)
  (if (no ls)       nil
      (some no ls)  nil
      (no (cdr ls)) (cons (f (car (car ls)))
                          (map f (cdr (car ls))))
                    (cons (apply f (map car ls))
                          (apply map f (map cdr ls)))))
```

```rbel code
(import "00-foundation.rbel.md")
```

```rbel example
(cons 'a 'b 'c)
=>
(a b . c)

(append '(a b) nil '(c))
=>
(a b c)

(map join '(a b c) '(x y))
=>
((a . x) (b . y))
```
