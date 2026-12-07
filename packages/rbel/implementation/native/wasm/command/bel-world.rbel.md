# Looking up world bindings

Global bindings pair names with mutable cells. A lookup needs the binding itself so mutation can update the same cell.

```rbel code
; Runtime support for Bel programs with a mutable global environment.
; The first cell of globe stays in place: user closures and the published
; evaluator can retain its identity while new globals are installed.
(def bw-global (name ctx)
  (let cache (car (car ctx))
    (let key (if (id (type name) 'symbol) (car (nom name)) nil)
      (let bucket (mx-assoc key (cdr cache))
        (let hit (if bucket (mx-assoc name (cdr bucket)) nil)
          (if hit (cdr hit)
            (let cell (mx-assoc name (mx-globals ctx))
              (let entry (join name cell)
                (do (if bucket (xdr bucket (join entry (cdr bucket)))
                      (xdr cache (join (join key (mx-list entry)) (cdr cache))))
                    (if (id name 'vmark) (xdr (mx-fourth ctx) cell) nil)
                    cell)))))))))
(def bw-invalidate (ctx)
  (do (bf-fast-reset) (xdr (car (car ctx)) nil) (xdr (mx-fourth ctx) nil)))
(def bw-new-cell (name ctx)
  (let globe (mx-globals ctx)
    (let cell (join name nil)
      (do (bw-invalidate ctx) (xdr globe (join cell (cdr globe)))
          (if (id name 'vmark) (xdr (mx-fourth ctx) cell) nil)
          cell))))
; Capture the template expander when installing a macro. A newly defined
; bquote can then use existing macros while its helpers are being defined.
; Keep this metadata outside the public (lit mac ...) representation.
(def mx-remember-macro (value ctx)
  (if (mx-tag value 'mac)
    (let cache (mx-fourth ctx)
      (if cache
        (if (mx-assoc value (car cache)) nil
          (let current (mx-global-binding 'bquote ctx)
            (if current
              (xar cache (join (join value (join 'bquote (cdr current))) (car cache))) nil))) nil))
    nil))
(def bw-define (name value ctx)
  (let old (mx-assoc name (mx-globals ctx))
    (do (bf-fast-reset) (mx-remember-macro value ctx)
        (xdr (if old old (bw-new-cell name ctx)) value))))
(def bw-primitives (names ctx)
  (if names (do (bw-define (car names) (mx-list 'lit 'prim (car names)) ctx)
                (bw-primitives (cdr names) ctx)) nil))
(def bw-context (characters)
  (let cell (join 'globe nil)
    (let globe (mx-list cell)
      (let ctx (mx-list (join (join (join nil nil) nil) globe) bw-hook nil (join nil nil) nil)
        (do (xdr cell globe)
            (bw-primitives (mx-primitives) ctx)
            (bw-define 'bquote (mx-list 'lit 'mac (mx-list 'lit 'prim 'mx-bquote)) ctx)
            (bw-define 'chars characters ctx)
            (bw-define 'ins nil ctx)
            (bw-define 'outs nil ctx)
            ctx)))))
; globe and its binding cells are ordinary mutable pairs. Invalidate cached
; lookups before a user write, including writes through an alias to globe.
(def bw-store (head cell value ctx)
  (do (mx-remember-macro value ctx) (bw-invalidate ctx)
      (if head (xar cell value) (xdr cell value))))
(def bw-variable-place (name create env ctx)
  (let cell (mx-binding name env ctx)
    (if cell (mx-list cell 'd)
        (if create (id (type name) 'symbol) nil) (mx-list (bw-new-cell name ctx) 'd)
        (err (mx-list 'unbound-place name)))))
(def bw-hook (op args env ctx fuel)
  (if (id op 'mx-global) (bw-global (car args) ctx)
      (id op 'coin) (if args (err 'too-many-arguments) (coin))
      (id op 'mx-define) (bw-define (car args) (mx-second args) ctx)
      (id op 'mx-unbound) (err (mx-list 'unbound (car args)))
      (id op 'char-code)
        (bw-number (bw-rational '+ (mx-fourth (char-code (car args))) "1") '(+ nil (t)))
      (id op 'code-char) (bw-code-char (car args))
      (mx-member op '(xar xdr))
        (if (cdr (cdr args)) (err 'too-many-arguments)
          (bw-store (id op 'xar) (car args) (mx-second args) ctx))
      (mx-member op '(ops cls stat rdb wrb)) (bw-stream-op op args)
      (err (mx-list 'unsupported-bel-operation op))))
(def bw-bindable (name ctx)
  (if (id (type name) 'symbol) (if (mx-member name '(nil t o apply)) nil t)
    (mx-uvar name ctx)))

(def bw-next-bits (bits)
  (if bits
    (if (id (car bits) \0) (join \1 (cdr bits)) (join \0 (bw-next-bits (cdr bits))))
    nil))
(def bw-character-table (characters bits out)
  (if characters
    (bw-character-table (cdr characters) (bw-next-bits bits)
      (join (join (car characters) (mx-reverse bits nil)) out))
    (mx-reverse out nil)))

; Bel magnitudes are unary lists. Expand decimal digits on the program's
; heap, where the result can be retained and inspected by PG's own code.
(def bw-number (real imaginary) (mx-list 'lit 'num real imaginary))
(def bw-rational (sign numerator denominator)
  (mx-list sign (bw-unary numerator nil) (bw-unary denominator nil)))
(def bw-unary (digits value)
  (if digits
    (bw-unary (cdr digits)
      (bw-add-digit (car digits) "0123456789" (bw-tenfold value "0123456789" nil)))
    value))
(def bw-add-digit (digit candidates value)
  (if (id digit (car candidates)) value
    (bw-add-digit digit (cdr candidates) (join t value))))
(def bw-tenfold (value count out)
  (if count (bw-tenfold value (cdr count) (mx-reverse value out)) out))

; code-char takes rbel's compact exact integer at the Wasm boundary.
(def bw-code-char (number)
  (if (if (mx-tag number 'num) (bw-length-is number "1234") nil)
    (let real (mx-third number)
      (let imag (mx-fourth number)
        (if (if (bw-natural-ratio real)
              (if (bw-natural-ratio imag) (id (mx-second imag) nil) nil) nil)
          (code-char (mx-list 'lit 'num '+ (bw-count-units (mx-second real) (mx-second real) "0") "1"))
          (err 'invalid-unicode)))) (err 'invalid-unicode)))
(def bw-length-is (xs count)
  (if count (if (mx-pair xs) (bw-length-is (cdr xs) (cdr count)) nil) (id xs nil)))
(def bw-natural-ratio (ratio)
  (if (bw-length-is ratio "123")
    (if (id (car ratio) '+)
      (if (bw-length-is (mx-third ratio) "1") (id (car (mx-third ratio)) t) nil) nil) nil))
(def bw-count-units (xs fast digits)
  (if xs
    (if (if (mx-pair xs) (id (car xs) t) nil)
      (let next (if (mx-pair fast) (if (mx-pair (cdr fast)) (cdr (cdr fast)) nil) nil)
        (if (if next (id (cdr xs) next) nil) (err 'invalid-unicode)
          (bw-count-units (cdr xs) next (bw-increment digits)))) (err 'invalid-unicode))
    (mx-reverse digits nil)))
(def bw-increment (digits)
  (if digits
    (if (id (car digits) \9) (join \0 (bw-increment (cdr digits)))
      (join (bw-successor (car digits) "0123456789") (cdr digits))) "1"))
(def bw-successor (digit choices)
  (if (id digit (car choices)) (mx-second choices) (bw-successor digit (cdr choices))))
```

This example runs with the other compiler and runtime components loaded.

```rbel example
(mx-assoc 'x '((x . value) (y . other)))
=>
(x . value)
```
