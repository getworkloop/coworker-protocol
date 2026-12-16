# Echo

Uppercase ASCII letters and leave everything else unchanged.

```rbel code=echo
(namespace nil)
(set echo-letters (bel/map list "abcdefghijklmnopqrstuvwxyz" "ABCDEFGHIJKLMNOPQRSTUVWXYZ"))
(def echo-transform (text)
  (map text (fn (ch) (or (second (get ch echo-letters)) ch))))
```
