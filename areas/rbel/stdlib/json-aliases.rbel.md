# JSON at a host boundary

Use `json/encode` when another system needs JSON text. Pass a schema
so the host can tell an empty string from an empty array. When reading
text, the JSON already says which it is. An optional schema checks that
the caller received the expected kind of value.

```rbel code
(namespace nil)
(define-function json/encode (value schema)
  (rbel/capability "json/encode" (list value schema)))

(define-function json/decode (text (o schema))
  (rbel/capability "json/decode" (list text schema)))
```

## Hosts without a native codec

A host can install the RBel implementations once at startup. A failed
native call never triggers a second attempt with a different parser.

```rbel code
(define-function slow-json/decode (text (o schema))
  (std/json/decode text schema))

(define-function slow-json/encode (value schema)
  (std/json/encode value schema))

(define-function slow-json/install ()
  (set json/encode slow-json/encode
       json/decode slow-json/decode))
```

## Shared schema vocabulary

Both codecs and HTTP consume the same [schema records](json/schema.rbel.md).
Keep the original constructor names available to existing documents.

```rbel code
(set json/schema/any-value std/json/schema/any-value)
(set json/schema/schema-value std/json/schema/schema-value)
(set json/schema/type std/json/schema/type)
(set json/schema/types/boolean std/json/schema/types/boolean)
(set json/schema/types/string std/json/schema/types/string)
(set json/schema/types/number std/json/schema/types/number)
(set json/schema/types/integer std/json/schema/types/integer)
(set json/schema/types/null std/json/schema/types/null)
(set json/schema/types/array std/json/schema/types/array)
(set json/schema/items std/json/schema/items)
(set json/schema/prefix-items std/json/schema/prefix-items)
(set json/schema/reject-items std/json/schema/reject-items)
(set json/schema/types/object std/json/schema/types/object)
(set json/schema/property std/json/schema/property)
(set json/schema/reject-property std/json/schema/reject-property)
(set json/schema/properties std/json/schema/properties)
(set json/schema/enum std/json/schema/enum)
(set json/schema/const std/json/schema/const)
(set json/schema/minimum std/json/schema/minimum)
(set json/schema/maximum std/json/schema/maximum)
(set json/schema/exclusive-minimum std/json/schema/exclusive-minimum)
(set json/schema/exclusive-maximum std/json/schema/exclusive-maximum)
(set json/schema/multiple-of std/json/schema/multiple-of)
(set json/schema/min-length std/json/schema/min-length)
(set json/schema/max-length std/json/schema/max-length)
(set json/schema/pattern std/json/schema/pattern)
(set json/schema/contains std/json/schema/contains)
(set json/schema/reject-contains std/json/schema/reject-contains)
(set json/schema/min-contains std/json/schema/min-contains)
(set json/schema/max-contains std/json/schema/max-contains)
(set json/schema/min-items std/json/schema/min-items)
(set json/schema/max-items std/json/schema/max-items)
(set json/schema/unique-items std/json/schema/unique-items)
(set json/schema/property-names std/json/schema/property-names)
(set json/schema/reject-property-names std/json/schema/reject-property-names)
(set json/schema/pattern-properties std/json/schema/pattern-properties)
(set json/schema/additional-properties std/json/schema/additional-properties)
(set json/schema/reject-additional-properties std/json/schema/reject-additional-properties)
(set json/schema/required std/json/schema/required)
(set json/schema/dependency std/json/schema/dependency)
(set json/schema/dependent-required std/json/schema/dependent-required)
(set json/schema/dependent-schema std/json/schema/dependent-schema)
(set json/schema/reject-dependent-schema std/json/schema/reject-dependent-schema)
(set json/schema/dependent-schemas std/json/schema/dependent-schemas)
(set json/schema/min-properties std/json/schema/min-properties)
(set json/schema/max-properties std/json/schema/max-properties)
(set json/schema/all-of std/json/schema/all-of)
(set json/schema/any-of std/json/schema/any-of)
(set json/schema/one-of std/json/schema/one-of)
(set json/schema/not std/json/schema/not)
(set json/schema/if std/json/schema/if)
(set json/schema/reject-if std/json/schema/reject-if)
(set json/schema/then std/json/schema/then)
(set json/schema/reject-then std/json/schema/reject-then)
(set json/schema/else std/json/schema/else)
(set json/schema/reject-else std/json/schema/reject-else)
(set json/schema/definition std/json/schema/definition)
(set json/schema/reject-definition std/json/schema/reject-definition)
(set json/schema/definitions std/json/schema/definitions)
(set json/schema/ref std/json/schema/ref)
(set json/schema/id std/json/schema/id)
(set json/schema/anchor std/json/schema/anchor)
(set json/schema/title std/json/schema/title)
(set json/schema/description std/json/schema/description)
(set json/schema/default std/json/schema/default)
(set json/schema/examples std/json/schema/examples)
(set json/schema/read-only std/json/schema/read-only)
(set json/schema/write-only std/json/schema/write-only)
(set json/schema/deprecated std/json/schema/deprecated)
(set json/schema/format std/json/schema/format)
(set json/schema/version std/json/schema/version)
(set json/schema/decode std/json/schema/decode)
```
