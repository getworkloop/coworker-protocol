# JSON number reader reproduction

This is a snapshot of the number scanner and conversion from the in-progress
JSON reader. It keeps the observed cases runnable without requiring that work.

```rbel code=json-number-reader
(namespace nil)
(def std/json/reader/digit? (character)
  (in character \0 \1 \2 \3 \4 \5 \6 \7 \8 \9))

(def std/json/reader/skip-digits (text)
  (while (and text (std/json/reader/digit? (car text)))
    (set text (cdr text)))
  text)

(def std/json/reader/require-digits (text)
  (if (no (and text (std/json/reader/digit? (car text))))
      (err 'invalid-json-number))
  (std/json/reader/skip-digits text))

(def std/json/reader/number-end (text)
  (if (and text (id (car text) \-)) (set text (cdr text)))
  (if (and text (id (car text) \0))
      (do (set text (cdr text))
          (if (and text (std/json/reader/digit? (car text)))
              (err 'invalid-json-number)))
      (set text (std/json/reader/require-digits text)))
  (if (and text (id (car text) \.))
      (set text (std/json/reader/require-digits (cdr text))))
  (if (and text (in (car text) \e \E))
      (do (set text (cdr text))
          (if (and text (in (car text) \+ \-)) (set text (cdr text)))
          (set text (std/json/reader/require-digits text))))
  text)
```

```rbel code=json-number-value
(def std/json/reader/exponent (text)
  (if (no text) 0
      (withs (digits (cdr text)
              negative (id (car digits) \-))
        (if (in (car digits) \+ \-) (set digits (cdr digits)))
        (while (and (cdr digits) (id (car digits) \0))
          (set digits (cdr digits)))
        (let value (parsenum digits i10)
          (if negative (- 0 value) value)))))

(def std/json/reader/integer-spelling (mantissa exponent)
  (withs ((whole fraction) (split (fn (character) (id character \.)) mantissa)
          digits (keep std/json/reader/digit? mantissa)
          shift (- exponent (if fraction (len (cdr fraction)) 0))
          reversed (rev digits))
    (if (all (fn (character) (id character \0)) digits)
        (list 0)
        (do (while (and (< shift 0) (id (car reversed) \0))
              (set reversed (cdr reversed) shift (+ shift 1)))
            (if (< shift 0) nil
                (do (while (> shift 0)
                      (set reversed (cons \0 reversed) shift (- shift 1)))
                    (list (rbel/integer/from-text
                            (append (if (id (car mantissa) \-) "-" nil)
                                    (rev reversed))))))))))

(def std/json/reader/number (text)
  (withs (remaining (std/json/reader/number-end text)
          spelling (take text (- (len text) (len remaining)))
          (mantissa exponent-text) (split (fn (character) (in character \e \E)) spelling)
          digits (keep std/json/reader/digit? mantissa))
    (if (all (fn (character) (id character \0)) digits)
        (list 0 remaining)
        (withs (power (std/json/reader/exponent exponent-text)
                integer (std/json/reader/integer-spelling mantissa power))
          (if integer
              (list (car integer) remaining)
              (let value (parsenum mantissa i10)
                (while (> power 0)
                  (set value (* value 10) power (- power 1)))
                (while (< power 0)
                  (set value (/ value 10) power (+ power 1)))
                (list value remaining)))))))
```

The probes read a single number and check that no input remains.

```rbel code=probe-read
(def repro/json-number (text)
  (let (value remaining) (std/json/reader/number text)
    (if remaining (err 'unexpected-json-number-suffix))
    value))
```
