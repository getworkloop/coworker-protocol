# Numeric JSON schemas

With the standard JSON library loaded, both schemas accept whole values.
Only the number schema accepts a fraction. The array writer must also
encode the next ID computed from a recovered compact integer.

```rbel example=json-encodes-exact-and-compact-integers-in-both-numeric-schemas
(bel/withs (integer-schema (list (std/json/schema/types/integer))
        number-schema (list (std/json/schema/types/number))
        exact (+ (rbel/decimal/from-text "1.0") 1)
        decimal (rbel/decimal/from-text "-2.0"))
  (list (std/json/encode exact integer-schema)
        (std/json/encode exact number-schema)
        (std/json/encode decimal integer-schema)
        (std/json/encode decimal number-schema)
        (std/json/encode 1/2 number-schema)
        (std/json/encode (list (+ 1 (rbel/integer/from-text "1308"))
          (- 1 (rbel/integer/from-text "9007199254740994")))
          (list (std/json/schema/types/array) (std/json/schema/items (std/json/schema/types/integer))))
        (bel/onerr 'rejected (std/json/encode (/ (rbel/integer/from-text "1309") 2) integer-schema))
        (bel/onerr 'rejected (std/json/encode (rbel/decimal/from-text "0.5") integer-schema))))
=> ("2" "2" "-2" "-2" "0.5" "[1309,-9007199254740993]" rejected rejected)
```
