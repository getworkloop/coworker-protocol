```rbel id=bel-reader-checked-example example timing=closure calls=10
((rbel-closure (source) (repl-read 'example source)) "'ready => ready")
=> (ok ((("'ready => ready" (quote ready) (equal ready))) nil))
```
