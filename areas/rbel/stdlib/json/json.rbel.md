# JSON in RBel

[[JSON]] is the lingua franca of data on the web, and while we think [[RBel]] will be the de-facto standard someday, we have to work with JSON to interface with other systems and programming languages for now. Our core principles are very simple:

1. Use JSON schema at interchange boundries so that we can represent external JSON faithfully inside RBel, and we can represent it faithfully when it leaves RBel. Internally, all JSON-derived data should look and behave the same as all other RBel data.
2. We do not use JSON datatypes (null, false, for instance) inside of RBel ever. Ever. We find those distinctions inelegant and JavaScript's warts should not be passed to RBel.
3. JavaScript's `JSON.parse()` is a good enough example of how to handle JSON for most cases. It supports revivers and serializers to take rich JS objects and turn them into compatible strings and vice versa.

JSON is defined by JavaScript / ECMAScript, so when we talk about JSON, we'll default to the most recent standard available.

## Read JSON values

We use `std/json/schema` to describe how values enter and leave JSON. We'll load this up front so we can use it throughout.

```rbel code=json-schema-dependency pending
(load "schema.rbel.md")
```

### Whitespace and the next character

Inherently, JSON starts its life as a string, so our first step is to take a string and start doing stuff to it.

```rbel code=json-basics pending
(def std/json/reader/whitespace? (character)
  (if (in character \sp \tab \lf \cr) t nil))

(def std/json/reader/skip-whitespace (text)
  (while (and text (std/json/reader/whitespace? (car text)))
    (set text (cdr text)))
  text)

 (def std/json/reader/next-character (text)
  (let text (std/json/reader/skip-whitespace text)
    (if text (car text) nil)))
```

A space is one of JSON’s whitespace characters.

```rbel example=json-basics pending
(std/json/reader/whitespace? \sp)
=> t
```

An ordinary letter is not JSON whitespace.

```rbel example=json-basics-2 pending
(std/json/reader/whitespace? \a)
=> nil
```

Skipping whitespace leaves the array’s opening bracket at the start of the remaining text.

```rbel example=json-basics-3 pending
(std/json/reader/skip-whitespace "  [1,2,3]")
=> "[1,2,3]"
```

The next non-whitespace character identifies the beginning of an array.

```rbel example=json-basics-4 pending
(std/json/reader/next-character "  [1,2,3]")
=> \[
```

The same lookup finds the first digit of a number.

```rbel example=json-basics-5 pending
(std/json/reader/next-character "  42")
=> \4
```

Whitespace with no following value leaves no next character.

```rbel example=json-basics-6 pending
(std/json/reader/next-character "  ")
=> nil
```

### Literal values

OK. Now, let's take those strings and start making them RBel Data. We'll start with the constant-y kinds of values.

```rbel code=json-decode pending
(def std/json/reader/literal (text)
  (let text (std/json/reader/skip-whitespace text)
    (if (= text "true") t
        (= text "false") nil
        (= text "null") nil
        (err 'invalid-json-value))))
```

JSON `true` becomes RBel `t`.

```rbel example=decode-json-literals pending
(std/json/reader/literal "true")
=> t
```

JSON `false` becomes `nil`, even when whitespace comes before it.

```rbel example=decode-json-literals-2 pending
(std/json/reader/literal "  false")
=> nil
```

JSON `null` also becomes `nil`.

```rbel example=decode-json-literals-3 pending
(std/json/reader/literal "null")
=> nil
```

### Strings

Next, let's do strings.

The current `chars` table starts with Latin-1 characters in code-point
order, and Bel lists are one-indexed. Entries 9 and 13 therefore provide
backspace and form feed; the first 32 entries are the JSON control characters.
These lookups depend on that table order. Once RBel has general Unicode
character operations, use those instead.

```rbel code=json-string-reader pending
(def std/json/reader/control-character? (character)
  (let position (pos character chars caris)
    (and position (< position 33))))

(def std/json/reader/string-escape (character)
  (if (in character (car "\"") (car "\\") \/) character
      (id character \b) (car (nth 9 chars))
      (id character \f) (car (nth 13 chars))
      (id character \n) \lf
      (id character \r) \cr
      (id character \t) \tab
      (err 'unsupported-json-string-escape)))

```

