# Test continuations

A compiled test either finishes with `(done)` or returns a request for
the host. A request names the operation, carries its arguments, and
includes the continuation to call when the host responds. An assertion
uses structural equality so pairs with equal contents can pass even when
they were allocated separately.

```rbel code
(def rt-request (operation arguments continuation)
  (join 'await (join operation (join arguments (join continuation nil)))))
(def rt-done () '(done))
(def rt-equal (a b)
  (if (id a b) t
    (if (id (type a) 'pair) (if (id (type b) 'pair)
      (if (rt-equal (car a) (car b)) (rt-equal (cdr a) (cdr b)) nil) nil) nil)))
(def rt-assert (name actual expected continuation)
  (rt-request 'assert (join name (join (rt-equal actual expected)
    (join actual (join expected nil)))) continuation))
(def rt-assert-different (name actual expected continuation)
  (rt-request 'assert (join name (join (if (rt-equal actual expected) nil t)
    (join actual (join expected nil)))) continuation))
```

`rt-equal` walks both halves of a pair. A different value in either half
makes the comparison fail.

```rbel example
(rt-equal '(left . right) (join 'left 'right))
=>
t

(rt-equal '(left . right) '(left . other))
~=>
t

(rt-done)
=>
(done)
```
