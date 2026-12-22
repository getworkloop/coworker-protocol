# Small JSON decoding benchmarks

The [benchmark](../benchmark-json-decode-micro.rbel.md) loads these inputs before timing begins.

```rbel code
(namespace bench)
(set empty-json-object "{}"
     json-true "true"
     json-short-string "\"a\""
     json-longer-string "\"abcdefgh\""
     json-one-field "{\"a\":true}"
     json-boolean-schema (list (json/schema/types/boolean))
     json-object-schema (list (json/schema/types/object))
     json-property-schema
       (list (json/schema/types/object)
             (json/schema/properties
               (json/schema/property "a" (json/schema/types/boolean)))))
(export empty-json-object)
(export json-true)
(export json-short-string)
(export json-longer-string)
(export json-one-field)
(export json-boolean-schema)
(export json-object-schema)
(export json-property-schema)
```
