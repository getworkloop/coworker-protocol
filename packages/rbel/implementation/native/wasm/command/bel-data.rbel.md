# Emitting literal data

The compiler constructs an expression that recreates each literal in the runtime. A symbol can be recreated with a quote.

```rbel code
; Compile textual digits into small runtime constructors. Quoting a unary
; magnitude directly would need one Wasm local and an initializer for each
; of its pairs in the compiler, before the program even starts.
(def dc-rational-code (number)
  (sc-l4 'bw-rational (dc-quoted (n-sign number))
    (n-numerator number) (n-denominator number)))
(def dc-datum-code (x)
  (if (id (type x) 'pair)
    (if (sc-exact x) (sc-l3 'bw-number (dc-rational-code x) (dc-quoted '(+ nil (t))))
        (if (sc-four x) (if (id (car x) 'lit)
          (if (id (sc-second x) 'complex)
            (if (sc-exact (sc-third x)) (sc-exact (sc-fourth x)) nil) nil) nil) nil)
          (sc-l3 'bw-number (dc-rational-code (sc-third x)) (dc-rational-code (sc-fourth x)))
        (sc-chars x) (dc-quoted x)
        (let head (dc-datum-code (car x))
          (let tail (dc-datum-code (cdr x))
            (if (if (id (car head) 'quote) (id (car tail) 'quote) nil) (dc-quoted x)
              (sc-l3 'join head tail)))))
    (dc-quoted x)))

; Byte order also determines the result of the published charn function.
(def dc-characters () (dc-characters-from "0" nil))
(def dc-characters-from (code out)
  (if (n-equal code "256") (n-reverse out nil)
    (dc-characters-from (n-add code "1")
      (join (code-char (n-raw '+ code "1")) out))))
```

This example runs with the other compiler and runtime components loaded.

```rbel example
(dc-datum-code 'seed)
=>
(quote seed)
```
