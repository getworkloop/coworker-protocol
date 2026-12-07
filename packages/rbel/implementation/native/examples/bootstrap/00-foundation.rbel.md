# Nil, atoms, and walking a list

`no` tests for nil, and `atom` tests whether a value is anything other
than a pair. `all` asks whether a predicate holds for every item. `some`
returns the tail starting at the first match, so the caller can use the
match and the items that follow it. `reduce` combines a nonempty list,
starting from the right.

```rbel code
; Bel in Bel. 9 October 2019, 9:14 GMT


(def no (x)
  (id x nil))

(def atom (x)
  (no (id (type x) 'pair)))

(def all (f xs)
  (if (no xs)      t
      (f (car xs)) (all f (cdr xs))
                   nil))

(def some (f xs)
  (if (no xs)      nil
      (f (car xs)) xs
                   (some f (cdr xs))))

(def reduce (f xs)
  (if (no (cdr xs))
      (car xs)
      (f (car xs) (reduce f (cdr xs)))))

```

```rbel example
(no nil)
=>
t

(all atom '(red blue))
=>
t

(some atom '((red) blue green))
=>
(blue green)

(reduce join '(a b c))
=>
(a b . c)
```
