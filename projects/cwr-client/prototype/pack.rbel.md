```rbel code
(namespace prototype)
(bind-resources '((~prototype prototype-html)))
(define-function page () (std/io/read-text "~prototype"))
(export page)
```
