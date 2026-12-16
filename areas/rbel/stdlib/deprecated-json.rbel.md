# Deprecated JSON helpers

The original JSON bridge uses tagged objects and arrays. These functions
keep that representation available to existing callers.

```rbel code
(namespace deprecated)
(def json/decode (text)
  (rbel/json (list 'decode text)))

(def json/encode (value)
  (rbel/json (list 'encode value)))
(export json/decode)
(export json/encode)
```
