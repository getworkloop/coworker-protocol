# Small JSON decoding benchmarks with `slow-json/decode`

These warm cases measure small values with and without schemas. Inputs, schemas,
and library loading are prepared outside the timer; each complete result is
checked before timing. Each case targets below 1 ms, reported in microseconds.

```rbel code
(require "benchmark-fixtures/json-decode-micro.rbel.md")
```

```rbel id=json-decode-empty-object example calls=100
(slow-json/decode bench/empty-json-object)
=> nil
```

```rbel id=json-decode-true example calls=10
(slow-json/decode bench/json-true)
=> t
```

```rbel id=json-decode-true-boolean-schema example calls=10
(slow-json/decode bench/json-true bench/json-boolean-schema)
=> t
```

```rbel id=json-decode-string-1 example calls=10
(slow-json/decode bench/json-short-string)
=> "a"
```

```rbel id=json-decode-string-8 example calls=10
(slow-json/decode bench/json-longer-string)
=> "abcdefgh"
```

```rbel id=json-decode-empty-object-schema example calls=10
(slow-json/decode bench/empty-json-object bench/json-object-schema)
=> nil
```

```rbel id=json-decode-one-field example calls=10
(slow-json/decode bench/json-one-field)
=> (("a" t))
```

```rbel id=json-decode-one-field-object-schema example calls=10
(slow-json/decode bench/json-one-field bench/json-object-schema)
=> (("a" t))
```

```rbel id=json-decode-one-field-property-schema example calls=10
(slow-json/decode bench/json-one-field bench/json-property-schema)
=> (("a" t))
```
