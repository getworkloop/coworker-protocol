# JSON decoding by shape

These probes extend the small JSON suite. Use the initialized standard
library and prepare each input and schema outside the timer. Compare
plain decoding with a type check, then add property checks at each
width. The last group holds the number of Boolean leaves at two.
Run with `./coworkers/bin/rbel --benchmark areas/performance/projects/rbel-performance/benchmarks/decode-scaling.rbel.md`
in the repository shell.

## Containers and scalars

```rbel code
(namespace nil)
(set bench/empty-object "{}"
     bench/empty-object-type (list (std/json/schema/types/object))
     bench/empty-array "[]"
     bench/empty-array-type (list (std/json/schema/types/array))
     bench/true "true"
     bench/true-type (list (std/json/schema/types/boolean))
     bench/false "false"
     bench/false-type (list (std/json/schema/types/boolean))
     bench/null "null"
     bench/null-type (list (std/json/schema/types/null))
     bench/zero "0"
     bench/zero-type (list (std/json/schema/types/integer))
     bench/one "1"
     bench/one-type (list (std/json/schema/types/integer))
     bench/three-digits "123"
     bench/three-digits-type (list (std/json/schema/types/integer)))
```

```rbel id=decode-empty-object example
(std/json/decode bench/empty-object)
=> nil
```

```rbel id=decode-empty-object-schema example
(std/json/decode bench/empty-object bench/empty-object-type)
=> nil
```

```rbel id=decode-empty-array example
(std/json/decode bench/empty-array)
=> nil
```

```rbel id=decode-empty-array-schema example
(std/json/decode bench/empty-array bench/empty-array-type)
=> nil
```

```rbel id=decode-true example
(std/json/decode bench/true)
=> t
```

```rbel id=decode-true-schema example
(std/json/decode bench/true bench/true-type)
=> t
```

```rbel id=decode-false example
(std/json/decode bench/false)
=> nil
```

```rbel id=decode-false-schema example
(std/json/decode bench/false bench/false-type)
=> nil
```

```rbel id=decode-null example
(std/json/decode bench/null)
=> nil
```

```rbel id=decode-null-schema example
(std/json/decode bench/null bench/null-type)
=> nil
```

```rbel id=decode-zero example
(std/json/decode bench/zero)
=> (lit num (+ nil (t)) (+ nil (t)))
```

```rbel id=decode-zero-schema example
(std/json/decode bench/zero bench/zero-type)
=> (lit num (+ nil (t)) (+ nil (t)))
```

```rbel id=decode-one example
(std/json/decode bench/one)
=> (lit num (+ (t) (t)) (+ nil (t)))
```

```rbel id=decode-one-schema example
(std/json/decode bench/one bench/one-type)
=> (lit num (+ (t) (t)) (+ nil (t)))
```

```rbel id=decode-three-digits example
(std/json/decode bench/three-digits)
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=decode-three-digits-schema example
(std/json/decode bench/three-digits bench/three-digits-type)
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

## Strings

```rbel code
(set bench/string-0 "\"\""
     bench/string-0-type (list (std/json/schema/types/string))
     bench/string-1 "\"a\""
     bench/string-1-type (list (std/json/schema/types/string))
     bench/string-8 "\"abcdefgh\""
     bench/string-8-type (list (std/json/schema/types/string))
     bench/quote "\"\\\"\""
     bench/quote-type (list (std/json/schema/types/string))
     bench/unicode "\"é\""
     bench/unicode-type (list (std/json/schema/types/string)))
