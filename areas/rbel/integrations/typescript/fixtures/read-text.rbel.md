```rbel code
(namespace nil)
(bind-resources '((~prototype html)))
(set prototype-html (std/io/read-text "~prototype"))
(def read-prototype-later (alias) (std/io/read-text alias))
```
