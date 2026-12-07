# REPL module entry

The native REPL calls the generated `repl_eval` export. This definition selects
the mutable Bel world while the reader definitions are appended by the command
bundle builder.

```rbel code
(def repl-command (input) (where repl-command))
(set repl-printed nil)
(def repl-last (xs)
  (if (cdr xs) (repl-last (cdr xs)) (car xs)))
(def prn args
  (do (set repl-printed (join args repl-printed))
      (repl-last args)))
```

```rbel example=repl-source-smoke
(id t t)
=>
t
```