```

```rbel id=decode-string-0 example
(std/json/decode bench/string-0)
=> ""
```

```rbel id=decode-string-0-schema example
(std/json/decode bench/string-0 bench/string-0-type)
=> ""
```

```rbel id=decode-string-1 example
(std/json/decode bench/string-1)
=> "a"
```

```rbel id=decode-string-1-schema example
(std/json/decode bench/string-1 bench/string-1-type)
=> "a"
```

```rbel id=decode-string-8 example
(std/json/decode bench/string-8)
=> "abcdefgh"
```

```rbel id=decode-string-8-schema example
(std/json/decode bench/string-8 bench/string-8-type)
=> "abcdefgh"
```

```rbel id=decode-quote example
(std/json/decode bench/quote)
=> "\""
```

```rbel id=decode-quote-schema example
(std/json/decode bench/quote bench/quote-type)
=> "\""
```

```rbel id=decode-unicode example
(std/json/decode bench/unicode)
=> "é"
```

```rbel id=decode-unicode-schema example
(std/json/decode bench/unicode bench/unicode-type)
=> "é"
```

## Object width

```rbel code
(set bench/width-1 "{\"a\":true}"
     bench/width-1-type (list (std/json/schema/types/object))
     bench/width-1-properties
       (list (std/json/schema/types/object)
         (std/json/schema/properties
        (std/json/schema/property "a" (std/json/schema/types/boolean))))
     bench/width-2 "{\"a\":true,\"b\":true}"
     bench/width-2-type (list (std/json/schema/types/object))
     bench/width-2-properties
       (list (std/json/schema/types/object)
         (std/json/schema/properties
        (std/json/schema/property "a" (std/json/schema/types/boolean))
        (std/json/schema/property "b" (std/json/schema/types/boolean))))
     bench/width-4 "{\"a\":true,\"b\":true,\"c\":true,\"d\":true}"
     bench/width-4-type (list (std/json/schema/types/object))
     bench/width-4-properties
       (list (std/json/schema/types/object)
         (std/json/schema/properties
        (std/json/schema/property "a" (std/json/schema/types/boolean))
        (std/json/schema/property "b" (std/json/schema/types/boolean))
        (std/json/schema/property "c" (std/json/schema/types/boolean))
        (std/json/schema/property "d" (std/json/schema/types/boolean))))
     bench/width-8 "{\"a\":true,\"b\":true,\"c\":true,\"d\":true,\"e\":true,\"f\":true,\"g\":true,\"h\":true}"
     bench/width-8-type (list (std/json/schema/types/object))
     bench/width-8-properties
       (list (std/json/schema/types/object)
         (std/json/schema/properties
        (std/json/schema/property "a" (std/json/schema/types/boolean))
        (std/json/schema/property "b" (std/json/schema/types/boolean))
        (std/json/schema/property "c" (std/json/schema/types/boolean))
        (std/json/schema/property "d" (std/json/schema/types/boolean))
        (std/json/schema/property "e" (std/json/schema/types/boolean))
        (std/json/schema/property "f" (std/json/schema/types/boolean))
        (std/json/schema/property "g" (std/json/schema/types/boolean))
        (std/json/schema/property "h" (std/json/schema/types/boolean)))))
```

```rbel id=decode-width-1 example
(std/json/decode bench/width-1)
=> (("a" t))
```

```rbel id=decode-width-1-schema example
(std/json/decode bench/width-1 bench/width-1-type)
=> (("a" t))
```

```rbel id=decode-width-1-properties example
(std/json/decode bench/width-1 bench/width-1-properties)
=> (("a" t))
```

```rbel id=decode-width-2 example
(std/json/decode bench/width-2)
=> (("a" t) ("b" t))
```

```rbel id=decode-width-2-schema example
(std/json/decode bench/width-2 bench/width-2-type)
=> (("a" t) ("b" t))
```

```rbel id=decode-width-2-properties example
(std/json/decode bench/width-2 bench/width-2-properties)
=> (("a" t) ("b" t))
```

```rbel id=decode-width-4 example
(std/json/decode bench/width-4)
=> (("a" t) ("b" t) ("c" t) ("d" t))
```

```rbel id=decode-width-4-schema example
(std/json/decode bench/width-4 bench/width-4-type)
=> (("a" t) ("b" t) ("c" t) ("d" t))
```

```rbel id=decode-width-4-properties example
(std/json/decode bench/width-4 bench/width-4-properties)
=> (("a" t) ("b" t) ("c" t) ("d" t))
```

```rbel id=decode-width-8 example
(std/json/decode bench/width-8)
=> (("a" t) ("b" t) ("c" t) ("d" t) ("e" t) ("f" t) ("g" t) ("h" t))
```

```rbel id=decode-width-8-schema example
(std/json/decode bench/width-8 bench/width-8-type)
=> (("a" t) ("b" t) ("c" t) ("d" t) ("e" t) ("f" t) ("g" t) ("h" t))
```

```rbel id=decode-width-8-properties example
(std/json/decode bench/width-8 bench/width-8-properties)
=> (("a" t) ("b" t) ("c" t) ("d" t) ("e" t) ("f" t) ("g" t) ("h" t))
```

## Nesting

```rbel code
(set bench/nested "{\"a\":{\"b\":true,\"c\":true}}"
     bench/nested-type (list (std/json/schema/types/object))
     bench/deeper "{\"a\":{\"b\":{\"c\":true,\"d\":true}}}"
     bench/deeper-type (list (std/json/schema/types/object))
     bench/objects "[{\"a\":true},{\"b\":true}]"
     bench/objects-type (list (std/json/schema/types/array)))
```

```rbel id=decode-nested example
(std/json/decode bench/nested)
=> (("a" (("b" t) ("c" t))))
```

```rbel id=decode-nested-schema example
(std/json/decode bench/nested bench/nested-type)
=> (("a" (("b" t) ("c" t))))
```

```rbel id=decode-deeper example
(std/json/decode bench/deeper)
=> (("a" (("b" (("c" t) ("d" t))))))
```

```rbel id=decode-deeper-schema example
(std/json/decode bench/deeper bench/deeper-type)
=> (("a" (("b" (("c" t) ("d" t))))))
```

```rbel id=decode-objects example
(std/json/decode bench/objects)
=> ((("a" t)) (("b" t)))
```

```rbel id=decode-objects-schema example
(std/json/decode bench/objects bench/objects-type)
=> ((("a" t)) (("b" t)))
```
