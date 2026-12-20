# JSON correctness probes

A JSON reader may finish one value while more input remains. The
first two examples return a string and the remaining input. In the
first example the reader returns `hello` and leaves the comma for
its caller.

```rbel code
(load "../../../../areas/rbel/stdlib/json/json.rbel.md")
```

```rbel code
(def json-probe-9 () (std/json/reader/string "\"hello\","))
```

```rbel id=json-string-reader example
(json-probe-9)
=> ("hello" ",")
```

```rbel code
(def json-probe-10 () (std/json/reader/string "\"say \\\"hi\\\"\" ]"))
```

```rbel id=json-string-reader-2 example
(json-probe-10)
=> ("say \"hi\"" " ]")
```

```rbel code
(def json-probe-11 () (= (car (std/json/reader/string "\"a\\nb\"")) (list \a \lf \b)))
```

```rbel id=json-string-reader-3 example
(json-probe-11)
=> t
```

```rbel code
(def json-probe-12 () (std/json/reader/control-character? (car (nth 1 chars))))
```

```rbel id=json-string-reader-4 example
(json-probe-12)
=> t
```

```rbel code
(def json-probe-13 () (std/json/reader/control-character? \a))
```

```rbel id=json-string-reader-5 example
(json-probe-13)
=> nil
```

```rbel code
(def json-probe-14 () (list (all std/json/reader/control-character? (map car (first 32 chars)))
      (std/json/reader/control-character? (car (nth 33 chars)))
      (std/json/reader/control-character? \😀)))
```

```rbel id=json-string-control-boundaries example
(json-probe-14)
=> (t nil nil)
```

```rbel code
(def json-probe-15 () (onerr 'invalid
  (std/json/reader/string (list (car "\"") (car (nth 1 chars)) (car "\"")))))
```

```rbel id=json-string-reject-raw-control example
(json-probe-15)
=> invalid
```

```rbel code
(def json-probe-16 () (dyn std/json/reader/string-character (fn (text) (list \x (cdr text)))
  (std/json/reader/string "\"a\"")))
```

```rbel id=json-string-rebound-reader example
(json-probe-16)
=> ("x" nil)
```

```rbel code
(def json-probe-17 () (dyn std/json/reader/control-character? (fn (character) nil)
  (id (car (car (std/json/reader/string
                  (list (car "\"") (car (car chars)) (car "\"")))))
      (car (car chars)))))
```

```rbel id=json-string-rebound-control-reader example
(json-probe-17)
=> t
```

```rbel code
(def json-probe-36 () (std/json/decode "{\"a\":true,\"b\":null,\"a\":false}"))
```

```rbel id=json-object-duplicate-keys example
(json-probe-36)
=> (("a" nil) ("b" nil))
```

```rbel code
(def json-probe-49 () (std/json/decode "\"hello\""))
```

```rbel id=decode-json-string example
(json-probe-49)
=> "hello"
```

```rbel code
(def json-probe-50 () (std/json/decode "  \"hello\"  "))
```

```rbel id=decode-json-string-2 example
(json-probe-50)
=> "hello"
```

```rbel code
(def json-probe-51 () (std/json/decode "\"hello\""))
```

```rbel id=decode-json example
(json-probe-51)
=> "hello"
```

```rbel code
(def json-probe-62 () (withs (calls nil
        conversion (std/json/conversion/properties
                     (std/json/conversion/property "a"
                       (std/json/conversion/on-read
                         (fn (value) (set calls (cons value calls)) value)))))
  (list (std/json/decode "{\"a\":true,\"a\":false}" nil conversion) calls)))
```

```rbel id=json-conversion-duplicate-keys example
(json-probe-62)
=> ((("a" nil)) (nil))
```

```rbel code
(def json-probe-63 () (withs (schema (std/json/schema/decode
                "{\"properties\":{\"outer\":{\"properties\":{\"inner\":{\"type\":\"boolean\"}}}}}")
        conversion (std/json/conversion/properties
                     (std/json/conversion/property "outer"
                       (std/json/conversion/properties
                         (std/json/conversion/property "inner"
                           (std/json/conversion/on-read
                             (fn (value) (if value 'yes 'no))))))))
  (std/json/decode "{\"outer\":{\"inner\":1,\"inner\":true}}" schema conversion)))
```

```rbel id=json-conversion-nested-duplicate-keys example
(json-probe-63)
=> (("outer" (("inner" yes))))
```

```rbel code
(def json-probe-66 () (withs (schema (list
                (std/json/schema/types/object)
                (std/json/schema/properties
                  (std/json/schema/property "active"
                    (std/json/schema/types/boolean))))
        conversion (std/json/conversion/properties
                     (std/json/conversion/property "active"
                       (std/json/conversion/on-read
                         (fn (value) (if value 'enabled 'disabled))))))
  (std/json/decode "{\"active\":false}" schema conversion)))
```

```rbel id=schema-guided-values-4 example
(json-probe-66)
=> (("active" disabled))
```
