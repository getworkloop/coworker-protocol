# JSON decoding by shape with `slow-json/decode`

These probes extend the small JSON suite. Use the initialized standard
library and prepare each input and schema outside the timer. Compare
plain decoding with a type check, then add property checks at each
width. The last group holds the number of Boolean leaves at two.
Run with `./coworkers/bin/rbel --benchmark projects/rbel-performance/benchmarks/decode-scaling.rbel.md`
in the repository shell.

## Containers and scalars

```rbel code
(namespace nil)
(set bench/empty-object "{}"
     bench/empty-object-type (list (json/schema/types/object))
     bench/empty-array "[]"
     bench/empty-array-type (list (json/schema/types/array))
     bench/true "true"
     bench/true-type (list (json/schema/types/boolean))
     bench/false "false"
     bench/false-type (list (json/schema/types/boolean))
     bench/null "null"
     bench/null-type (list (json/schema/types/null))
     bench/zero "0"
     bench/zero-type (list (json/schema/types/integer))
     bench/one "1"
     bench/one-type (list (json/schema/types/integer))
     bench/three-digits "123"
     bench/three-digits-type (list (json/schema/types/integer)))
```

```rbel id=decode-empty-object example
(slow-json/decode bench/empty-object)
=> nil
```

```rbel id=decode-empty-object-schema example
(slow-json/decode bench/empty-object bench/empty-object-type)
=> nil
```

```rbel id=decode-empty-array example
(slow-json/decode bench/empty-array)
=> nil
```

```rbel id=decode-empty-array-schema example
(slow-json/decode bench/empty-array bench/empty-array-type)
=> nil
```

```rbel id=decode-true example
(slow-json/decode bench/true)
=> t
```

```rbel id=decode-true-schema example
(slow-json/decode bench/true bench/true-type)
=> t
```

```rbel id=decode-false example
(slow-json/decode bench/false)
=> nil
```

```rbel id=decode-false-schema example
(slow-json/decode bench/false bench/false-type)
=> nil
```

```rbel id=decode-null example
(slow-json/decode bench/null)
=> nil
```

```rbel id=decode-null-schema example
(slow-json/decode bench/null bench/null-type)
=> nil
```

```rbel id=decode-zero example
(slow-json/decode bench/zero)
=> (lit num (+ nil (t)) (+ nil (t)))
```

```rbel id=decode-zero-schema example
(slow-json/decode bench/zero bench/zero-type)
=> (lit num (+ nil (t)) (+ nil (t)))
```

```rbel id=decode-one example
(slow-json/decode bench/one)
=> (lit num (+ (t) (t)) (+ nil (t)))
```

```rbel id=decode-one-schema example
(slow-json/decode bench/one bench/one-type)
=> (lit num (+ (t) (t)) (+ nil (t)))
```

```rbel id=decode-three-digits example
(slow-json/decode bench/three-digits)
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=decode-three-digits-schema example
(slow-json/decode bench/three-digits bench/three-digits-type)
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

## Strings

```rbel code
(set bench/string-0 "\"\""
     bench/string-0-type (list (json/schema/types/string))
     bench/string-1 "\"a\""
     bench/string-1-type (list (json/schema/types/string))
     bench/string-8 "\"abcdefgh\""
     bench/string-8-type (list (json/schema/types/string))
     bench/quote "\"\\\"\""
     bench/quote-type (list (json/schema/types/string))
     bench/unicode "\"é\""
     bench/unicode-type (list (json/schema/types/string)))
