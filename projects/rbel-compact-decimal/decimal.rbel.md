# Compact decimal experiment

This experiment uses the JSON number scanner from the reproduction fixture.
It keeps a decimal as its signed coefficient, the count of fractional digits,
and the exponent spelling. Its exact value is coefficient × 10^(exponent −
fractional digits). The exponent stays text, so reading it does not allocate a
unary number or expand the result. The original spelling is retained for exact
round trips. This is an experimental tagged value, not an RBel number.

```rbel code=compact-decimal
(load "../rbel-json-number-cases/reader.rbel.md")

(def repro/compact-decimal (text)
  (let remaining (std/json/reader/number-end text)
    (if remaining (err 'unexpected-json-number-suffix))
    (withs ((mantissa exponent-text) (split (fn (c) (in c \e \E)) text)
            (whole fraction) (split (fn (c) (id c \.)) mantissa)
            digits (keep std/json/reader/digit? mantissa)
            coefficient (append (if (id (car mantissa) \-) "-" nil) digits)
            scale (if fraction (len (cdr fraction)) 0)
            exponent (if exponent-text (cdr exponent-text) "0"))
      (list 'compact-decimal coefficient scale (append exponent nil) (append text nil)))))

(def repro/compact-decimal-parts (value)
  (list (append (cadr value) nil) (caddr value) (append (car (cdr (cdr (cdr value)))) nil)))

(def repro/compact-decimal-to-text (value)
  (append (car (cdr (cdr (cdr (cdr value))))) nil))

; Match the number reader's (value remaining) interface for a JSON container.
(def repro/compact-json-reader (text)
  (let remaining (std/json/reader/number-end text)
    (let spelling (first (- (len text) (len remaining)) text)
      (list (repro/compact-decimal spelling) remaining))))
```
