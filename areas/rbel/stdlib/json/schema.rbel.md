# Integer record schemas

A coworker can use one integer record declaration to check action inputs and
describe them to a model. The validator and the JSON Schema projection
read the same declaration.

## Direction

RBel should support the JSON Schema standard so schemas can be shared with
other systems as well as constructed in RBel. Provide composable constructors
as a convenient way to describe schemas; callers can also supply schemas from
other systems.

Start with the types, object properties, and array items needed by the JSON
reader, and expand toward broader JSON Schema support as uses require it.
Report unsupported constraints rather than implying they were validated.

Keep RBel-specific conversion callbacks separate from the portable schema.
The reader can use both a schema and conversion behavior without putting
executable RBel functions into JSON Schema data.

The integer-record work below is the current starting point; it is not yet a
general implementation of this direction.

## Construct schemas

These constructors build the same records accepted from another system.

```rbel code=json-schema-constructors pending
(def std/json/schema/type (name)
  (list (list "type" name)))

(def std/json/schema/boolean () (std/json/schema/type "boolean"))
(def std/json/schema/null () (std/json/schema/type "null"))
(def std/json/schema/string () (std/json/schema/type "string"))
(def std/json/schema/number () (std/json/schema/type "number"))
(def std/json/schema/integer () (std/json/schema/type "integer"))

(def std/json/schema/array (items)
  (list '("type" "array") (list "items" items)))

(def std/json/schema/object (properties)
  (list '("type" "object") (list "properties" properties)))
```

An array schema can describe its items with another schema.

```rbel example=json-schema-array pending
(std/json/schema/array (std/json/schema/boolean))
=> (("type" "array") ("items" (("type" "boolean"))))
```

## Check supported schema features

Check the whole schema before reading a value, including properties and items
that might not appear in the input. Unsupported keywords raise an error.

```rbel code=json-schema-supported pending
(def std/json/schema/check (schema)
  (if (no (proper schema)) (err "Expected a schema record"))
  (each entry schema
    (if (no (and (proper entry) (= (len entry) 2)))
        (err "Expected a schema keyword and value"))
    (let (key value) entry
      (if (= key "type")
          (if (no (in value "null" "boolean" "string" "number" "integer" "array" "object"))
              (err "Unsupported schema type"))
          (= key "items")
          (std/json/schema/check value)
          (= key "properties")
          (do (if (no (proper value)) (err "Expected schema properties"))
              (each property value
                (if (no (and (proper property) (= (len property) 2) (string (car property))))
                    (err "Expected a property name and schema"))
                (std/json/schema/check (cadr property))))
          (err "Unsupported JSON Schema keyword"))))
  schema)
```

The current record representation cannot distinguish an empty schema object
from a JSON `false` schema once both have become `nil`. Boolean schemas
from external JSON need a boundary representation that preserves that
distinction before this checker can support them safely.

## Declare fields

Each field names its type and minimum. The `required` marker means the caller
must supply the field. Here, a roll needs at least one side and can take a
nonnegative seed.

```bel
'((sides (integer) (required) (minimum 1))
  (seed  (integer)            (minimum 0)))
```

## Validate a call

The validator checks each supplied value against its field rules. It rejects
unknown or repeated keys, and accepts an omitted optional field.

```rbel code=validate-integer-record pending
(def std/json/schema/integer-record-valid (fields input)
  (and (proper input)
       (all (fn (entry)
              (and (proper entry) (= 2 (len entry))
                   (get (car entry) fields)))
            input)
       (no (dups (map car input)))
       (all (fn ((name . rules))
              (let entry (get name input)
                (if entry
                    (let value (cadr entry)
                      (and (get 'integer rules) (int value) (<= (std/field rules 'minimum) value)))
                    (no (get 'required rules)))))
            fields)))
```

A d6 request can omit its seed. Zero sides fails the minimum.

```rbel example=validate-integer-record pending
(std/json/schema/integer-record-valid
  '((sides (integer) (required) (minimum 1)) (seed (integer) (minimum 0)))
  '((sides 6)))
=> t

(std/json/schema/integer-record-valid
  '((sides (integer) (required) (minimum 1)) (seed (integer) (minimum 0)))
  '((sides 0)))
=> nil
```

## Check a result against its request

An output declaration can pair the field rules with a Bel function. The
validator checks the result record first, then passes the original input
and the result to that function. Only the field rules describe the JSON
Schema shape.

```rbel code=validate-integer-record-output pending
(def std/json/schema/integer-record-output-valid (output input result)
  (and (std/json/schema/integer-record-valid (std/field output 'fields) result)
       ((std/field output 'check) input result)))
```

A result can have the right shape and still exceed the request’s limit.

```rbel example=validate-integer-record-output pending
(std/json/schema/integer-record-output-valid
  (list '(fields ((value (integer) (required) (minimum 1))))
        (list 'check (fn (input result)
                       (<= (std/field result 'value) (std/field input 'limit)))))
  '((limit 6)) '((value 7)))
=> nil
```

## Describe the input to a model

The JSON Schema uses the same names, minima, and required fields as the
validator.

```rbel code=integer-record-schema pending
(def std/json/schema/integer-record-schema (fields)
  (list 'object
    '("type" "object")
    '("additionalProperties" false)
    (list "properties"
      (cons 'object
        (map (fn ((name . rules))
               (if (no (get 'integer rules)) (err 'unsupported-schema-field))
               (list (nom name)
                 (list 'object '("type" "integer")
                   (list "minimum" (std/field rules 'minimum)))))
             fields)))
    (list "required"
      (cons 'array
        (map (fn (field) (nom (car field)))
             (keep (fn (field) (get 'required (cdr field))) fields))))))
```

```rbel example=integer-record-schema pending
(std/field (cdr (std/json/schema/integer-record-schema
  '((sides (integer) (required) (minimum 1)) (seed (integer) (minimum 0)))))
  "required")
=> (array "sides")
```
