# JSON in RBel

For applications use the [host JSON interface](../json-aliases.rbel.md).
This document implements the RBel reader and schema checks used by the
fallback. The original std/json names remain available for programs that
customize the reader or apply conversion functions.

Suppose a service sends `false` for a flag and `null` for a missing
note. Both become `nil` in ordinary RBel data. How can the program
send them back with their original meanings?

Use a [schema](schema.rbel.md) to describe each field at the point
where the program exchanges JSON. The [writing examples](#write-json-values)
show how a boolean flag and a missing note make the round trip.

## Read JSON values

Load the schema constructors first. The reader uses the schema to check
the kind of value it found before returning ordinary RBel data.

```rbel code=json-schema-dependency
(namespace std)
(require "schema.rbel.md")
```

### Whitespace and the next character

The first non-whitespace character tells the reader what to expect.
For example, a left bracket starts an array even when spaces precede it.

```rbel code=json-basics
(def json/reader/whitespace? (character)
  (if (bel/in character \sp \tab \lf \cr) t nil))
(export json/reader/whitespace?)

(def json/reader/skip-whitespace (text)
  (if (and text (std/json/reader/whitespace? (bel/car text)))
      (do (set text (bel/cdr text))
          (while (and text (std/json/reader/whitespace? (bel/car text)))
            (set text (bel/cdr text)))
          text)
      text))
(export json/reader/skip-whitespace)

(def json/reader/next-character (text)
  (let text (std/json/reader/skip-whitespace text)
    (if text (bel/car text) nil)))
(export json/reader/next-character)
```

A space is one of JSON’s whitespace characters.

```rbel example=json-basics
(std/json/reader/whitespace? \sp)
=> t
```

An ordinary letter is not JSON whitespace.

```rbel example=json-basics-2
(std/json/reader/whitespace? \a)
=> nil
```

Skipping whitespace leaves the array’s opening bracket at the start of the remaining text.

```rbel example=json-basics-3
(std/json/reader/skip-whitespace "  [1,2,3]")
=> "[1,2,3]"
```

The next non-whitespace character identifies the beginning of an array.

```rbel example=json-basics-4
(std/json/reader/next-character "  [1,2,3]")
=> \[
```

The same lookup finds the first digit of a number.

```rbel example=json-basics-5
(std/json/reader/next-character "  42")
=> \4
```

Whitespace with no following value leaves no next character.

```rbel example=json-basics-6
(std/json/reader/next-character "  ")
=> nil
```

### Literal values

The reader recognizes the literal words `true`, `false` and `null`.
The examples below show which two share a value in RBel.

```rbel code=json-decode
(def json/reader/literal (text)
  (let text (std/json/reader/skip-whitespace text)
    (if (= text "true") t
        (= text "false") nil
        (= text "null") nil
        (bel/err 'invalid-json-value))))
(export json/reader/literal)
```

JSON `true` becomes RBel `t`.

```rbel example=decode-json-literals
(std/json/reader/literal "true")
=> t
```

JSON `false` becomes `nil`, even when whitespace comes before it.

```rbel example=decode-json-literals-2
(std/json/reader/literal "  false")
=> nil
```

JSON `null` also becomes `nil`.

```rbel example=decode-json-literals-3
(std/json/reader/literal "null")
=> nil
```

### Strings

A JSON string can include escaped control characters. The reader needs
to distinguish an escape from a literal control character in the input.

The current `chars` table starts with Latin-1 characters in code-point
order, and Bel lists are one-indexed. Entries 9 and 13 therefore provide
backspace and form feed; the first 32 entries are the JSON control characters.
These lookups depend on that table order. Once RBel has general Unicode
character operations, use those instead. The string reader prepares the first
32 entries once per string and reuses them when the standard character and
escape readers are in use. Custom readers still receive their usual inputs.

```rbel code=json-string-reader
(def json/reader/control-character? (character (o controls))
  (if (bel/mem character (or controls (bel/first 32 bel/chars)) bel/caris) t nil))
(export json/reader/control-character?)

(set json/reader/default-control-character? std/json/reader/control-character?)
(export json/reader/default-control-character?)

(def json/reader/string-escape (character)
  (if (bel/in character (bel/car "\"") (bel/car "\\") \/) character
      (bel/id character \b) (bel/car (nth bel/chars 9))
      (bel/id character \f) (bel/car (nth bel/chars 13))
      (bel/id character \n) \lf
      (bel/id character \r) \cr
      (bel/id character \t) \tab
      (bel/err 'unsupported-json-string-escape)))
(export json/reader/string-escape)

(set json/reader/default-string-escape std/json/reader/string-escape)
(export json/reader/default-string-escape)
```

Read one ordinary or escaped character and return the remaining input.

```rbel code=json-string-character
(define-function json/reader/hex-quad (digits)
  ; Keep arithmetic compact while accumulating four hexadecimal digits.
  (with (code (rbel/integer/from-text "65536") count 4)
    (while (> count 0)
      (if (not digits) (bel/err 'invalid-unicode-escape))
      (let n (rbel/char-codepoint (first digits))
        (set code (+ (* code 16)
                     (if (and (>= n 48) (<= n 57)) (- n 48)
                         (and (>= n 65) (<= n 70)) (- n 55)
                         (and (>= n 97) (<= n 102)) (- n 87)
                         (bel/err 'invalid-unicode-escape)))))
      (set digits (rest digits) count (- count 1)))
    (- code (rbel/integer/from-text "4294967296"))))
(export json/reader/hex-quad)

(define-function json/reader/unicode (digits)
  (with (code (std/json/reader/hex-quad digits)
         tail (drop digits 4)
         high-start (rbel/integer/from-text "55296")
         low-start (rbel/integer/from-text "56320")
         limit (rbel/integer/from-text "57344"))
    (if (and (>= code high-start) (< code low-start))
        (do (if (not (= (take tail 2) "\\u")) (bel/err 'missing-low-surrogate))
            (let low (std/json/reader/hex-quad (drop tail 2))
              (if (or (< low low-start) (>= low limit)) (bel/err 'invalid-low-surrogate))
              (set code (+ (rbel/integer/from-text "65536")
                           (* (- code high-start) (rbel/integer/from-text "1024"))
                           (- low low-start))
                   tail (drop tail 6))))
        (and (>= code low-start) (< code limit)) (bel/err 'unexpected-low-surrogate))
    (list (rbel/char-from-codepoint code) tail)))
(export json/reader/unicode)

(def json/reader/string-character (text (o controls))
  (let character (bel/car text)
    (if (and (bel/id character (bel/car "\\")) (bel/id (second text) \u))
        (std/json/reader/unicode (drop text 2))
        (bel/id character (bel/car "\\"))
        (if (bel/cdr text)
            (list (std/json/reader/string-escape (second text)) (drop text 2))
            (bel/err 'invalid-json-string))
        (if (if controls (std/json/reader/control-character? character controls)
                (std/json/reader/control-character? character))
            (bel/err 'invalid-json-string)
            (list character (bel/cdr text))))))
(export json/reader/string-character)
```

```rbel code=json-string-character-reference
(set json/reader/default-string-character std/json/reader/string-character)
(export json/reader/default-string-character)
```

Read characters until the closing quote, then return the string and remaining input.

```rbel code=json-string
(def json/reader/string (text)
  (if (not (and text (bel/id (bel/car text) (bel/car "\""))))
      (bel/err 'invalid-json-string))
  (set text (bel/cdr text))
  (bel/withs (characters nil
          controls (if (and (bel/id std/json/reader/control-character? std/json/reader/default-control-character?)
                            (bel/id std/json/reader/string-character std/json/reader/default-string-character)
                            (bel/id std/json/reader/string-escape std/json/reader/default-string-escape))
                       (bel/first 32 bel/chars) nil))
    (while (and text (not (bel/id (bel/car text) (bel/car "\""))))
      (let (character remaining) (if controls (std/json/reader/string-character text controls)
                                    (std/json/reader/string-character text))
        (set characters (bel/join character characters))
        (set text remaining)))
    (if (not text) (bel/err 'invalid-json-string))
    (list (bel/rev characters) (bel/cdr text))))
(export json/reader/string)
```

Reading a string returns its value and the input that follows it.

```rbel example=json-string-reader
(std/json/reader/string "\"hello\",")
=> ("hello" ",")
```

An escaped quote belongs to the string; the closing quote ends it.

```rbel example=json-string-reader-2
(std/json/reader/string "\"say \\\"hi\\\"\" ]")
=> ("say \"hi\"" " ]")
```

The newline escape becomes a newline character.

```rbel example=json-string-reader-3
(= (bel/car (std/json/reader/string "\"a\\nb\"")) (list \a \lf \b))
=> t
```

The first character in the current character table is a control character.

```rbel example=json-string-reader-4
(std/json/reader/control-character? (bel/car (nth bel/chars 1)))
=> t
```

An ordinary letter is not a control character.

```rbel example=json-string-reader-5
(std/json/reader/control-character? \a)
=> nil
```

Every entry in the control range is rejected, while the next entry and a
character absent from the table are not classified as controls.

```rbel example=json-string-control-boundaries
(list (all? (map (bel/first 32 bel/chars) first) std/json/reader/control-character?)
      (std/json/reader/control-character? (bel/car (nth bel/chars 33)))
      (std/json/reader/control-character? \😀))
=> (t nil nil)
```

An unescaped control character inside a JSON string is invalid.

```rbel example=json-string-reject-raw-control
(bel/onerr 'invalid
  (std/json/reader/string (list (bel/car "\"") (bel/car (nth bel/chars 1)) (bel/car "\""))))
=> invalid
```

Rebinding a character reader still affects a string read.

```rbel example=json-string-rebound-reader
(dyn std/json/reader/string-character (fn (text) (list \x (bel/cdr text)))
  (std/json/reader/string "\"a\""))
=> ("x" nil)
```

```rbel example=json-string-rebound-control-reader
(dyn std/json/reader/control-character? (fn (character) nil)
  (bel/id (bel/car (bel/car (std/json/reader/string
                  (list (bel/car "\"") (bel/car (bel/car bel/chars)) (bel/car "\"")))))
      (bel/car (bel/car bel/chars))))
=> t
```

An escape handler can replace a reader while a string is being read. The next
character uses the replacement with its ordinary argument list.

```rbel example=json-string-reader-rebound-during-escape
(dyn std/json/reader/string-character std/json/reader/default-string-character
  (dyn std/json/reader/string-escape
       (fn (character)
         (set std/json/reader/string-character (fn (text) (list \x (bel/cdr text))))
         \y)
    (std/json/reader/string "\"\\na\"")))
=> ("yx" nil)
```

```rbel example=json-string-control-rebound-during-escape
(dyn std/json/reader/control-character? std/json/reader/default-control-character?
  (dyn std/json/reader/string-escape
       (fn (character)
         (set std/json/reader/control-character? (fn (character) nil))
         \y)
    (= (bel/car (std/json/reader/string
              (list (bel/car "\"") (bel/car "\\") \n (bel/car (nth bel/chars 1)) (bel/car "\""))))
       (list \y (bel/car (nth bel/chars 1))))))
=> t
```

The `b` escape represents backspace.

```rbel example=json-string-reader-6
(bel/charn (std/json/reader/string-escape \b))
=> 8
```

The `f` escape represents form feed.

```rbel example=json-string-reader-7
(bel/charn (std/json/reader/string-escape \f))
=> 12
```

### Numbers

Now numbers.

```rbel code=json-number-reader
(def json/reader/digit? (character)
  (bel/in character \0 \1 \2 \3 \4 \5 \6 \7 \8 \9))
(export json/reader/digit?)

(def json/reader/skip-digits (text)
  (while (and text (std/json/reader/digit? (bel/car text)))
    (set text (bel/cdr text)))
  text)
(export json/reader/skip-digits)

(def json/reader/require-digits (text)
  (if (not (and text (std/json/reader/digit? (bel/car text))))
      (bel/err 'invalid-json-number))
  (std/json/reader/skip-digits text))
(export json/reader/require-digits)

(def json/reader/number-end (text)
  (if (and text (bel/id (bel/car text) \-)) (set text (bel/cdr text)))
  (if (and text (bel/id (bel/car text) \0))
      (do (set text (bel/cdr text))
          (if (and text (std/json/reader/digit? (bel/car text)))
              (bel/err 'invalid-json-number)))
      (set text (std/json/reader/require-digits text)))
  (if (and text (bel/id (bel/car text) \.))
      (set text (std/json/reader/require-digits (bel/cdr text))))
  (if (and text (bel/in (bel/car text) \e \E))
      (do (set text (bel/cdr text))
          (if (and text (bel/in (bel/car text) \+ \-)) (set text (bel/cdr text)))
          (set text (std/json/reader/require-digits text))))
  text)
(export json/reader/number-end)
```



The scanner stops at the comma following an integer.

```rbel example=json-number-reader
(std/json/reader/number-end "42,")
=> ","
```

A negative fraction and its exponent are consumed together, leaving the closing bracket.

```rbel example=json-number-reader-2
(std/json/reader/number-end "-0.5e+10]")
=> "]"
```

An uppercase exponent with a negative sign is also part of the number.

```rbel example=json-number-reader-3
(std/json/reader/number-end "1E-400}")
=> "}"
```

### Converting numbers

Integer-valued decimal and exponent spellings can be converted from their
digits without expanding a large integer into unary arithmetic. Non-integer
values still use ordinary rational arithmetic; large exponents and fractional
values can require substantial work with the current number representation.

```rbel code=json-number-value
(def json/reader/exponent (text)
  (if (not text) 0
      (bel/withs (digits (bel/cdr text)
              negative (bel/id (bel/car digits) \-))
        (if (bel/in (bel/car digits) \+ \-) (set digits (bel/cdr digits)))
        (while (and (bel/cdr digits) (bel/id (bel/car digits) \0))
          (set digits (bel/cdr digits)))
        (let value (bel/parsenum digits bel/i10)
          (if negative (- 0 value) value)))))
(export json/reader/exponent)

(def json/reader/integer-spelling (mantissa exponent)
  (bel/withs ((whole fraction) (bel/split (fn (character) (bel/id character \.)) mantissa)
          digits (bel/keep std/json/reader/digit? mantissa)
          shift (- exponent (if fraction (bel/len (bel/cdr fraction)) 0))
          reversed (reverse digits))
    (if (all? digits (fn (character) (bel/id character \0)))
        (list 0)
        (do (while (and (< shift 0) (bel/id (bel/car reversed) \0))
              (set reversed (bel/cdr reversed) shift (+ shift 1)))
            (if (< shift 0) nil
                (do (while (> shift 0)
                      (set reversed (bel/cons \0 reversed) shift (- shift 1)))
                    (list (rbel/integer/from-text
                            (append (if (bel/id (bel/car mantissa) \-) "-" nil)
                                    (reverse reversed))))))))))
(export json/reader/integer-spelling)

(def json/reader/number (text)
  (bel/withs (remaining (std/json/reader/number-end text)
          spelling (take text (- (bel/len text) (bel/len remaining)))
          (mantissa exponent-text) (bel/split (fn (character) (bel/in character \e \E)) spelling)
          digits (bel/keep std/json/reader/digit? mantissa))
    (if (all? digits (fn (character) (bel/id character \0)))
        (list 0 remaining)
        (bel/withs (power (std/json/reader/exponent exponent-text)
                integer (std/json/reader/integer-spelling mantissa power))
          (if integer
              (list (bel/car integer) remaining)
              (let value (bel/parsenum mantissa bel/i10)
                (while (> power 0)
                  (set value (* value 10) power (- power 1)))
                (while (< power 0)
                  (set value (/ value 10) power (+ power 1)))
                (list value remaining)))))))
(export json/reader/number)
```

An integer becomes an RBel number, with the following comma left for the enclosing reader.

```rbel example=json-number-value
(std/json/reader/number "42,")
=> (42 ",")
```

A negative decimal becomes an exact rational number.

```rbel example=json-number-value-2
(std/json/reader/number "-1.25]")
=> (-5/4 "]")
```

A negative exponent scales the decimal down.

```rbel example=json-number-value-3
(std/json/reader/number "6.25e-2}")
=> (1/16 "}")
```

A positive exponent scales the decimal up.

```rbel example=json-number-value-4
(std/json/reader/number "1.2E+2")
=> (120 nil)
```

### Reading values

The reader matches literal text and leaves any following input for its caller.

```rbel code=json-composite-reader
(def json/reader/literal-value (text spelling value)
  (if (= (bel/first (bel/len spelling) text) spelling)
      (list value (drop text (bel/len spelling)))
      (bel/err 'invalid-json-value)))
(export json/reader/literal-value)
```

The first character tells us what kind of JSON value follows. We keep that
kind as a symbol so we can distinguish `false` from `null` even when both
produce `nil`. JSON Schema uses text for type names. The reader and writer
convert each checked type to a symbol when they use it.

```rbel code=json-value-kind
(define-function json/reader/kind (character)
  (if (bel/id character (bel/car "\"")) 'string
      (bel/id character \[) 'array
      (bel/id character \{) 'object
      (or (bel/id character \-) (std/json/reader/digit? character)) 'number
      (bel/in character \t \f) 'boolean
      (bel/id character \n) 'null
      (bel/err "Expected a JSON value")))
(export json/reader/kind)

(set json/reader/default-kind std/json/reader/kind)
(export json/reader/default-kind)
```

```rbel example=json-value-kind-boolean
(std/json/reader/kind \f)
=> boolean
```

```rbel example=json-value-kind-null
(std/json/reader/kind \n)
=> null
```

Scalar kinds delegate to the reader that knows how to consume them.

```rbel code=json-read-kind
(define-function json/reader/read-scalar (kind text)
  (if (= kind 'string) (std/json/reader/string text)
      (= kind 'number) (std/json/reader/number text)
      (bel/id (bel/car text) \t) (std/json/reader/literal-value text "true" t)
      (bel/id (bel/car text) \f) (std/json/reader/literal-value text "false" nil)
      (std/json/reader/literal-value text "null" nil)))
(export json/reader/read-scalar)
```

Reading a value combines those steps, checks its schema, and applies any
`on-read` conversion.

```rbel code=json-read-value
(def json/reader/value (text (o schema) (o conversion))
  (let (node remaining) (std/json/reader/node text)
    (list (std/json/reader/node-value node schema conversion) remaining)))
(export json/reader/value)
```

The reader keeps each value’s JSON kind while parsing, then applies the
schema and conversion to the resulting structure. Object names use
their last value.

```rbel code=json-read-object-key
(def json/reader/object-key (text)
  (let text (std/json/reader/skip-whitespace text)
    (if (and text (bel/id (bel/car text) (bel/car "\"")))
        (std/json/reader/string text)
        (bel/err "Expected a quoted object key"))))
(export json/reader/object-key)
```

```rbel code=json-read-object-colon
(def json/reader/after-object-colon (text)
  (let text (std/json/reader/skip-whitespace text)
    (if (and text (bel/id (bel/car text) \:))
        (bel/cdr text)
        (bel/err "Expected a colon after the object key"))))
(export json/reader/after-object-colon)
```

```rbel code=json-read-object-items
(def json/last-fields (fields)
  (bel/withs (last-first (reverse fields)
          seen nil
          result nil)
    (each field last-first
      (if (not (get (bel/car field) seen))
          (do (set seen (bel/cons (list (bel/car field) t) seen))
              (set result (bel/cons field result)))))
    (map (std/json/first-fields fields) (fn (field) (get (bel/car field) result)))))
(export json/last-fields)

(def json/first-fields (fields)
  (bel/withs (seen nil result nil)
    (each field fields
      (if (not (get (bel/car field) seen))
          (do (set seen (bel/cons (list (bel/car field) t) seen))
              (set result (bel/cons field result)))))
    (reverse result)))
(export json/first-fields)
```

A required field can be present even when its value is `nil`. Check
for the field itself so a false flag counts as present.

```rbel code=json-required-properties
(def json/check-required (object schema)
  (each name (record/get schema "required")
    (if (not (get name object)) (bel/err 'missing-required-json-property))))
(export json/check-required)

(set json/reader/default-field record/get
     json/reader/default-check-required std/json/check-required)
(export json/reader/default-field)
(export json/reader/default-check-required)
```

### Keep the JSON type until the schema check

The reader keeps the kind of each value alongside its contents.
For example, an empty array and an empty object both have an empty
list of contents. Their kinds tell the schema check which one it saw.

Follow `node` into `node-array` for a list of values or `node-object`
for a list of named fields. Each returns the remaining text so its
caller can read the next delimiter. Then `node-value` checks the
expected type, converts the children and applies any `on-read` function.

```rbel code=json-read-nodes
(define-function json/reader/node (text)
  (let text (std/json/reader/skip-whitespace text)
    (if (not text) (bel/err "Expected a JSON value"))
    (if (not (bel/id std/json/reader/kind std/json/reader/default-kind))
        (let kind (std/json/reader/kind (bel/car text))
          (let (value remaining)
               (if (= kind 'array) (std/json/reader/node-array text)
                   (= kind 'object) (std/json/reader/node-object text)
                   (std/json/reader/read-scalar kind text))
            (list (list kind value) remaining)))
        (and (bel/id std/json/reader/node-object std/json/reader/default-node-object)
             (bel/id (bel/car text) \{) (bel/cdr text) (bel/id (second text) \}))
        (list (list 'object nil) (drop text 2))
        (and (bel/id std/json/reader/node-array std/json/reader/default-node-array)
             (bel/id (bel/car text) \[) (bel/cdr text) (bel/id (second text) \]))
        (list (list 'array nil) (drop text 2))
        (bel/id (bel/car text) \{)
        (let (value remaining) (std/json/reader/node-object text)
          (list (list 'object value) remaining))
        (bel/id (bel/car text) \[)
        (let (value remaining) (std/json/reader/node-array text)
          (list (list 'array value) remaining))
        (let kind (std/json/reader/kind (bel/car text))
          (let (value remaining) (std/json/reader/read-scalar kind text)
            (list (list kind value) remaining))))))
(export json/reader/node)

(def json/reader/node-array (text)
  (let remaining (std/json/reader/skip-whitespace (bel/cdr text))
    (if (and remaining (bel/id (bel/car remaining) \]))
        (list nil (bel/cdr remaining))
        (std/json/reader/node-array-items remaining))))
(export json/reader/node-array)

(set json/reader/default-node-array std/json/reader/node-array)
(export json/reader/default-node-array)

(def json/reader/node-array-items (text)
  (let (node remaining) (std/json/reader/node text)
    (set remaining (std/json/reader/skip-whitespace remaining))
    (if (and remaining (bel/id (bel/car remaining) \]))
        (list (list node) (bel/cdr remaining))
        (and remaining (bel/id (bel/car remaining) \,))
        (let (nodes rest) (std/json/reader/node-array-items (bel/cdr remaining))
          (list (bel/cons node nodes) rest))
        (bel/err "Expected a comma or closing bracket after the array item"))))
(export json/reader/node-array-items)

(def json/reader/node-object (text)
  (let remaining (std/json/reader/skip-whitespace (bel/cdr text))
    (if (and remaining (bel/id (bel/car remaining) \}))
        (list nil (bel/cdr remaining))
        (let (fields rest) (std/json/reader/node-object-items remaining)
          (list (std/json/last-fields fields) rest)))))
(export json/reader/node-object)

(set json/reader/default-node-object std/json/reader/node-object)
(export json/reader/default-node-object)

(def json/reader/node-object-items (text)
  (bel/withs ((key after-key) (std/json/reader/object-key text)
          value-text (std/json/reader/after-object-colon after-key)
          (node remaining) (std/json/reader/node value-text)
          remaining (std/json/reader/skip-whitespace remaining)
          field (list key node))
    (if (and remaining (bel/id (bel/car remaining) \}))
        (list (list field) (bel/cdr remaining))
        (and remaining (bel/id (bel/car remaining) \,))
        (let (fields rest) (std/json/reader/node-object-items (bel/cdr remaining))
          (list (bel/cons field fields) rest))
        (bel/err "Expected a comma or closing brace after the object field"))))
(export json/reader/node-object-items)

(define-function json/reader/nullable-string? (kind)
  (or (= kind '("string" "null")) (= kind '("null" "string"))))
(export json/reader/nullable-string?)

(define-function schema-kind (schema)
  (let name (record/get schema "type")
    (if (not name) nil
        (std/json/reader/nullable-string? name) 'nullable-string
        (text-to-symbol name))))

(define-function json/reader/node-value (node (o schema) (o conversion))
  (if (bel/id schema 'false) (bel/err 'json-schema-mismatch))
  (if (bel/id schema t) (set schema nil))
  (bel/withs ((kind raw) node
          expected (schema-kind schema))
    (if (and expected (not (= expected kind))
             (not (and (= expected 'nullable-string) (bel/in kind 'null 'string)))
             (not (and (= expected 'integer) (= kind 'number)
                      (or (rbel/integer/compact? raw) (integer? raw)))))
        (bel/err 'json-schema-mismatch))
    (let value
         (if (= kind 'array)
             (map raw
                  (fn (item)
                    (std/json/reader/node-value item (record/get schema "items")
                                                (record/get conversion 'items))))
             (= kind 'object)
             (map raw
                  (fn ((key item))
                    (list key (std/json/reader/node-value
                                item (record/get (record/get schema "properties") key)
                                (record/get (record/get conversion 'properties) key)))))
             raw)
      (if (= kind 'object) (std/json/check-required value schema))
      (let revive (record/get conversion 'on-read)
        (if revive (revive value) value)))))
(export json/reader/node-value)

(set json/reader/default-node-value std/json/reader/node-value)
(export json/reader/default-node-value)
```

### Arrays

An array begins with an opening bracket. Values are separated by commas,
and an immediate closing bracket represents an empty list.

An array becomes a list; the comma after its closing bracket remains unread.

```rbel example=json-composite-reader
(std/json/reader/value "[1, true, null],")
=> ((1 t nil) ",")
```

An empty array becomes `nil`.

```rbel example=json-composite-reader-3
(std/json/reader/value "[]")
=> (nil nil)
```

### Objects

An object begins with an opening brace. An immediate closing brace represents an empty record.

Each field has a string key, a colon, and a value. A property schema and separate conversion rules guide how that value is read.


Reading the key leaves the colon and value for the next step.

```rbel example=json-read-object-key
(std/json/reader/object-key "\"name\" : 1")
=> ("name" " : 1")
```

A colon separates the key from its value.


```rbel example=json-read-object-colon
(std/json/reader/after-object-colon " : 1")
=> " 1"
```

The field reader combines the key and value, using any property schema
and conversion for that key.

```rbel code=json-read-object-field
(def json/reader/object-field (text (o schema) (o conversion))
  (bel/withs ((key remaining) (std/json/reader/object-key text)
          value-text (std/json/reader/after-object-colon remaining)
          property-schema (record/get (record/get schema "properties") key)
          property-conversion (record/get (record/get conversion 'properties) key)
          (value rest) (std/json/reader/value value-text property-schema property-conversion))
    (list (list key value) rest)))
(export json/reader/object-field)
```

The field reader returns the key and value together, followed by the remaining input.

```rbel example=json-read-object-field
(std/json/reader/object-field "\"name\":\"Ada\", \"active\":true")
=> (("name" "Ada") ", \"active\":true")
```

After a field, a closing brace finishes the object; a comma introduces another field.
When a name occurs more than once, its last value wins, as in `JSON.parse`.
All values must be valid JSON, but only the retained value is checked against
the property schema and passed to its conversion callback.


An object becomes a record, and its nested array becomes a list.

```rbel example=json-composite-reader-2
(std/json/reader/value "{\"name\":\"Ada\",\"scores\":[1,2]}")
=> ((("name" "Ada") ("scores" (1 2))) nil)
```

An empty object also becomes `nil`.

```rbel example=json-composite-reader-4
(std/json/reader/value "{}")
=> (nil nil)
```

### Supported schema checks

A type of `["string", "null"]` accepts either value in either schema order.
Both null and empty text decode to nil. Encoding nil with this union writes null.
Use the single type `"string"` when nil should produce empty text.

The reader currently understands type, items, properties, and required. Reject other
constraints rather than silently ignoring them, including in nested schemas.

```rbel code=json-reader-check-schema
(def json/reader/check-properties (properties)
  (if (not (list? properties)) (bel/err 'invalid-json-schema-properties))
  (if (duplicates (map properties first)) (bel/err 'duplicate-json-schema-property))
  (each property properties
    (if (not (and (list? property)
                 (= (bel/len property) 2)
                 (string? (bel/car property))))
        (bel/err 'invalid-json-schema-property))
    (std/json/reader/check-schema (second property))))
(export json/reader/check-properties)

(def json/reader/check-required-names (names)
  (if (not (and (list? names) (all? names string?) (not (duplicates names))))
      (bel/err 'invalid-json-schema-required)))
(export json/reader/check-required-names)

(def json/reader/check-schema (schema)
  (if (bel/in schema t 'false) (set schema nil))
  (if (not (list? schema)) (bel/err 'invalid-json-schema))
  (if (duplicates (map schema first)) (bel/err 'duplicate-json-schema-keyword))
  (each entry schema
    (if (not (and (list? entry) (= (bel/len entry) 2)))
        (bel/err 'invalid-json-schema-entry))
    (let (key value) entry
      (if (= key "type")
          (if (not (or (std/json/reader/nullable-string? value)
                       (bel/in value "null" "boolean" "string" "number" "integer" "array" "object")))
              (bel/err 'unsupported-json-schema-type))
          (= key "items") (std/json/reader/check-schema value)
          (= key "properties") (std/json/reader/check-properties value)
          (= key "required") (std/json/reader/check-required-names value)
          (bel/err 'unsupported-json-schema-keyword))))
  schema)
(export json/reader/check-schema)

(set json/reader/default-check-schema std/json/reader/check-schema)
(export json/reader/default-check-schema)
```

An external schema needs its JSON booleans and containers kept distinct while
it is read. This reader accepts the same supported keywords as the decoder.
The result can be passed directly to `std/json/decode` or `std/json/encode`.
Encoding still requires enough type information to choose a JSON representation.

```rbel code=json-external-schema
(define-function schema-strings ((kind items))
  (unless (= kind 'array) (error 'expected-schema-strings))
  (map items (function ((type text))
    (unless (= type 'string) (error 'expected-schema-string))
    text)))

(define-function external-schema ((kind value))
  (if (= kind 'boolean) (or value 'false)
      (= kind 'object)
        (map value (function ((key item))
          (let (type raw) item
            (list key
              (if (= key "items") (external-schema item)
                  (= key "properties")
                    (do (unless (= type 'object) (error 'invalid-json-schema-properties))
                        (map raw (function ((name child)) (list name (external-schema child)))))
                  (= key "required") (schema-strings item)
                  (= key "type") (if (= type 'string) raw (schema-strings item))
                  (error 'unsupported-json-schema-keyword))))))
      (error 'invalid-json-schema)))

(define-function json/schema/decode (text)
  (let (node remaining) (std/json/reader/node text)
    (when (std/json/reader/skip-whitespace remaining) (error 'trailing-json-schema-text))
    (let schema (external-schema node)
      (std/json/reader/check-schema schema)
      schema)))
(export json/schema/decode)
```

A schema keeps its external spelling even when the reader uses the same
type to distinguish a false value from a null value.

```rbel example=json-kind-and-schema
(let schema (std/json/schema/decode "{\"type\":\"boolean\"}")
  (list (first (first (std/json/reader/node "false")))
        (record/get schema "type")
        (std/json/encode (std/json/decode "false" schema) schema)))
=> (boolean "boolean" "false")
```

### Decode a complete value

Check the full value before applying conversions.

```rbel code=implementation-for-std/json/decode
(def json/decode (text (o schema) (o conversion))
  (if (or schema (not (bel/id std/json/reader/check-schema std/json/reader/default-check-schema)))
      (std/json/reader/check-schema schema))
  (let (node remaining) (std/json/reader/node text)
    (if (and remaining (std/json/reader/skip-whitespace remaining))
        (bel/err "Unexpected text after the JSON value")
        (if (and (not schema) (not conversion) (not (second node))
                 (bel/id std/json/reader/node-value std/json/reader/default-node-value)
                 (bel/id record/get std/json/reader/default-field)
                 (bel/id std/json/check-required std/json/reader/default-check-required))
            nil
            (let value (std/json/reader/node-value node schema)
              (if conversion
                  (std/json/reader/node-value node schema conversion)
                  value))))))
(export json/decode)
```

```rbel example=json-object-duplicate-keys
(std/json/decode "{\"a\":true,\"b\":null,\"a\":false}")
=> (("a" nil) ("b" nil))
```

Empty containers keep their kind for schema checks and conversions, whether or
not they contain whitespace. They must still consume the complete input.

```rbel example=json-empty-containers
(list (std/json/decode " { } ")
      (std/json/decode "[{}, []]")
      (bel/onerr 'mismatch (std/json/decode "{}" '(("type" "array"))))
      (bel/onerr 'trailing (std/json/decode "[] true"))
      (std/json/decode "{}" nil (list (list 'on-read (fn (value) 'converted)))))
=> (nil (nil nil) mismatch trailing converted)
```

Replacing a reader or schema checker remains observable for empty values.

```rbel example=json-empty-custom-readers
(bel/withs (calls nil
        object-reader std/json/reader/node-object
        array-reader std/json/reader/node-array
        value-reader std/json/reader/node-value
        schema-checker std/json/reader/check-schema
        kind-reader std/json/reader/kind)
  (set std/json/reader/node-object (fn (text) (bel/push 'object calls) (object-reader text))
       std/json/reader/node-array (fn (text) (bel/push 'array calls) (array-reader text))
       std/json/reader/node-value (fn args (bel/push 'value calls) (apply value-reader args))
       std/json/reader/check-schema (fn (schema) (bel/push 'schema calls) (schema-checker schema))
       std/json/reader/kind (fn (character) (bel/push 'kind calls) (kind-reader character)))
  (std/json/decode "{}")
  (std/json/decode "[]")
  (set std/json/reader/node-object object-reader
       std/json/reader/node-array array-reader
       std/json/reader/node-value value-reader
       std/json/reader/check-schema schema-checker
       std/json/reader/kind kind-reader)
  (reverse calls))
=> (schema kind object value schema kind array value)
```

```rbel example=json-empty-custom-validation
(bel/withs (calls nil
        field record/get
        required std/json/check-required)
  (set record/get (fn args (bel/push 'field calls) (apply field args))
       std/json/check-required (fn (object schema)
                                 (bel/push 'required calls)
                                 (required object schema)))
  (std/json/decode "{}")
  (set record/get field std/json/check-required required)
  (list (contains? calls 'field) (contains? calls 'required)))
=> (t t)
```

Boolean schemas and an empty object schema remain distinct, including inside
`properties` and `items`.

```rbel example=json-external-boolean-schemas
(list (std/json/schema/decode "false")
      (std/json/schema/decode "{}")
      (std/json/decode "true" (std/json/schema/decode "{}"))
      (bel/onerr 'rejected (std/json/decode "true" (std/json/schema/decode "false")))
      (std/json/decode "[true]" (std/json/schema/decode "{\"items\":true}"))
      (bel/onerr 'rejected (std/json/decode "[true]" (std/json/schema/decode "{\"items\":false}"))))
=> (false nil t rejected (t) rejected)
```

The same rules apply to constructed schemas and object properties. A false
property schema only rejects the property when it is present.

```rbel example=json-boolean-schemas-nested
(bel/withs (schema (list (std/json/schema/types/object)
                     (std/json/schema/properties
                       (std/json/schema/reject-property "blocked")
                       (std/json/schema/property "allowed" std/json/schema/any-value)))
        external (std/json/schema/decode "{\"properties\":{\"blocked\":false,\"allowed\":true}}"))
  (list (std/json/decode "{}" schema)
        (std/json/decode "{\"allowed\":true}" schema)
        (bel/onerr 'rejected (std/json/decode "{\"blocked\":null}" schema))
        (bel/onerr 'rejected (std/json/decode "{\"blocked\":null}" external))
        (bel/onerr 'rejected (std/json/decode "1" 'false))
        (std/json/decode "1" t)))
=> (nil (("allowed" t)) rejected rejected rejected 1)
```

Duplicate schema keywords and property names also use their last values.

```rbel example=json-external-schema-duplicate-keys
(bel/withs (schema (std/json/schema/decode
                "{\"type\":\"string\",\"type\":\"object\",\"properties\":{\"a\":{\"type\":\"string\"},\"a\":{\"type\":\"boolean\"}}}"))
  (list (std/json/decode "{\"a\":\"ignored\",\"a\":true}" schema)
        (bel/onerr 'rejected (std/json/decode "{\"a\":true,\"a\":\"wrong\"}" schema))))
=> ((("a" t)) rejected)
```

The decoder reads nested arrays and converts `false` to `nil`.

```rbel example=decode-json-composite
(std/json/decode "[1, [2, 3], false]")
=> (1 (2 3) nil)
```

Object fields retain their string keys, and array values become lists.

```rbel example=decode-json-composite-2
(std/json/decode "{\"name\":\"Ada\",\"scores\":[1,2]}")
=> (("name" "Ada") ("scores" (1 2)))
```

A trailing comma in an array is invalid.

```rbel example=decode-json-composite-3
(bel/onerr 'invalid (std/json/decode "[1,]"))
=> invalid
```

An object key must be followed by a colon.

```rbel example=decode-json-composite-4
(bel/onerr 'invalid (std/json/decode "{\"name\" \"Ada\"}"))
=> invalid
```

A complete JSON value cannot be followed by other non-whitespace text.

```rbel example=decode-json-composite-5
(bel/onerr 'invalid (std/json/decode "[1] trailing"))
=> invalid
```

The decoder reads an integer.

```rbel example=decode-json-number
(std/json/decode "42")
=> 42
```

Leading and trailing whitespace are allowed around a negative decimal.

```rbel example=decode-json-number-2
(std/json/decode "  -1.25  ")
=> -5/4
```

A negative exponent scales the decoded number down.

```rbel example=decode-json-number-3
(std/json/decode "6.25e-2")
=> 1/16
```

A positive exponent scales the decoded number up.

```rbel example=decode-json-number-4
(std/json/decode "1.2E+2")
=> 120
```

The decoder returns the contents of a JSON string.

```rbel example=decode-json-string
(std/json/decode "\"hello\"")
=> "hello"
```

Whitespace around a JSON string is ignored.

```rbel example=decode-json-string-2
(std/json/decode "  \"hello\"  ")
=> "hello"
```



A JSON string becomes an RBel string.

```rbel example=decode-json
(std/json/decode "\"hello\"")
=> "hello"
```

A JSON array becomes an RBel list.

```rbel example=decode-json-2
(std/json/decode "[1,2,3]")
=> (1 2 3)
```

A field can be looked up in the record produced from an object.

```rbel example=decode-json-3
(record/get (std/json/decode "{\"name\":\"Ada\"}") "name")
=> "Ada"
```

### Boolean and null values

RBel, by design, has very few primitive value types. We do not want to implement other language types in RBel internal representations, as they'd muddy our [[strategic precision]] and [[tactical ambiguity]] goals. JavaScript values like `null` and `false` should not be represented inside of RBel.

Without a schema, JSON `false` becomes `nil`.

```rbel example=schema-guided-boolean
(std/json/decode "false")
=> nil
```

Without a schema, JSON `null` also becomes `nil`.

```rbel example=schema-guided-boolean-2
(std/json/decode "null")
=> nil
```

## Describe values with schemas

Rather than leave coworkers [[yolo]]-ing a type, when we read the value in, it's a good idea to use [[JSON Schema]] to describe the type of value that you're expecting.

A boolean schema rejects JSON `null` before the distinction is lost.

```rbel example=schema-guided-values
(bel/onerr 'mismatch (std/json/decode "null" (list (std/json/schema/types/boolean))))
=> mismatch
```

A null schema likewise rejects JSON `false`.

```rbel example=schema-guided-values-2
(bel/onerr 'mismatch (std/json/decode "false" (list (std/json/schema/types/null))))
=> mismatch
```

Unsupported constraints are reported even when the input omits the property.

```rbel example=schema-unsupported-property
(bel/onerr 'unsupported
  (std/json/decode "{}"
    '(("properties" (("count" (("minimum" 1))))))))
=> unsupported
```

An externally supplied schema can describe a boolean without constructors.

```rbel example=schema-external-boolean
(std/json/decode "true" '(("type" "boolean")))
=> t
```

## Customize conversion

The complete document is read and checked before any `on-read` callback runs.
Conversions then apply from nested values outward.

Conversion rules are separate from schemas. They can transform a value,
each array item, or named object properties.

```rbel code=json-conversion-rules
(def json/conversion/on-read (callback)
  (list (list 'on-read callback)))
(export json/conversion/on-read)

(def json/conversion/items (conversion)
  (list (list 'items conversion)))
(export json/conversion/items)

(def json/conversion/property (name conversion)
  (list name conversion))
(export json/conversion/property)

(def json/conversion/properties properties
  (list (list 'properties properties)))
(export json/conversion/properties)
```

Invalid syntax, trailing text, and schema mismatches do not invoke callbacks.

```rbel example=json-conversion-after-validation
(bel/withs (calls nil
        conversion (std/json/conversion/items
                     (std/json/conversion/on-read
                       (fn (value) (set calls (bel/cons value calls)) value)))
        schema (list (std/json/schema/types/array)
                     (std/json/schema/items (std/json/schema/types/boolean))))
  (bel/onerr nil (std/json/decode "[true,]" schema conversion))
  (bel/onerr nil (std/json/decode "[true] trailing" schema conversion))
  (bel/onerr nil (std/json/decode "[true,1]" schema conversion))
  (list calls (std/json/decode "[true,false]" schema conversion) calls))
=> (nil (t nil) (nil t))
```

Nested conversions still run before the conversion of their containing value.

```rbel example=json-conversion-order
(bel/withs (calls nil
        conversion (list
                     (list 'items (std/json/conversion/on-read
                                    (fn (value) (set calls (bel/cons 'item calls)) value)))
                     (list 'on-read (fn (value) (set calls (bel/cons 'array calls)) value))))
  (list (std/json/decode "[true,false]" nil conversion) calls))
=> ((t nil) (array item item))
```

Only the retained property is converted.

```rbel example=json-conversion-duplicate-keys
(bel/withs (calls nil
        conversion (std/json/conversion/properties
                     (std/json/conversion/property "a"
                       (std/json/conversion/on-read
                         (fn (value) (set calls (bel/cons value calls)) value)))))
  (list (std/json/decode "{\"a\":true,\"a\":false}" nil conversion) calls))
=> ((("a" nil)) (nil))
```

Nested properties retain the last value before validation and conversion.

```rbel example=json-conversion-nested-duplicate-keys
(bel/withs (schema (std/json/schema/decode
                "{\"properties\":{\"outer\":{\"properties\":{\"inner\":{\"type\":\"boolean\"}}}}}")
        conversion (std/json/conversion/properties
                     (std/json/conversion/property "outer"
                       (std/json/conversion/properties
                         (std/json/conversion/property "inner"
                           (std/json/conversion/on-read
                             (fn (value) (if value 'yes 'no))))))))
  (std/json/decode "{\"outer\":{\"inner\":1,\"inner\":true}}" schema conversion))
=> (("outer" (("inner" yes))))
```

A separate `on-read` callback converts a boolean `false` to `disabled`.

```rbel example=schema-guided-boolean-3
(bel/withs (schema (list (std/json/schema/types/boolean))
        conversion (std/json/conversion/on-read
                     (fn (value) (if value 'enabled 'disabled))))
  (std/json/decode "false" schema conversion))
=> disabled
```

The item schema describes each boolean; a separate conversion applies to each array element.

```rbel example=schema-guided-values-3
(bel/withs (schema (list
                       (std/json/schema/types/array)
                       (std/json/schema/items
                         (std/json/schema/types/boolean)))
        conversion (std/json/conversion/items
                     (std/json/conversion/on-read
                       (fn (value) (if value 'enabled 'disabled)))))
  (std/json/decode "[true,false]" schema conversion))
=> (enabled disabled)
```

The property schema describes the field; a separate conversion transforms its value.

```rbel example=schema-guided-values-4
(bel/withs (schema (list
                (std/json/schema/types/object)
                (std/json/schema/properties
                  (std/json/schema/property "active"
                    (std/json/schema/types/boolean))))
        conversion (std/json/conversion/properties
                     (std/json/conversion/property "active"
                       (std/json/conversion/on-read
                         (fn (value) (if value 'enabled 'disabled))))))
  (std/json/decode "{\"active\":false}" schema conversion))
=> (("active" disabled))
```


## Write JSON values

The encoder uses a schema to identify the JSON type. It supports strings,
booleans, numbers, null, arrays, and objects. Rational numbers must have an
exact finite decimal representation; complex numbers are not JSON numbers.
An RBel `nil` becomes JSON false under a
boolean schema, null under a null schema, an empty string under a string schema,
and an empty array under an array schema. A nonempty array needs an `items`
schema to describe its elements; object properties need schemas as well.
Unsupported schema features and values are rejected.

### Write text directly

The schema determines how each value is written. Quote strings and keys
as they are encountered. Collections join the resulting text with commas.

```rbel code=json-write-text
(define-function writer-join (parts)
  (if (not (rest parts)) (first parts)
      (append (first parts) "," (writer-join (rest parts)))))

(set writer-controls
  '("\\u0000" "\\u0001" "\\u0002" "\\u0003" "\\u0004" "\\u0005" "\\u0006" "\\u0007" "\\b" "\\t" "\\n" "\\u000b" "\\f" "\\r" "\\u000e" "\\u000f" "\\u0010" "\\u0011" "\\u0012" "\\u0013" "\\u0014" "\\u0015" "\\u0016" "\\u0017" "\\u0018" "\\u0019" "\\u001a" "\\u001b" "\\u001c" "\\u001d" "\\u001e" "\\u001f"))

(define-function writer-quote (text)
  (let reversed (list (first "\""))
    (each character text
      (if (bel/in character (first "\"") (first "\\"))
          (set reversed (bel/cons (first "\\") reversed)))
      (if (std/json/reader/control-character? character)
          (each part (nth writer-controls (+ 1 (rbel/char-codepoint character)))
            (set reversed (bel/cons part reversed)))
          (set reversed (bel/cons character reversed))))
    (reverse (bel/cons (first "\"") reversed))))
```

### Choose a JSON type

The schema selects how to turn an RBel value into a JSON value.

```rbel code=json-encode-value
(define-function json/writer/value (value schema)
  (if (bel/id schema 'false) (bel/err 'json-schema-mismatch))
  (if (bel/id schema t) (set schema nil))
  (let type (schema-kind schema)
    (if (= type 'nullable-string)
        (set type (if value 'string 'null)))
    (if (= type 'string)
        (if (string? value) (writer-quote value) (bel/err 'json-schema-mismatch))
        (= type 'boolean)
        (if (bel/id value t) "true" (not value) "false" (bel/err 'json-schema-mismatch))
        (= type 'integer)
        (if (integer? value) (std/json/writer/integer value)
            (bel/err 'json-schema-mismatch))
        (= type 'number)
        (std/json/writer/number value)
        (= type 'null)
        (if (not value) "null" (bel/err 'json-schema-mismatch))
        (= type 'array)
        (std/json/writer/array value (record/get schema "items"))
        (= type 'object)
        (std/json/writer/object value schema)
        (bel/err 'unsupported-json-encoding-schema))))
(export json/writer/value)
```

### Numbers

A rational has a finite decimal representation when its denominator has no
prime factors other than 2 and 5. Scale it to an integer and place the decimal
point in its JSON spelling.

```rbel code=json-encode-number
(define-function json/writer/integer (value)
  (rbel/integer/to-text value))
(export json/writer/integer)

(define-function json/writer/number (value)
  (if (integer? value)
      (std/json/writer/integer value)
      (std/json/writer/ordinary-number value)))
(export json/writer/number)

(define-function json/writer/ordinary-number (value)
  (if (not (real? value)) (bel/err 'json-schema-mismatch))
  (if (integer? value) (rbel/integer/to-text value)
      (bel/withs (denominator (bel/litnum (list '+ (bel/srden (bel/numr value)) bel/i1))
              scaled value
              places 0)
        (while (integer? (/ denominator 2)) (set denominator (/ denominator 2)))
        (while (integer? (/ denominator 5)) (set denominator (/ denominator 5)))
        (if (not (= denominator 1)) (bel/err 'nonterminating-json-number))
        (while (not (integer? scaled))
          (set scaled (* scaled 10) places (+ places 1)))
        (let digits (rbel/integer/to-text (abs scaled))
          (while (<= (bel/len digits) places) (set digits (bel/join \0 digits)))
          (append (if (< value 0) "-" nil)
                  (take digits (- (bel/len digits) places))
                  "."
                  (drop digits (- (bel/len digits) places)))))))
(export json/writer/ordinary-number)
```

### Arrays

Encode each item using the array's `items` schema.

```rbel code=json-encode-array
(define-function json/writer/array (value items)
  (if (not (list? value)) (bel/err 'json-schema-mismatch))
  (if (and value (not items)) (bel/err 'missing-json-item-schema))
  (append "[" (writer-join (map value (function (item) (std/json/writer/value item items)))) "]"))
(export json/writer/array)
```

### Objects

Encode each property using its schema, rejecting duplicate or undescribed names.

```rbel code=json-encode-object
(define-function json/writer/object (value schema)
  (if (not (list? value)) (bel/err 'json-schema-mismatch))
  (bel/withs (seen nil
          properties (record/get schema "properties")
          fields (map value
                      (fn (entry)
                        (if (not (and (list? entry) (= (bel/len entry) 2) (string? (bel/car entry))))
                            (bel/err 'json-schema-mismatch))
                        (let key (bel/car entry)
                          (if (get key seen) (bel/err 'duplicate-json-property))
                          (set seen (bel/cons (list key t) seen))
                          (let property (get key properties)
                            (if (not property) (bel/err 'missing-json-property-schema))
                            (append (writer-quote key) ":"
                                    (std/json/writer/value (second entry) (second property))))))))
    (std/json/check-required value schema)
    (append "{" (writer-join fields) "}")))
(export json/writer/object)
```

### Encode a complete value

A false schema rejects a value at any position. An unconstrained schema
(`true` or `{}`) does not identify a JSON type, so encoding with it is
unsupported until the caller supplies a type. In particular, `nil` could mean
false, null, an empty array, or an empty object.

Check the schema, prepare the value, and write it as JSON.

```rbel code=json-encode
(define-function json/encode (value schema)
  (std/json/reader/check-schema schema)
  (std/json/writer/value value schema))
(export json/encode)
```

```rbel example=json-encode-boolean-schema
(list (bel/onerr 'rejected (std/json/encode t 'false))
      (bel/onerr 'needs-type (std/json/encode nil t))
      (bel/onerr 'rejected
        (std/json/encode '(t) (list (std/json/schema/types/array)
                                   (std/json/schema/reject-items)))))
=> (rejected needs-type rejected)
```

A schema distinguishes the boolean false from the empty string when the
RBel values are both `nil`.

```rbel example=json-encode-object
(bel/withs (schema (list (std/json/schema/types/object)
                     (std/json/schema/properties
                       (std/json/schema/property "name" (std/json/schema/types/string))
                       (std/json/schema/property "active" (std/json/schema/types/boolean))))
        value '(("name" "Ada") ("active" nil))
        text (std/json/encode value schema))
  (list text (std/json/decode text schema)))
=> ("{\"name\":\"Ada\",\"active\":false}" (("name" "Ada") ("active" nil)))
```

The same RBel value encodes differently when the schema says null or array.

```rbel example=json-encode-empty-array-and-null
(list (std/json/encode nil (list (std/json/schema/types/null)))
      (std/json/encode nil (list (std/json/schema/types/array))))
=> ("null" "[]")
```

An array schema guides the elements of a nested array. The null property and
boolean false both become `nil` in RBel, but the schema distinguishes them at
the JSON boundary.

```rbel example=json-encode-nested-array
(bel/withs (schema (list (std/json/schema/types/object)
                     (std/json/schema/properties
                       (std/json/schema/property "flags"
                         (std/json/schema/types/array)
                         (std/json/schema/items (std/json/schema/types/boolean)))
                       (std/json/schema/property "note" (std/json/schema/types/null))))
        value '(("flags" (t nil)) ("note" nil))
        text (std/json/encode value schema))
  (list text (std/json/decode text schema)))
=> ("{\"flags\":[true,false],\"note\":null}" (("flags" (t nil)) ("note" nil)))
```

Numbers with finite decimal representations round trip exactly. An integer
schema accepts only integers.

```rbel example=json-encode-numbers
(bel/withs (schema (list (std/json/schema/types/array)
                     (std/json/schema/items (std/json/schema/types/number)))
        text (std/json/encode '(2 -1/8 1/20) schema))
  (list text (std/json/decode text schema)))
=> ("[2,-0.125,0.05]" (2 -1/8 1/20))
```

Integral results use the same JSON spelling across ordinary, compact decimal,
and exact arithmetic representations, for both numeric schemas.

```rbel example=json-encode-exact-integers
(bel/withs (integer-schema (list (std/json/schema/types/integer))
        number-schema (list (std/json/schema/types/number))
        exact (+ (rbel/decimal/from-text "1.0") 1)
        decimal (rbel/decimal/from-text "-2.0"))
  (list (std/json/encode exact integer-schema)
        (std/json/encode exact number-schema)
        (std/json/encode decimal integer-schema)
        (std/json/encode decimal number-schema)))
=> ("2" "2" "-2" "-2")
```

```rbel example=json-encode-nonterminating-number
(bel/onerr 'unsupported
  (std/json/encode 1/3 (list (std/json/schema/types/number))))
=> unsupported
```

A required property must be present, even when its value is false. The check
also applies to nested objects.

```rbel example=json-required-property
(bel/withs (schema (list (std/json/schema/types/object)
                     (std/json/schema/properties
                       (std/json/schema/property "active" (std/json/schema/types/boolean)))
                     (std/json/schema/required "active"))
        value '(("active" nil)))
  (list (std/json/encode value schema)
        (std/json/decode "{\"active\":false}" schema)
        (bel/onerr 'missing (std/json/encode nil schema))
        (bel/onerr 'missing (std/json/decode "{}" schema))))
=> ("{\"active\":false}" (("active" nil)) missing missing)
```

Large integers keep their exact digits through the JSON boundary.

```rbel example=json-compact-integer-round-trip
(bel/withs (schema (list (std/json/schema/types/integer))
        value (std/json/decode "9007199254740993" schema))
  (list (rbel/integer/to-text value) (std/json/encode value schema)))
=> ("9007199254740993" "9007199254740993")
```

```rbel example=json-compact-integer-array
(bel/withs (schema (list (std/json/schema/types/array)
                     (std/json/schema/items (std/json/schema/types/integer)))
        value (std/json/decode "[999,1000,-1000,9007199254740993]" schema))
  (list (map value rbel/integer/to-text) (std/json/encode value schema)))
=> (("999" "1000" "-1000" "9007199254740993") "[999,1000,-1000,9007199254740993]")
```

Decimal and exponent spellings that have integer values use the same compact
representation. Encoding preserves the value rather than its original spelling.

```rbel example=json-integer-decimal-exponent
(bel/withs (schema (list (std/json/schema/types/array)
                     (std/json/schema/items (std/json/schema/types/integer)))
        value (std/json/decode "[9007199254740993.0,-1.25e4]" schema))
  (list (map value rbel/integer/to-text) (std/json/encode value schema)))
=> (("9007199254740993" "-12500") "[9007199254740993,-12500]")
```

A large exponent on zero does not require constructing the corresponding
power of ten. A nonzero integer with an exponent beyond 999 can also be read
when the current representation has enough resources.

```rbel example=json-large-exponents
(list (std/json/decode "0e100000000000000000000")
      (bel/len (rbel/integer/to-text (std/json/decode "1e1000"))))
=> (0 1001)
```