Read one ordinary or escaped character and return the remaining input.

```rbel code=json-string-character pending
(def std/json/reader/string-character (text)
  (let character (car text)
    (if (id character (car "\\"))
        (if (cdr text)
            (list (std/json/reader/string-escape (cadr text)) (cddr text))
            (err 'invalid-json-string))
        (if (std/json/reader/control-character? character)
            (err 'invalid-json-string)
            (list character (cdr text))))))

```

Read characters until the closing quote, then return the string and remaining input.

```rbel code=json-string pending
(def std/json/reader/string (text)
  (if (no (and text (id (car text) (car "\""))))
      (err 'invalid-json-string))
  (set text (cdr text))
  (let characters nil
    (while (and text (no (id (car text) (car "\""))))
      (let (character remaining) (std/json/reader/string-character text)
        (set characters (join character characters))
        (set text remaining)))
    (if (no text) (err 'invalid-json-string))
    (list (rev characters) (cdr text))))
```

Reading a string returns its value and the input that follows it.

```rbel example=json-string-reader pending
(std/json/reader/string "\"hello\",")
=> ("hello" ",")
```

An escaped quote belongs to the string; the closing quote ends it.

```rbel example=json-string-reader-2 pending
(std/json/reader/string "\"say \\\"hi\\\"\" ]")
=> ("say \"hi\"" " ]")
```

The newline escape becomes a newline character.

```rbel example=json-string-reader-3 pending
(= (car (std/json/reader/string "\"a\\nb\"")) (list \a \lf \b))
=> t
```

The first character in the current character table is a control character.

```rbel example=json-string-reader-4 pending
(std/json/reader/control-character? (car (nth 1 chars)))
=> t
```

An ordinary letter is not a control character.

```rbel example=json-string-reader-5 pending
(std/json/reader/control-character? \a)
=> nil
```

The `b` escape represents backspace.

```rbel example=json-string-reader-6 pending
(charn (std/json/reader/string-escape \b))
=> 8
```

The `f` escape represents form feed.

```rbel example=json-string-reader-7 pending
(charn (std/json/reader/string-escape \f))
=> 12
```

### Numbers

Now numbers.

```rbel code=json-number-reader pending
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



The scanner stops at the comma following an integer.

```rbel example=json-number-reader pending
(std/json/reader/number-end "42,")
=> ","
```

A negative fraction and its exponent are consumed together, leaving the closing bracket.

```rbel example=json-number-reader-2 pending
(std/json/reader/number-end "-0.5e+10]")
=> "]"
```

An uppercase exponent with a negative sign is also part of the number.

```rbel example=json-number-reader-3 pending
(std/json/reader/number-end "1E-400}")
=> "}"
```

### Converting numbers

Number conversion does not yet limit exponent size. A short input with a very
large exponent can require excessive work, so this needs a limit before the
reader handles untrusted input.

```rbel code=json-number-value pending
(def std/json/reader/number (text)
  (withs (remaining (std/json/reader/number-end text)
          spelling (first (- (len text) (len remaining)) text)
          (mantissa exponent) (split (fn (character) (in character \e \E)) spelling)
          value (parsenum mantissa i10)
          power (if exponent (parsenum (cdr exponent) i10) 0))
    (while (> power 0)
      (set value (* value 10) power (- power 1)))
    (while (< power 0)
      (set value (/ value 10) power (+ power 1)))
    (list value remaining)))
