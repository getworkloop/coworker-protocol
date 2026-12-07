# Functions and sequencing

The function macro builds a closure from the current scope and a parameter list. The sequencing macro builds nested calls so earlier expressions run before the final result.

```rbel code

(mac fn (parms . body)
  (if (no (cdr body))
      `(list 'lit 'clo scope ',parms ',(car body))
      `(list 'lit 'clo scope ',parms '(do ,@body))))

(set vmark (join))

(def uvar ()
  (list vmark))

(mac do args
  (reduce (fn (x y)
            (list (list 'fn (uvar) y) x))
          args))
```

```rbel code
(import "01-variadic.rbel.md")
```

```rbel example
(do 'first 'last)
=>
last
```
