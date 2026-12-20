# Rebinding regression

An escape handler changes how the reader handles the next character.
In the first probe the escape contributes `y` and the replacement
reader contributes `x`. Getting `yx` shows that the reader used the
new binding before it finished the string.

```rbel code
(load "../../../../areas/rbel/stdlib/json/json.rbel.md")
```

```rbel code
(def fix-probe-18 () (dyn std/json/reader/string-character std/json/reader/default-string-character
  (dyn std/json/reader/string-escape
       (fn (character)
         (set std/json/reader/string-character (fn (text) (list \x (cdr text))))
         \y)
    (std/json/reader/string "\"\\na\""))))
```

```rbel id=json-string-reader-rebound-during-escape example
(fix-probe-18)
=> ("yx" nil)
```

```rbel code
(def fix-probe-19 () (dyn std/json/reader/control-character? std/json/reader/default-control-character?
  (dyn std/json/reader/string-escape
       (fn (character)
         (set std/json/reader/control-character? (fn (character) nil))
         \y)
    (= (car (std/json/reader/string
              (list (car "\"") (car "\\") \n (car (nth 1 chars)) (car "\""))))
       (list \y (car (nth 1 chars)))))))
```

```rbel id=json-string-control-rebound-during-escape example
(fix-probe-19)
=> t
```
