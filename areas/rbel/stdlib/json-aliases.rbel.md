# Original JSON names

Existing programs can still call `json/decode` and `json/encode`.
New programs can use [schema-based JSON](json/json.rbel.md).

```rbel code
(namespace json)
(def decode (text) (deprecated/json/decode text))
(def encode (value) (deprecated/json/encode value))
(export decode)
(export encode)
```
