# Small JSON decoding benchmarks

These warm cases measure small values with and without schemas. Inputs, schemas,
and library loading are prepared outside the timer; each complete result is
checked before timing. Each case targets below 1 ms, reported in microseconds.

```rbel code=setup
(namespace nil)
(load "stdlib/json/json.rbel.md")
(set bench/empty-json-object "{}"
     bench/json-true "true"
     bench/json-short-string "\"a\""
     bench/json-longer-string "\"abcdefgh\""
     bench/json-one-field "{\"a\":true}"
     bench/json-boolean-schema (list (std/json/schema/types/boolean))
     bench/json-object-schema (list (std/json/schema/types/object))
     bench/json-property-schema
       (list (std/json/schema/types/object)
             (std/json/schema/properties
               (std/json/schema/property "a" (std/json/schema/types/boolean)))))
```

```rbel id=json-decode-empty-object example calls=100
(std/json/decode bench/empty-json-object)
=> nil
```

```rbel id=json-decode-true example calls=10
(std/json/decode bench/json-true)
=> t
```

```rbel id=json-decode-true-boolean-schema example calls=10
(std/json/decode bench/json-true bench/json-boolean-schema)
=> t
```

```rbel id=json-decode-string-1 example calls=10
(std/json/decode bench/json-short-string)
=> "a"
```

```rbel id=json-decode-string-8 example calls=10
(std/json/decode bench/json-longer-string)
=> "abcdefgh"
```

```rbel id=json-decode-empty-object-schema example calls=10
(std/json/decode bench/empty-json-object bench/json-object-schema)
=> nil
```

```rbel id=json-decode-one-field example calls=10
(std/json/decode bench/json-one-field)
=> (("a" t))
```

```rbel id=json-decode-one-field-object-schema example calls=10
(std/json/decode bench/json-one-field bench/json-object-schema)
=> (("a" t))
```

```rbel id=json-decode-one-field-property-schema example calls=10
(std/json/decode bench/json-one-field bench/json-property-schema)
=> (("a" t))
```
