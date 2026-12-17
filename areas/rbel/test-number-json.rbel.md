# Numeric JSON schemas

With the standard JSON library loaded, both schemas accept whole values.
Only the number schema accepts a fraction.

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
        (bel/onerr 'rejected (std/json/encode (rbel/decimal/from-text "0.5") integer-schema))))
=> ("2" "2" "-2" "-2" "0.5" rejected)
```
