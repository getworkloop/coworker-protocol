# Reading private integers

A history replay can return the right message IDs even when the reader
changes what a program sees inside a number. Check the ordinary numerator
before timing the reader. Editing one copy must leave a second read alone.

```rbel code
(namespace nil)
(define-function check-wire-integer (digits shortened)
  (with (value (rbel/capability "read-value" digits)
         other (rbel/capability "read-value" digits))
    (unless (= (rbel/integer/to-text value) digits) (error 'wrong-integer))
    (let numerator (second (third value))
      (unless (identical? (first numerator) 't) (error 'missing-unit))
      (bel/xdr numerator nil)
      (unless (= (rbel/integer/to-text value) shortened) (error 'stale-integer))
      (unless (= (rbel/integer/to-text other) digits) (error 'shared-numerator)))))
(check-wire-integer "999" "1")
(check-wire-integer "1000" "1")
(check-wire-integer "-1000" "-1")
(check-wire-integer "65535" "1")
```