```

```rbel id=decode-string-0 example
(slow-json/decode bench/string-0)
=> ""
```

```rbel id=decode-string-0-schema example
(slow-json/decode bench/string-0 bench/string-0-type)
=> ""
```

```rbel id=decode-string-1 example
(slow-json/decode bench/string-1)
=> "a"
```

```rbel id=decode-string-1-schema example
(slow-json/decode bench/string-1 bench/string-1-type)
=> "a"
```

```rbel id=decode-string-8 example
(slow-json/decode bench/string-8)
=> "abcdefgh"
```

```rbel id=decode-string-8-schema example
(slow-json/decode bench/string-8 bench/string-8-type)
=> "abcdefgh"
```

```rbel id=decode-quote example
(slow-json/decode bench/quote)
=> "\""
```

```rbel id=decode-quote-schema example
(slow-json/decode bench/quote bench/quote-type)
=> "\""
```

```rbel id=decode-unicode example
(slow-json/decode bench/unicode)
=> "é"
```

```rbel id=decode-unicode-schema example
(slow-json/decode bench/unicode bench/unicode-type)
=> "é"
```

## Object width

```rbel code
(set bench/width-1 "{\"a\":true}"
     bench/width-1-type (list (json/schema/types/object))
     bench/width-1-properties
       (list (json/schema/types/object)
         (json/schema/properties
        (json/schema/property "a" (json/schema/types/boolean))))
     bench/width-2 "{\"a\":true,\"b\":true}"
     bench/width-2-type (list (json/schema/types/object))
     bench/width-2-properties
       (list (json/schema/types/object)
         (json/schema/properties
        (json/schema/property "a" (json/schema/types/boolean))
        (json/schema/property "b" (json/schema/types/boolean))))
     bench/width-4 "{\"a\":true,\"b\":true,\"c\":true,\"d\":true}"
     bench/width-4-type (list (json/schema/types/object))
     bench/width-4-properties
       (list (json/schema/types/object)
         (json/schema/properties
        (json/schema/property "a" (json/schema/types/boolean))
        (json/schema/property "b" (json/schema/types/boolean))
        (json/schema/property "c" (json/schema/types/boolean))
        (json/schema/property "d" (json/schema/types/boolean))))
     bench/width-8 "{\"a\":true,\"b\":true,\"c\":true,\"d\":true,\"e\":true,\"f\":true,\"g\":true,\"h\":true}"
     bench/width-8-type (list (json/schema/types/object))
     bench/width-8-properties
       (list (json/schema/types/object)
         (json/schema/properties
        (json/schema/property "a" (json/schema/types/boolean))
        (json/schema/property "b" (json/schema/types/boolean))
        (json/schema/property "c" (json/schema/types/boolean))
        (json/schema/property "d" (json/schema/types/boolean))
        (json/schema/property "e" (json/schema/types/boolean))
        (json/schema/property "f" (json/schema/types/boolean))
        (json/schema/property "g" (json/schema/types/boolean))
        (json/schema/property "h" (json/schema/types/boolean)))))
```

```rbel id=decode-width-1 example
(slow-json/decode bench/width-1)
=> (("a" t))
```

```rbel id=decode-width-1-schema example
(slow-json/decode bench/width-1 bench/width-1-type)
=> (("a" t))
```

```rbel id=decode-width-1-properties example
(slow-json/decode bench/width-1 bench/width-1-properties)
=> (("a" t))
```

```rbel id=decode-width-2 example
(slow-json/decode bench/width-2)
=> (("a" t) ("b" t))
```

```rbel id=decode-width-2-schema example
(slow-json/decode bench/width-2 bench/width-2-type)
=> (("a" t) ("b" t))
```

```rbel id=decode-width-2-properties example
(slow-json/decode bench/width-2 bench/width-2-properties)
=> (("a" t) ("b" t))
```

```rbel id=decode-width-4 example
(slow-json/decode bench/width-4)
=> (("a" t) ("b" t) ("c" t) ("d" t))
```

```rbel id=decode-width-4-schema example
(slow-json/decode bench/width-4 bench/width-4-type)
=> (("a" t) ("b" t) ("c" t) ("d" t))
```

```rbel id=decode-width-4-properties example
(slow-json/decode bench/width-4 bench/width-4-properties)
=> (("a" t) ("b" t) ("c" t) ("d" t))
```

```rbel id=decode-width-8 example
(slow-json/decode bench/width-8)
=> (("a" t) ("b" t) ("c" t) ("d" t) ("e" t) ("f" t) ("g" t) ("h" t))
```

```rbel id=decode-width-8-schema example
(slow-json/decode bench/width-8 bench/width-8-type)
=> (("a" t) ("b" t) ("c" t) ("d" t) ("e" t) ("f" t) ("g" t) ("h" t))
```

```rbel id=decode-width-8-properties example
(slow-json/decode bench/width-8 bench/width-8-properties)
=> (("a" t) ("b" t) ("c" t) ("d" t) ("e" t) ("f" t) ("g" t) ("h" t))
```

## Nesting

```rbel code
(set bench/nested "{\"a\":{\"b\":true,\"c\":true}}"
     bench/nested-type (list (json/schema/types/object))
     bench/deeper "{\"a\":{\"b\":{\"c\":true,\"d\":true}}}"
     bench/deeper-type (list (json/schema/types/object))
     bench/objects "[{\"a\":true},{\"b\":true}]"
     bench/objects-type (list (json/schema/types/array)))
```

```rbel id=decode-nested example
(slow-json/decode bench/nested)
=> (("a" (("b" t) ("c" t))))
```

```rbel id=decode-nested-schema example
(slow-json/decode bench/nested bench/nested-type)
=> (("a" (("b" t) ("c" t))))
```

```rbel id=decode-deeper example
(slow-json/decode bench/deeper)
=> (("a" (("b" (("c" t) ("d" t))))))
```

```rbel id=decode-deeper-schema example
(slow-json/decode bench/deeper bench/deeper-type)
=> (("a" (("b" (("c" t) ("d" t))))))
```

```rbel id=decode-objects example
(slow-json/decode bench/objects)
=> ((("a" t)) (("b" t)))
```

```rbel id=decode-objects-schema example
(slow-json/decode bench/objects bench/objects-type)
=> ((("a" t)) (("b" t)))
```
