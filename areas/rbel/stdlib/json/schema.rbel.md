# JSON Schema in RBel

A service expects a string. What should happen when a caller supplies
a number? A schema describes the value the service accepts. The
[JSON reader](json.rbel.md#supported-schema-checks) uses that description
to report a mismatch before the application uses the value.

The `std/json/schema` constructors build entries for [JSON Schema](https://json-schema.org/)
draft 2020-12. The reader checks a subset of those rules.

The constructors bind functions directly with `set` and `fn` so loading
the schema vocabulary does not expand `def` for every keyword.

## General constructs

Start with a list containing one entry. The key `"type"` identifies
the rule and `"string"` names the expected type.

In schema data, use the symbols `t`, `false`, and `null` for JSON true,
false, and null. They are distinct from strings with the same spelling.

```rbel code
(namespace std)
```

```rbel example=json-schema-object
(list (list "type" "string"))
=> (("type" "string"))
```

A schema-valued constructor accepts entries as usual, or
`std/json/schema/any-value` (which is `t`) to accept any value, or
`'false` to reject every value. Named `reject-*` helpers are available for common cases.
The false value can also be used in lists of schemas and literal values.

```rbel code=json-schema-boolean-schemas
(set json/schema/any-value t)

(set json/schema/schema-value
  (fn (entries)
    (if (and (not (bel/cdr entries))
             (or (bel/id (bel/car entries) t)
                 (bel/id (bel/car entries) 'false)))
        (bel/car entries)
        entries)))
(export json/schema/any-value)
(export json/schema/schema-value)
```

The type helper creates a type entry.

```rbel code=json-schema-type
(set json/schema/type (fn (name) (list "type" name)))
(export json/schema/type)
```

```rbel example=json-schema-type
(std/json/schema/type "string")
=> ("type" "string")
```

## Schema construction

### Primitive types

A boolean is either true or false.

```rbel code=json-schema-boolean
(set json/schema/types/boolean (fn () (std/json/schema/type "boolean")))
(export json/schema/types/boolean)
```

```rbel example=json-schema-boolean
(list (std/json/schema/types/boolean))
=> (("type" "boolean"))
```

A string is JSON text.

```rbel code=json-schema-string
(set json/schema/types/string (fn () (std/json/schema/type "string")))
(export json/schema/types/string)
```

```rbel example=json-schema-string
(list (std/json/schema/types/string))
=> (("type" "string"))
```

A number can include a fractional part.

```rbel code=json-schema-number
(set json/schema/types/number (fn () (std/json/schema/type "number")))
(export json/schema/types/number)
```

```rbel example=json-schema-number
(list (std/json/schema/types/number))
=> (("type" "number"))
```

An integer is a number with no fractional part.

```rbel code=json-schema-integer
(set json/schema/types/integer (fn () (std/json/schema/type "integer")))
(export json/schema/types/integer)
```

```rbel example=json-schema-integer
(list (std/json/schema/types/integer))
=> (("type" "integer"))
```

Null describes the JSON value null.

```rbel code=json-schema-null
(set json/schema/types/null (fn () (std/json/schema/type "null")))
(export json/schema/types/null)
```

```rbel example=json-schema-null
(list (std/json/schema/types/null))
=> (("type" "null"))
```

### Arrays and items

An array type entry describes a JSON array. An items entry describes each
item when no positional item schemas are present.

```rbel code=json-schema-array
(set json/schema/types/array (fn () (std/json/schema/type "array")))

(set json/schema/items (fn entries (list "items" (std/json/schema/schema-value entries))))
(export json/schema/types/array)
(export json/schema/items)
```

```rbel example=json-schema-array
(list
  (std/json/schema/types/array)
  (std/json/schema/items
    (std/json/schema/types/string)))
=> (("type" "array") ("items" (("type" "string"))))
```

Use `prefix-items` to describe items by position. Each argument is a schema
for the corresponding position. If `items` is also present, it describes
items after those positions.

```rbel code=json-schema-prefix-items
(set json/schema/prefix-items (fn schemas (list "prefixItems" schemas)))
(export json/schema/prefix-items)
```

Here, the first item is a string, the second is an integer, and any remaining
items are booleans. These schemas do not require the array to have two items.

```rbel example=json-schema-prefix-items
(list (std/json/schema/types/array)
      (std/json/schema/prefix-items
        (list (std/json/schema/types/string))
        (list (std/json/schema/types/integer)))
      (std/json/schema/items (std/json/schema/types/boolean)))
=> (("type" "array") ("prefixItems" ((("type" "string")) (("type" "integer")))) ("items" (("type" "boolean"))))
```

Use `reject-items` to reject items after those described by `prefix-items`.
Without `prefix-items`, it rejects every item.

```rbel code=json-schema-reject-items
(set json/schema/reject-items (fn () (list "items" 'false)))
(export json/schema/reject-items)
```

This schema allows a string followed by an integer and rejects any third
item. Shorter arrays are still allowed.

```rbel example=json-schema-reject-items
(list (std/json/schema/types/array)
      (std/json/schema/prefix-items
        (list (std/json/schema/types/string))
        (list (std/json/schema/types/integer)))
      (std/json/schema/reject-items))
=> (("type" "array") ("prefixItems" ((("type" "string")) (("type" "integer")))) ("items" false))
```

### Objects and properties

An object type entry describes a JSON object. Properties pair names with
schemas for their values.

```rbel code=json-schema-properties
(set json/schema/types/object (fn () (std/json/schema/type "object")))

(set json/schema/property
  (fn (name . entries)
    (list name (std/json/schema/schema-value entries))))

(set json/schema/reject-property (fn (name) (list name 'false)))

(set json/schema/properties (fn properties (list "properties" properties)))
(export json/schema/types/object)
(export json/schema/property)
(export json/schema/reject-property)
(export json/schema/properties)
```

Properties are optional unless marked as required; other properties are
allowed unless constrained separately.

```rbel example=json-schema-properties
(list
  (std/json/schema/types/object)
  (std/json/schema/properties
    (std/json/schema/property "name"
      (std/json/schema/types/string))
    (std/json/schema/property "active"
      (std/json/schema/types/boolean))))
=> (("type" "object") ("properties" (("name" (("type" "string"))) ("active" (("type" "boolean"))))))
```

For example, `any-value` allows any item or property value, while rejection helpers
produce false schemas. The false value also works in a list of schemas, such
as `prefix-items`, `all-of`, `any-of`, or `one-of`.

```rbel example=json-schema-boolean-positions
(list (std/json/schema/items std/json/schema/any-value)
      (std/json/schema/contains std/json/schema/any-value)
      (std/json/schema/property "anything" std/json/schema/any-value)
      (std/json/schema/reject-property "forbidden")
      (std/json/schema/prefix-items std/json/schema/any-value 'false)
      (std/json/schema/if std/json/schema/any-value)
      (std/json/schema/reject-else))
=> (("items" t) ("contains" t) ("anything" t) ("forbidden" false) ("prefixItems" (t false)) ("if" t) ("else" false))
```

## Constrain values

JSON Schema lets us also describe constraints for values... which means we can validate things before they enter or leave our system.

Use `enum` to restrict a value to one of a list of choices, and `const` to
require one specific value. Here, if present, a status must be either `"open"`
or `"closed"`, and the version must be `1`.

```rbel code=json-schema-enum-const
(set json/schema/enum (fn values (list "enum" values)))

(set json/schema/const (fn (value) (list "const" value)))
(export json/schema/enum)
(export json/schema/const)
```

```rbel example=json-schema-enum-const
(list (std/json/schema/types/object)
      (std/json/schema/properties
        (std/json/schema/property "status"
          (std/json/schema/enum "open" "closed"))
        (std/json/schema/property "version"
          (std/json/schema/const 1))))
=> (("type" "object") ("properties" (("status" (("enum" ("open" "closed")))) ("version" (("const" 1))))))
```

Symbols can distinguish JSON false and null in an enum, even though both may
become `nil` when JSON is read into RBel.

```rbel example=json-schema-enum-symbols
(list (std/json/schema/enum 'false 'null))
=> (("enum" (false null)))
```

The representation of arrays and objects as literal values still needs to be
settled.

### Numbers

Minimum and maximum include their endpoints.

```rbel code=json-schema-number-bounds
(set json/schema/minimum (fn (value) (list "minimum" value)))

(set json/schema/maximum (fn (value) (list "maximum" value)))
(export json/schema/minimum)
(export json/schema/maximum)
```

```rbel example=json-schema-number-bounds
(list (std/json/schema/types/integer)
      (std/json/schema/minimum 0)
      (std/json/schema/maximum 120))
=> (("type" "integer") ("minimum" 0) ("maximum" 120))
```

A property can contain more than one description of its value:

```rbel example=json-schema-property-constraints
(std/json/schema/property "age"
  (std/json/schema/types/integer)
  (std/json/schema/minimum 0))
=> ("age" (("type" "integer") ("minimum" 0)))
```

Exclusive bounds exclude their endpoints.

```rbel code=json-schema-exclusive-bounds
(set json/schema/exclusive-minimum (fn (value) (list "exclusiveMinimum" value)))

(set json/schema/exclusive-maximum (fn (value) (list "exclusiveMaximum" value)))
(export json/schema/exclusive-minimum)
(export json/schema/exclusive-maximum)
```

```rbel example=json-schema-exclusive-bounds
(list (std/json/schema/types/number)
      (std/json/schema/exclusive-minimum 0)
      (std/json/schema/exclusive-maximum 10))
=> (("type" "number") ("exclusiveMinimum" 0) ("exclusiveMaximum" 10))
```

`multipleOf` requires a number to be a multiple of a positive number.

```rbel code=json-schema-multiple-of
(set json/schema/multiple-of (fn (value) (list "multipleOf" value)))
(export json/schema/multiple-of)
```

```rbel example=json-schema-multiple-of
(list (std/json/schema/types/integer)
      (std/json/schema/multiple-of 5))
=> (("type" "integer") ("multipleOf" 5))
```

### Strings

Length bounds describe the fewest and most characters allowed in a string.
The bounds are nonnegative integers and include their endpoints.

```rbel code=json-schema-string-length
(set json/schema/min-length (fn (value) (list "minLength" value)))

(set json/schema/max-length (fn (value) (list "maxLength" value)))
(export json/schema/min-length)
(export json/schema/max-length)
```

```rbel example=json-schema-string-length
(list (std/json/schema/types/string)
      (std/json/schema/min-length 1)
      (std/json/schema/max-length 80))
=> (("type" "string") ("minLength" 1) ("maxLength" 80))
```

A pattern describes text to match using a regular expression. The pattern can
match anywhere in the string; use `^` and `$` to anchor it when needed.

```rbel code=json-schema-pattern
(set json/schema/pattern (fn (expression) (list "pattern" expression)))
(export json/schema/pattern)
```

```rbel example=json-schema-pattern
(std/json/schema/property "code"
  (std/json/schema/types/string)
  (std/json/schema/pattern "^[A-Z]+$"))
=> ("code" (("type" "string") ("pattern" "^[A-Z]+$")))
```

### Arrays

Use `contains` to describe items an array must contain. By default, at least
one item must match the schema.

```rbel code=json-schema-contains
(set json/schema/contains
  (fn entries
    (list "contains" (std/json/schema/schema-value entries))))

(set json/schema/reject-contains (fn () (list "contains" 'false)))
(export json/schema/contains)
(export json/schema/reject-contains)
```

```rbel example=json-schema-contains
(list (std/json/schema/types/array)
      (std/json/schema/contains (std/json/schema/types/string)))
=> (("type" "array") ("contains" (("type" "string"))))
```

Use `min-contains` and `max-contains` with `contains` to set the minimum and
maximum number of matching items. The bounds are nonnegative integers;
`min-contains` can be zero. Without `contains`, these bounds have no effect.

```rbel code=json-schema-contains-count
(set json/schema/min-contains (fn (value) (list "minContains" value)))

(set json/schema/max-contains (fn (value) (list "maxContains" value)))
(export json/schema/min-contains)
(export json/schema/max-contains)
```

```rbel example=json-schema-contains-count
(list (std/json/schema/types/array)
      (std/json/schema/contains (std/json/schema/types/string))
      (std/json/schema/min-contains 2)
      (std/json/schema/max-contains 3))
=> (("type" "array") ("contains" (("type" "string"))) ("minContains" 2) ("maxContains" 3))
```

Item count bounds describe the fewest and most items allowed in an array.
The bounds are nonnegative integers and include their endpoints.

```rbel code=json-schema-array-length
(set json/schema/min-items (fn (value) (list "minItems" value)))

(set json/schema/max-items (fn (value) (list "maxItems" value)))
(export json/schema/min-items)
(export json/schema/max-items)
```

```rbel example=json-schema-array-length
(list (std/json/schema/types/array)
      (std/json/schema/items (std/json/schema/types/string))
      (std/json/schema/min-items 1)
      (std/json/schema/max-items 3))
=> (("type" "array") ("items" (("type" "string"))) ("minItems" 1) ("maxItems" 3))
```

Unique items requires every item in an array to be different. Omitting this
entry leaves duplicates allowed.

```rbel code=json-schema-unique-items
(set json/schema/unique-items (fn () (list "uniqueItems" t)))
(export json/schema/unique-items)
```

```rbel example=json-schema-unique-items
(list (std/json/schema/types/array)
      (std/json/schema/unique-items))
=> (("type" "array") ("uniqueItems" t))
```

### Objects

Use `property-names` to apply a schema to every property name in an object.
For example, this requires each name to contain only lowercase letters:

```rbel code=json-schema-property-names
(set json/schema/property-names
  (fn entries
    (list "propertyNames" (std/json/schema/schema-value entries))))

(set json/schema/reject-property-names (fn () (list "propertyNames" 'false)))
(export json/schema/property-names)
(export json/schema/reject-property-names)
```

```rbel example=json-schema-property-names
(list (std/json/schema/types/object)
      (std/json/schema/property-names
        (std/json/schema/pattern "^[a-z]+$")))
=> (("type" "object") ("propertyNames" (("pattern" "^[a-z]+$"))))
```

Use `pattern-properties` to describe properties whose names match a regular
expression. A name can match anywhere in the string; use anchors when needed.
Each matching property must satisfy its pattern's schema.

```rbel code=json-schema-pattern-properties
(set json/schema/pattern-properties (fn properties (list "patternProperties" properties)))
(export json/schema/pattern-properties)
```

Here, property names beginning with `S_` must have string values. If a name
matches multiple patterns, its value must satisfy all of their schemas.

```rbel example=json-schema-pattern-properties
(list (std/json/schema/types/object)
      (std/json/schema/pattern-properties
        (std/json/schema/property "^S_" (std/json/schema/types/string))))
=> (("type" "object") ("patternProperties" (("^S_" (("type" "string"))))))
```

Use `additional-properties` to describe values of properties not matched by
`properties` or `patternProperties`. Use `reject-additional-properties` to reject unmatched properties; it represents JSON Schema's `{"additionalProperties": false}` using the symbol `false`.

```rbel code=json-schema-additional-properties
(set json/schema/additional-properties
  (fn entries
    (list "additionalProperties" (std/json/schema/schema-value entries))))

(set json/schema/reject-additional-properties
  (fn ()
    (list "additionalProperties" 'false)))
(export json/schema/additional-properties)
(export json/schema/reject-additional-properties)
```

```rbel example=json-schema-additional-properties
(list (std/json/schema/types/object)
      (std/json/schema/additional-properties (std/json/schema/types/string)))
=> (("type" "object") ("additionalProperties" (("type" "string"))))
```

```rbel example=json-schema-reject-additional-properties
(list (std/json/schema/types/object)
      (std/json/schema/properties
        (std/json/schema/property "name" (std/json/schema/types/string)))
      (std/json/schema/reject-additional-properties))
=> (("type" "object") ("properties" (("name" (("type" "string"))))) ("additionalProperties" false))
```

Patterns can be combined with `reject-additional-properties` to reject names
that match neither a named property nor a pattern.

```rbel example=json-schema-pattern-reject-additional
(list (std/json/schema/types/object)
      (std/json/schema/pattern-properties
        (std/json/schema/property "^S_" (std/json/schema/types/string)))
      (std/json/schema/reject-additional-properties))
=> (("type" "object") ("patternProperties" (("^S_" (("type" "string"))))) ("additionalProperties" false))
```

Use `required` to specify which properties an object must have.

```rbel code=json-schema-required
(set json/schema/required (fn names (list "required" names)))
(export json/schema/required)
```

```rbel example=json-schema-required
(list (std/json/schema/types/object)
      (std/json/schema/properties
        (std/json/schema/property "name" (std/json/schema/types/string)))
      (std/json/schema/required "name"))
=> (("type" "object") ("properties" (("name" (("type" "string"))))) ("required" ("name")))
```

Use `dependent-required` to require properties when another property is
present. Each dependency names a property and the properties it requires.

```rbel code=json-schema-dependent-required
(set json/schema/dependency (fn (name . required-names) (list name required-names)))

(set json/schema/dependent-required
  (fn dependencies
    (list "dependentRequired" dependencies)))
(export json/schema/dependency)
(export json/schema/dependent-required)
```

An object with `credit_card` must also have `billing_address`. The reverse is
not required unless a separate dependency says so.

```rbel example=json-schema-dependent-required
(list (std/json/schema/types/object)
      (std/json/schema/dependent-required
        (std/json/schema/dependency "credit_card" "billing_address")))
=> (("type" "object") ("dependentRequired" (("credit_card" ("billing_address")))))
```

Use `dependent-schemas` to apply a schema to the whole object when a property
is present. Each dependent schema names the property that triggers it.

```rbel code=json-schema-dependent-schemas
(set json/schema/dependent-schema
  (fn (name . entries)
    (list name (std/json/schema/schema-value entries))))

(set json/schema/reject-dependent-schema (fn (name) (list name 'false)))

(set json/schema/dependent-schemas (fn schemas (list "dependentSchemas" schemas)))
(export json/schema/dependent-schema)
(export json/schema/reject-dependent-schema)
(export json/schema/dependent-schemas)
```

When `credit_card` is present, the object must have a `billing_address` with a
string value.

```rbel example=json-schema-dependent-schemas
(list (std/json/schema/types/object)
      (std/json/schema/dependent-schemas
        (std/json/schema/dependent-schema "credit_card"
          (std/json/schema/properties
            (std/json/schema/property "billing_address"
              (std/json/schema/types/string)))
          (std/json/schema/required "billing_address"))))
=> (("type" "object") ("dependentSchemas" (("credit_card" (("properties" (("billing_address" (("type" "string"))))) ("required" ("billing_address")))))))
```

Property count bounds describe the fewest and most properties allowed in an
object. The bounds are nonnegative integers and include their endpoints.

```rbel code=json-schema-property-count
(set json/schema/min-properties (fn (value) (list "minProperties" value)))

(set json/schema/max-properties (fn (value) (list "maxProperties" value)))
(export json/schema/min-properties)
(export json/schema/max-properties)
```

```rbel example=json-schema-property-count
(list (std/json/schema/types/object)
      (std/json/schema/min-properties 1)
      (std/json/schema/max-properties 5))
=> (("type" "object") ("minProperties" 1) ("maxProperties" 5))
```

## Combine schemas

Use `all-of` when a value must match every schema in a list. This example
describes an integer from 0 through 120.

```rbel code=json-schema-all-of
(set json/schema/all-of (fn schemas (list "allOf" schemas)))
(export json/schema/all-of)
```

```rbel example=json-schema-all-of
(list (std/json/schema/all-of
        (list (std/json/schema/types/integer))
        (list (std/json/schema/minimum 0) (std/json/schema/maximum 120))))
=> (("allOf" ((("type" "integer")) (("minimum" 0) ("maximum" 120)))))
```

Use `any-of` when a value must match at least one schema. This example accepts
a string or an integer.

```rbel code=json-schema-any-of
(set json/schema/any-of (fn schemas (list "anyOf" schemas)))
(export json/schema/any-of)
```

```rbel example=json-schema-any-of
(list (std/json/schema/any-of
        (list (std/json/schema/types/string))
        (list (std/json/schema/types/integer))))
=> (("anyOf" ((("type" "string")) (("type" "integer")))))
```

Use `one-of` when a value must match exactly one schema. Here, an integer
matches both schemas and is rejected; a number with a fractional part matches
only the number schema.

```rbel code=json-schema-one-of
(set json/schema/one-of (fn schemas (list "oneOf" schemas)))
(export json/schema/one-of)
```

```rbel example=json-schema-one-of
(list (std/json/schema/one-of
        (list (std/json/schema/types/number))
        (list (std/json/schema/types/integer))))
=> (("oneOf" ((("type" "number")) (("type" "integer")))))
```

Use `not` to reject values that match a schema.

```rbel code=json-schema-not
(set json/schema/not (fn entries (list "not" (std/json/schema/schema-value entries))))
(export json/schema/not)
```

This example accepts any JSON value except a string.

```rbel example=json-schema-not
(list (std/json/schema/not (std/json/schema/types/string)))
=> (("not" (("type" "string"))))
```

A false schema rejects every value, so `not` of false accepts every value, just like `std/json/schema/any-value`. Don't use this, but we do support it.

```rbel example=json-schema-not-false
(std/json/schema/not 'false)
=> ("not" false)
```

## Conditional schemas

Use `if`, `then`, and `else` to apply different schemas depending on whether
the value matches a condition. When the condition matches, `then` applies;
otherwise, `else` applies. Either branch may be omitted. Without `if`, the
branches have no effect.

```rbel code=json-schema-conditional
(set json/schema/if (fn entries (list "if" (std/json/schema/schema-value entries))))

(set json/schema/reject-if (fn () (list "if" 'false)))

(set json/schema/then (fn entries (list "then" (std/json/schema/schema-value entries))))

(set json/schema/reject-then (fn () (list "then" 'false)))

(set json/schema/else (fn entries (list "else" (std/json/schema/schema-value entries))))

(set json/schema/reject-else (fn () (list "else" 'false)))
(export json/schema/if)
(export json/schema/reject-if)
(export json/schema/then)
(export json/schema/reject-then)
(export json/schema/else)
(export json/schema/reject-else)
```

This schema requires `billing_address` when `credit_card` is present, and
`payment_method` otherwise.

```rbel example=json-schema-conditional
(list (std/json/schema/types/object)
      (std/json/schema/if (std/json/schema/required "credit_card"))
      (std/json/schema/then (std/json/schema/required "billing_address"))
      (std/json/schema/else (std/json/schema/required "payment_method")))
=> (("type" "object") ("if" (("required" ("credit_card")))) ("then" (("required" ("billing_address")))) ("else" (("required" ("payment_method")))))
```

## References and reuse

Use `definitions` to give schemas names, and `ref` to refer to a schema by
URI reference. A local reference beginning with `#` points within the current
schema resource.

```rbel code=json-schema-definitions
(set json/schema/definition
  (fn (name . entries)
    (list name (std/json/schema/schema-value entries))))

(set json/schema/reject-definition (fn (name) (list name 'false)))

(set json/schema/definitions (fn definitions (list "$defs" definitions)))

(set json/schema/ref (fn (reference) (list "$ref" reference)))
(export json/schema/definition)
(export json/schema/reject-definition)
(export json/schema/definitions)
(export json/schema/ref)
```

This schema defines an address once and uses it for both billing and shipping.

```rbel example=json-schema-definitions
(list (std/json/schema/types/object)
      (std/json/schema/definitions
        (std/json/schema/definition "address"
          (std/json/schema/types/object)
          (std/json/schema/properties
            (std/json/schema/property "street" (std/json/schema/types/string)))
          (std/json/schema/required "street")))
      (std/json/schema/properties
        (std/json/schema/property "billing_address"
          (std/json/schema/ref "#/$defs/address"))
        (std/json/schema/property "shipping_address"
          (std/json/schema/ref "#/$defs/address"))))
=> (("type" "object") ("$defs" (("address" (("type" "object") ("properties" (("street" (("type" "string"))))) ("required" ("street")))))) ("properties" (("billing_address" (("$ref" "#/$defs/address"))) ("shipping_address" (("$ref" "#/$defs/address"))))))
```

Use `id` to identify a schema resource and set the base URI for references
within it. Use `anchor` to name a location within that resource.

```rbel code=json-schema-identifiers
(set json/schema/id (fn (uri) (list "$id" uri)))

(set json/schema/anchor (fn (name) (list "$anchor" name)))
(export json/schema/id)
(export json/schema/anchor)
```

This schema names an address definition `address`. Its `shipping_address`
property refers to that definition using the `#address` anchor.

```rbel example=json-schema-identifiers
(list (std/json/schema/id "https://example.com/order")
      (std/json/schema/types/object)
      (std/json/schema/definitions
        (std/json/schema/definition "address"
          (std/json/schema/anchor "address")
          (std/json/schema/types/string)))
      (std/json/schema/properties
        (std/json/schema/property "shipping_address"
          (std/json/schema/ref "#address"))))
=> (("$id" "https://example.com/order") ("type" "object") ("$defs" (("address" (("$anchor" "address") ("type" "string"))))) ("properties" (("shipping_address" (("$ref" "#address"))))))
```

## Annotations and formats

Use `title` and `description` to explain a schema to people and tools. These
annotations do not change which values are valid.

```rbel code=json-schema-title-description
(set json/schema/title (fn (text) (list "title" text)))

(set json/schema/description (fn (text) (list "description" text)))
(export json/schema/title)
(export json/schema/description)
```

This property describes a street address and provides a label and guidance.

```rbel example=json-schema-title-description
(std/json/schema/property "street"
  (std/json/schema/types/string)
  (std/json/schema/title "Street address")
  (std/json/schema/description "Enter the street name and number."))
=> ("street" (("type" "string") ("title" "Street address") ("description" "Enter the street name and number.")))
```

Use `default` to suggest a value and `examples` to provide illustrative
values. These annotations do not fill in missing values or affect validation.

```rbel code=json-schema-default-examples
(set json/schema/default (fn (value) (list "default" value)))

(set json/schema/examples (fn values (list "examples" values)))
(export json/schema/default)
(export json/schema/examples)
```

This property suggests a default color and gives two examples.

```rbel example=json-schema-default-examples
(std/json/schema/property "color"
  (std/json/schema/types/string)
  (std/json/schema/default "blue")
  (std/json/schema/examples "blue" "green"))
=> ("color" (("type" "string") ("default" "blue") ("examples" ("blue" "green"))))
```

Use `read-only` for values managed by the source, `write-only` for values
intended to be sent to the source, and `deprecated` for values whose use is
discouraged. These annotations do not change validation on their own.

```rbel code=json-schema-usage-annotations
(set json/schema/read-only (fn () (list "readOnly" t)))

(set json/schema/write-only (fn () (list "writeOnly" t)))

(set json/schema/deprecated (fn () (list "deprecated" t)))
(export json/schema/read-only)
(export json/schema/write-only)
(export json/schema/deprecated)
```

This object describes a server-managed ID, a write-only password, and a
deprecated nickname.

```rbel example=json-schema-usage-annotations
(list (std/json/schema/types/object)
      (std/json/schema/properties
        (std/json/schema/property "id"
          (std/json/schema/types/string) (std/json/schema/read-only))
        (std/json/schema/property "password"
          (std/json/schema/types/string) (std/json/schema/write-only))
        (std/json/schema/property "nickname"
          (std/json/schema/types/string) (std/json/schema/deprecated))))
=> (("type" "object") ("properties" (("id" (("type" "string") ("readOnly" t))) ("password" (("type" "string") ("writeOnly" t))) ("nickname" (("type" "string") ("deprecated" t))))))
```

Use `format` to describe the expected form of a value, such as an email
address. In JSON Schema 2020-12, format is normally an annotation; whether a
validator rejects a malformed value depends on its vocabulary and settings.

```rbel code=json-schema-format
(set json/schema/format (fn (name) (list "format" name)))
(export json/schema/format)
```

This property describes an email address.

```rbel example=json-schema-format
(std/json/schema/property "email"
  (std/json/schema/types/string)
  (std/json/schema/format "email"))
=> ("email" (("type" "string") ("format" "email")))
```

## Schema versions and vocabularies

Use `version` to declare that a schema resource uses the JSON Schema
2020-12 dialect targeted by RBel. The `$schema` URI identifies the dialect and its meta-schema.

```rbel code=json-schema-draft-2020-12
(set json/schema/version
  (fn ()
    (list "$schema" "https://json-schema.org/draft/2020-12/schema")))
(export json/schema/version)
```

This schema declares the dialect and describes a string.

```rbel example=json-schema-draft-2020-12
(list (std/json/schema/version)
      (std/json/schema/types/string))
=> (("$schema" "https://json-schema.org/draft/2020-12/schema") ("type" "string"))
```

## Validate values
