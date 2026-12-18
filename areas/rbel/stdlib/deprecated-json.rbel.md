# Deprecated JSON helpers

The original JSON bridge uses tagged objects and arrays. These functions
keep that representation available to existing callers.

```rbel code
(namespace deprecated)
(def json/decode (text)
  (std/json/decode-tagged text))

(def json/encode (value)
  (std/json/encode-tagged value))
(export json/decode)
(export json/encode)
```
