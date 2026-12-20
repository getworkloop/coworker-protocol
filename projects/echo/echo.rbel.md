# Echo

Echo converts lowercase ASCII letters to uppercase and keeps other
characters intact. Send `Hello!` to Echo in the [console](README.md)
and look for `HELLO!`. The exclamation point passes through unchanged.

```rbel code=echo
(namespace nil)
(set echo-letters (bel/map list "abcdefghijklmnopqrstuvwxyz" "ABCDEFGHIJKLMNOPQRSTUVWXYZ"))
(define-function echo-transform (text)
  (map text (function (ch) (or (second (get ch echo-letters)) ch))))
```
