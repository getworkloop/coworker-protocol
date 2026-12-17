# JSON number reader reproduction

This is a snapshot of the number scanner and conversion from the in-progress
JSON reader. It keeps the observed cases runnable without requiring that work.

```rbel code=json-number-reader
(namespace nil)
(define-function std/json/reader/digit? (character)
  (bel/in character \0 \1 \2 \3 \4 \5 \6 \7 \8 \9))

(define-function std/json/reader/skip-digits (text)
  (while (and text (std/json/reader/digit? (first text)))
    (set text (rest text)))
  text)

(define-function std/json/reader/require-digits (text)
  (if (not (and text (std/json/reader/digit? (first text))))
      (error 'invalid-json-number))
  (std/json/reader/skip-digits text))

(define-function std/json/reader/number-end (text)
  (if (and text (identical? (first text) \-)) (set text (rest text)))
  (if (and text (identical? (first text) \0))
      (do (set text (rest text))
          (if (and text (std/json/reader/digit? (first text)))
              (error 'invalid-json-number)))
      (set text (std/json/reader/require-digits text)))
  (if (and text (identical? (first text) \.))
      (set text (std/json/reader/require-digits (rest text))))
  (if (and text (bel/in (first text) \e \E))
      (do (set text (rest text))
          (if (and text (bel/in (first text) \+ \-)) (set text (rest text)))
          (set text (std/json/reader/require-digits text))))
  text)
```

```rbel code=json-number-value
(define-function std/json/reader/exponent (text)
  (if (not text) 0
      (with (digits (rest text)
              negative (identical? (first digits) \-))
        (if (bel/in (first digits) \+ \-) (set digits (rest digits)))
        (while (and (rest digits) (identical? (first digits) \0))
          (set digits (rest digits)))
        (let value (bel/parsenum digits bel/i10)
          (if negative (- 0 value) value)))))

(define-function std/json/reader/integer-spelling (mantissa exponent)
  (with ((whole fraction) (bel/split (function (character) (identical? character \.)) mantissa)
          digits (filter mantissa std/json/reader/digit?)
          shift (- exponent (if fraction (length (rest fraction)) 0))
          reversed (reverse digits))
    (if (all? digits (function (character) (identical? character \0)))
        (list 0)
        (do (while (and (< shift 0) (identical? (first reversed) \0))
              (set reversed (rest reversed) shift (+ shift 1)))
            (if (< shift 0) nil
                (do (while (> shift 0)
                      (set reversed (prepend reversed \0) shift (- shift 1)))
                    (list (rbel/integer/from-text
                            (append (if (identical? (first mantissa) \-) "-" nil)
                                    (reverse reversed))))))))))

(define-function std/json/reader/number (text)
  (with (remaining (std/json/reader/number-end text)
          spelling (take text (- (length text) (length remaining)))
          (mantissa exponent-text) (bel/split (function (character) (bel/in character \e \E)) spelling)
          digits (filter mantissa std/json/reader/digit?))
    (if (all? digits (function (character) (identical? character \0)))
        (list 0 remaining)
        (with (power (std/json/reader/exponent exponent-text)
                integer (std/json/reader/integer-spelling mantissa power))
          (if integer
              (list (first integer) remaining)
              (let value (bel/parsenum mantissa bel/i10)
                (while (> power 0)
                  (set value (* value 10) power (- power 1)))
                (while (< power 0)
                  (set value (/ value 10) power (+ power 1)))
                (list value remaining)))))))
```

The probes read a single number and check that no input remains.

```rbel code=probe-read
(define-function repro/json-number (text)
  (let (value remaining) (std/json/reader/number text)
    (if remaining (error 'unexpected-json-number-suffix))
    value))
```
