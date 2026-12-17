# JSON Schema in RBel

[[JSON]] is a somewhat compact representation of data that is the standard way computers exchange rich data on the internet. In RBel, we use JSON to interchange with other computers, but internally, we represent data however the program prefers. JSON Schema gives us the opportunity to define how data enters and leaves our system as JSON, without having to support most JSON types internally.

Our principles for JSON Schema in RBel are:

1. Use `std/json/schema` constructors to readably create compatible JSON Schema.
2. Follow the current [JSON Schema](https://json-schema.org/) standard, which we use as draft 2020-12,  as faithfully as possible.

## General constructs

A schema describes what a JSON value can contain. It can specify things like
the type of value or the properties of an object. Put these descriptions in a
list to make a schema.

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

(def json/schema/schema-value (entries)
  (if (and (not (bel/cdr entries))
           (or (bel/id (bel/car entries) t)
               (bel/id (bel/car entries) 'false)))
      (bel/car entries)
      entries))
(export json/schema/any-value)
(export json/schema/schema-value)
```

The type helper creates a type entry.

```rbel code=json-schema-type
(def json/schema/type (name)
  (list "type" name))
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
(def json/schema/types/boolean ()
  (std/json/schema/type "boolean"))
(export json/schema/types/boolean)
```

```rbel example=json-schema-boolean
(list (std/json/schema/types/boolean))
=> (("type" "boolean"))
```

A string is JSON text.

```rbel code=json-schema-string
(def json/schema/types/string ()
  (std/json/schema/type "string"))
(export json/schema/types/string)
```

```rbel example=json-schema-string
(list (std/json/schema/types/string))
=> (("type" "string"))
```

A number can include a fractional part.

```rbel code=json-schema-number
(def json/schema/types/number ()
  (std/json/schema/type "number"))
(export json/schema/types/number)
```

```rbel example=json-schema-number
(list (std/json/schema/types/number))
=> (("type" "number"))
```

An integer is a number with no fractional part.

```rbel code=json-schema-integer
(def json/schema/types/integer ()
  (std/json/schema/type "integer"))
(export json/schema/types/integer)
```

```rbel example=json-schema-integer
(list (std/json/schema/types/integer))
=> (("type" "integer"))
```

Null describes the JSON value null.

```rbel code=json-schema-null
(def json/schema/types/null ()
  (std/json/schema/type "null"))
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
(def json/schema/types/array ()
  (std/json/schema/type "array"))

(def json/schema/items entries
  (list "items" (std/json/schema/schema-value entries)))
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
(def json/schema/prefix-items schemas
  (list "prefixItems" schemas))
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
(def json/schema/reject-items ()
  (list "items" 'false))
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
(def json/schema/types/object ()
  (std/json/schema/type "object"))

(def json/schema/property (name . entries)
  (list name (std/json/schema/schema-value entries)))

(def json/schema/reject-property (name)
  (list name 'false))

(def json/schema/properties properties
  (list "properties" properties))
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
(def json/schema/enum values
  (list "enum" values))

(def json/schema/const (value)
  (list "const" value))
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
(def json/schema/minimum (value)
  (list "minimum" value))

(def json/schema/maximum (value)
  (list "maximum" value))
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
(def json/schema/exclusive-minimum (value)
  (list "exclusiveMinimum" value))

(def json/schema/exclusive-maximum (value)
  (list "exclusiveMaximum" value))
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
(def json/schema/multiple-of (value)
  (list "multipleOf" value))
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
(def json/schema/min-length (value)
  (list "minLength" value))

(def json/schema/max-length (value)
  (list "maxLength" value))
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
(def json/schema/pattern (expression)
  (list "pattern" expression))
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
(def json/schema/contains entries
  (list "contains" (std/json/schema/schema-value entries)))

(def json/schema/reject-contains ()
  (list "contains" 'false))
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
(def json/schema/min-contains (value)
  (list "minContains" value))

(def json/schema/max-contains (value)
  (list "maxContains" value))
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
(def json/schema/min-items (value)
  (list "minItems" value))

(def json/schema/max-items (value)
  (list "maxItems" value))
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
(def json/schema/unique-items ()
  (list "uniqueItems" t))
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
(def json/schema/property-names entries
  (list "propertyNames" (std/json/schema/schema-value entries)))

(def json/schema/reject-property-names ()
  (list "propertyNames" 'false))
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
(def json/schema/pattern-properties properties
  (list "patternProperties" properties))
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
(def json/schema/additional-properties entries
  (list "additionalProperties" (std/json/schema/schema-value entries)))

(def json/schema/reject-additional-properties ()
  (list "additionalProperties" 'false))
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
(def json/schema/required names
  (list "required" names))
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
(def json/schema/dependency (name . required-names)
  (list name required-names))

(def json/schema/dependent-required dependencies
  (list "dependentRequired" dependencies))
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
(def json/schema/dependent-schema (name . entries)
  (list name (std/json/schema/schema-value entries)))

(def json/schema/reject-dependent-schema (name)
  (list name 'false))

(def json/schema/dependent-schemas schemas
  (list "dependentSchemas" schemas))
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
(def json/schema/min-properties (value)
  (list "minProperties" value))

(def json/schema/max-properties (value)
  (list "maxProperties" value))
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
(def json/schema/all-of schemas
  (list "allOf" schemas))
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
(def json/schema/any-of schemas
  (list "anyOf" schemas))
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
(def json/schema/one-of schemas
  (list "oneOf" schemas))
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
(def json/schema/not entries
  (list "not" (std/json/schema/schema-value entries)))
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
(def json/schema/if entries
  (list "if" (std/json/schema/schema-value entries)))

(def json/schema/reject-if ()
  (list "if" 'false))

(def json/schema/then entries
  (list "then" (std/json/schema/schema-value entries)))

(def json/schema/reject-then ()
  (list "then" 'false))

(def json/schema/else entries
  (list "else" (std/json/schema/schema-value entries)))

(def json/schema/reject-else ()
  (list "else" 'false))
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
(def json/schema/definition (name . entries)
  (list name (std/json/schema/schema-value entries)))

(def json/schema/reject-definition (name)
  (list name 'false))

(def json/schema/definitions definitions
  (list "$defs" definitions))

(def json/schema/ref (reference)
  (list "$ref" reference))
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
(def json/schema/id (uri)
  (list "$id" uri))

(def json/schema/anchor (name)
  (list "$anchor" name))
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
(def json/schema/title (text)
  (list "title" text))

(def json/schema/description (text)
  (list "description" text))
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
(def json/schema/default (value)
  (list "default" value))

(def json/schema/examples values
  (list "examples" values))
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
(def json/schema/read-only ()
  (list "readOnly" t))

(def json/schema/write-only ()
  (list "writeOnly" t))

(def json/schema/deprecated ()
  (list "deprecated" t))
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
(def json/schema/format (name)
  (list "format" name))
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
(def json/schema/version ()
  (list "$schema" "https://json-schema.org/draft/2020-12/schema"))
(export json/schema/version)
```

This schema declares the dialect and describes a string.

```rbel example=json-schema-draft-2020-12
(list (std/json/schema/version)
      (std/json/schema/types/string))
=> (("$schema" "https://json-schema.org/draft/2020-12/schema") ("type" "string"))
```

## Validate values