```

An integer becomes an RBel number, with the following comma left for the enclosing reader.

```rbel example=json-number-value pending
(std/json/reader/number "42,")
=> (42 ",")
```

A negative decimal becomes an exact rational number.

```rbel example=json-number-value-2 pending
(std/json/reader/number "-1.25]")
=> (-5/4 "]")
```

A negative exponent scales the decimal down.

```rbel example=json-number-value-3 pending
(std/json/reader/number "6.25e-2}")
=> (1/16 "}")
```

A positive exponent scales the decimal up.

```rbel example=json-number-value-4 pending
(std/json/reader/number "1.2E+2")
=> (120 nil)
```

### Reading values

The reader matches literal text and leaves any following input for its caller.

```rbel code=json-composite-reader pending
(def std/json/reader/literal-value (text spelling value)
  (if (= (first (len spelling) text) spelling)
      (list value (drop (len spelling) text))
      (err 'invalid-json-value)))
```

The first character tells us what kind of JSON value follows. We keep that
kind long enough to distinguish `false` from `null`.

```rbel code=json-value-kind pending
(def std/json/reader/kind (character)
  (if (id character (car "\"")) "string"
      (id character \[) "array"
      (id character \{) "object"
      (or (id character \-) (std/json/reader/digit? character)) "number"
      (in character \t \f) "boolean"
      (id character \n) "null"
      (err "Expected a JSON value")))
```

```rbel example=json-value-kind-boolean pending
(std/json/reader/kind \f)
=> "boolean"
```

```rbel example=json-value-kind-null pending
(std/json/reader/kind \n)
=> "null"
```

Each kind delegates to the reader that knows how to consume it.

```rbel code=json-read-kind pending
(def std/json/reader/read-kind (kind text schema conversion)
  (if (= kind "string") (std/json/reader/string text)
      (= kind "array") (std/json/reader/array text schema conversion)
      (= kind "object") (std/json/reader/object text schema conversion)
      (= kind "number") (std/json/reader/number text)
      (id (car text) \t) (std/json/reader/literal-value text "true" t)
      (id (car text) \f) (std/json/reader/literal-value text "false" nil)
      (std/json/reader/literal-value text "null" nil)))
```

Reading a value combines those steps, checks its schema, and applies any
`on-read` conversion.

```rbel code=json-read-value pending
(def std/json/reader/value (text (o schema) (o conversion))
  (let text (std/json/reader/skip-whitespace text)
    (if (no text) (err "Expected a JSON value"))
    (withs (kind (std/json/reader/kind (car text))
            (value remaining) (std/json/reader/read-kind kind text schema conversion)
            expected (std/field schema "type")
            revive (std/field conversion 'on-read))
      (if (and expected (no (= expected kind))
               (no (and (= expected "integer") (= kind "number") (int value))))
          (err 'json-schema-mismatch))
      (list (if revive (revive value) value) remaining))))
```

### Arrays

An array begins with an opening bracket. An immediate closing bracket represents an empty list.

```rbel code=json-read-array pending
(def std/json/reader/array (text (o schema) (o conversion))
  (let remaining (std/json/reader/skip-whitespace (cdr text))
    (if (and remaining (id (car remaining) \]))
        (list nil (cdr remaining))
        (std/json/reader/array-items remaining (std/field schema "items")
                                     (std/field conversion 'items)))))
```

Otherwise, read each value and continue at a comma or finish at the closing bracket.

```rbel code=json-read-array-items pending
(def std/json/reader/array-items (text (o schema) (o conversion))
  (let (value remaining) (std/json/reader/value text schema conversion)
    (set remaining (std/json/reader/skip-whitespace remaining))
    (if (and remaining (id (car remaining) \]))
        (list (list value) (cdr remaining))
        (and remaining (id (car remaining) \,))
        (let (values rest) (std/json/reader/array-items (cdr remaining) schema conversion)
          (list (join value values) rest))
        (err "Expected a comma or closing bracket after the array item"))))
```

An array becomes a list; the comma after its closing bracket remains unread.

```rbel example=json-composite-reader pending
(std/json/reader/value "[1, true, null],")
=> ((1 t nil) ",")
```

An empty array becomes `nil`.

```rbel example=json-composite-reader-3 pending
(std/json/reader/value "[]")
=> (nil nil)
```

### Objects

An object begins with an opening brace. An immediate closing brace represents an empty record.

```rbel code=json-read-object pending
(def std/json/reader/object (text (o schema) (o conversion))
  (let remaining (std/json/reader/skip-whitespace (cdr text))
    (if (and remaining (id (car remaining) \}))
        (list nil (cdr remaining))
        (std/json/reader/object-items remaining schema conversion))))
```

Each field has a string key, a colon, and a value. A property schema and separate conversion rules guide how that value is read.

```rbel code=json-read-object-key pending
(def std/json/reader/object-key (text)
  (let text (std/json/reader/skip-whitespace text)
    (if (and text (id (car text) (car "\"")))
        (std/json/reader/string text)
        (err "Expected a quoted object key"))))
```

Reading the key leaves the colon and value for the next step.

```rbel example=json-read-object-key pending
(std/json/reader/object-key "\"name\" : 1")
=> ("name" " : 1")
```

A colon separates the key from its value.

```rbel code=json-read-object-colon pending
(def std/json/reader/after-object-colon (text)
  (let text (std/json/reader/skip-whitespace text)
    (if (and text (id (car text) \:))
        (cdr text)
        (err "Expected a colon after the object key"))))
```

```rbel example=json-read-object-colon pending
(std/json/reader/after-object-colon " : 1")
=> " 1"
```

The field reader combines the key and value, using any property schema
and conversion for that key.

```rbel code=json-read-object-field pending
(def std/json/reader/object-field (text (o schema) (o conversion))
  (withs ((key remaining) (std/json/reader/object-key text)
          value-text (std/json/reader/after-object-colon remaining)
          property-schema (std/field (std/field schema "properties") key)
          property-conversion (std/field (std/field conversion 'properties) key)
          (value rest) (std/json/reader/value value-text property-schema property-conversion))
    (list (list key value) rest)))
```

The field reader returns the key and value together, followed by the remaining input.

```rbel example=json-read-object-field pending
(std/json/reader/object-field "\"name\":\"Ada\", \"active\":true")
=> (("name" "Ada") ", \"active\":true")
```

After a field, a closing brace finishes the object; a comma introduces another field.

```rbel code=json-read-object-items pending
(def std/json/reader/object-items (text (o schema) (o conversion))
  (withs ((field remaining) (std/json/reader/object-field text schema conversion)
          remaining (std/json/reader/skip-whitespace remaining))
    (if (and remaining (id (car remaining) \}))
        (list (list field) (cdr remaining))
        (and remaining (id (car remaining) \,))
        (let (fields after) (std/json/reader/object-items (cdr remaining) schema conversion)
          (list (join field fields) after))
        (err "Expected a comma or closing brace after the object field"))))
```

An object becomes a record, and its nested array becomes a list.

```rbel example=json-composite-reader-2 pending
(std/json/reader/value "{\"name\":\"Ada\",\"scores\":[1,2]}")
=> ((("name" "Ada") ("scores" (1 2))) nil)
```

An empty object also becomes `nil`.

```rbel example=json-composite-reader-4 pending
(std/json/reader/value "{}")
=> (nil nil)
```

### Decode a complete value

OK, let's combine all of them into our final decoder.

```rbel code=implementation-for-std/json/decode pending
(def std/json/decode (text (o schema) (o conversion))
  (std/json/schema/check schema)
  (let (value remaining) (std/json/reader/value text schema conversion)
    (if (std/json/reader/skip-whitespace remaining)
        (err "Unexpected text after the JSON value")
        value)))
```

The decoder reads nested arrays and converts `false` to `nil`.

```rbel example=decode-json-composite pending
(std/json/decode "[1, [2, 3], false]")
=> (1 (2 3) nil)
```

Object fields retain their string keys, and array values become lists.

```rbel example=decode-json-composite-2 pending
(std/json/decode "{\"name\":\"Ada\",\"scores\":[1,2]}")
=> (("name" "Ada") ("scores" (1 2)))
```

A trailing comma in an array is invalid.

```rbel example=decode-json-composite-3 pending
(onerr 'invalid (std/json/decode "[1,]"))
=> invalid
```

An object key must be followed by a colon.

```rbel example=decode-json-composite-4 pending
(onerr 'invalid (std/json/decode "{\"name\" \"Ada\"}"))
=> invalid
```

A complete JSON value cannot be followed by other non-whitespace text.

```rbel example=decode-json-composite-5 pending
(onerr 'invalid (std/json/decode "[1] trailing"))
=> invalid
```

The decoder reads an integer.

```rbel example=decode-json-number pending
(std/json/decode "42")
=> 42
```

Leading and trailing whitespace are allowed around a negative decimal.

```rbel example=decode-json-number-2 pending
(std/json/decode "  -1.25  ")
=> -5/4
```

A negative exponent scales the decoded number down.

```rbel example=decode-json-number-3 pending
(std/json/decode "6.25e-2")
=> 1/16
```

A positive exponent scales the decoded number up.

```rbel example=decode-json-number-4 pending
(std/json/decode "1.2E+2")
=> 120
```

The decoder returns the contents of a JSON string.

```rbel example=decode-json-string pending
(std/json/decode "\"hello\"")
=> "hello"
```

Whitespace around a JSON string is ignored.

```rbel example=decode-json-string-2 pending
(std/json/decode "  \"hello\"  ")
=> "hello"
```



A JSON string becomes an RBel string.

```rbel example=decode-json pending
(std/json/decode "\"hello\"")
=> "hello"
```

A JSON array becomes an RBel list.

```rbel example=decode-json-2 pending
(std/json/decode "[1,2,3]")
=> (1 2 3)
```

A field can be looked up in the record produced from an object.

```rbel example=decode-json-3 pending
(std/field (std/json/decode "{\"name\":\"Ada\"}") "name")
=> "Ada"
```

### Boolean and null values

RBel, by design, has very few primitive value types. We do not want to implement other language types in RBel internal representations, as they'd muddy our [[strategic precision]] and [[tactical ambiguity]] goals. JavaScript values like `null` and `false` should not be represented inside of RBel.

Without a schema, JSON `false` becomes `nil`.

```rbel example=schema-guided-boolean pending
(std/json/decode "false")
=> nil
```

Without a schema, JSON `null` also becomes `nil`.

```rbel example=schema-guided-boolean-2 pending
(std/json/decode "null")
=> nil
```

## Describe values with schemas

Rather than leave coworkers [[yolo]]-ing a type, when we read the value in, it's a good idea to use [[JSON Schema]] to describe the type of value that you're expecting.

A boolean schema rejects JSON `null` before the distinction is lost.

```rbel example=schema-guided-values pending
(onerr 'mismatch (std/json/decode "null" (std/json/schema/boolean)))
=> mismatch
```

A null schema likewise rejects JSON `false`.

```rbel example=schema-guided-values-2 pending
(onerr 'mismatch (std/json/decode "false" (std/json/schema/null)))
=> mismatch
```

Unsupported constraints are reported even when the input omits the property.

```rbel example=schema-unsupported-property pending
(onerr 'unsupported
  (std/json/decode "{}"
    '(("properties" (("count" (("minimum" 1))))))))
=> unsupported
```

An externally supplied schema can describe a boolean without constructors.

```rbel example=schema-external-boolean pending
(std/json/decode "true" '(("type" "boolean")))
=> t
```

## Customize conversion

Callbacks run as values are read, before the entire document is checked. An
invalid document can therefore invoke an `on-read` callback before decoding
fails.

Conversion rules are separate from schemas. They can transform a value,
each array item, or named object properties.

```rbel code=json-conversion-rules pending
(def std/json/conversion/on-read (callback)
  (list (list 'on-read callback)))

(def std/json/conversion/items (conversion)
  (list (list 'items conversion)))

(def std/json/conversion/property (name conversion)
  (list name conversion))

(def std/json/conversion/properties properties
  (list (list 'properties properties)))
```

A separate `on-read` callback converts a boolean `false` to `disabled`.

```rbel example=schema-guided-boolean-3 pending
(withs (schema (std/json/schema/boolean)
        conversion (std/json/conversion/on-read
                     (fn (value) (if value 'enabled 'disabled))))
  (std/json/decode "false" schema conversion))
=> disabled
```

The item schema describes each boolean; a separate conversion applies to each array element.

```rbel example=schema-guided-values-3 pending
(withs (schema (std/json/schema/array (std/json/schema/boolean))
        conversion (std/json/conversion/items
                     (std/json/conversion/on-read
                       (fn (value) (if value 'enabled 'disabled)))))
  (std/json/decode "[true,false]" schema conversion))
=> (enabled disabled)
```

The property schema describes the field; a separate conversion transforms its value.

```rbel example=schema-guided-values-4 pending
(withs (schema (std/json/schema/object
                (list (list "active" (std/json/schema/boolean))))
        conversion (std/json/conversion/properties
                     (std/json/conversion/property "active"
                       (std/json/conversion/on-read
                         (fn (value) (if value 'enabled 'disabled))))))
  (std/json/decode "{\"active\":false}" schema conversion))
=> (("active" disabled))
```
