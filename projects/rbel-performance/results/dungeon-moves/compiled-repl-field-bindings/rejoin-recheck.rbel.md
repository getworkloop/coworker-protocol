# Prepared checked REPL components

All prepared components use the existing closure benchmark loop: evaluate the
callable and its arguments first, check one actual result outside the measured
region, then batch calls. The initial repl-submit control loads the normal REPL runtime into the shared
evaluator before subsequent closure cases resolve. Calls retain normal lifecycle
functions and returned transcript/display structures.

The entry shape is the exact expected entry in bel-reader-checked-example.
The baseline submission is retained as an end-to-end control.

```rbel id=checked-ready-batch example timing=repl-submit lines=256 calls=10
"'ready => ready"
=> t
```

```rbel id=checked-ready-submit example timing=repl-submit lines=1 calls=10
"'ready => ready"
=> t
```

```rbel id=quote-evaluate-check example timing=closure calls=100
((rbel-closure (kind form expectation) (rbel/evaluate-form kind form expectation)) 'example '(quote ready) '(equal ready))
=> (checked ready)
```

```rbel id=quote-constant-result example timing=closure calls=100
((rbel-closure (kind form expectation) (rbel/constant-result kind form expectation)) 'example '(quote ready) '(equal ready))
=> (checked ready)
```

```rbel id=silent-output-lifecycle example timing=closure calls=100
((rbel-closure () (let started (rbel/repl-output-begin) (rbel/repl-output-end))))
=> nil
```

```rbel id=finish-checked-ready example timing=closure calls=100
((rbel-closure (state source outcome) (rbel/repl-finish-example state source outcome)) '(nil nil nil) "'ready => ready" '(checked ready))
=> (("'ready => ready") (("✓")) t)
```

```rbel id=run-checked-ready example timing=closure calls=100
((rbel-closure (state entry) (rbel/repl-run-example state entry)) '(nil nil nil) '("'ready => ready" (quote ready) (equal ready)))
=> (("'ready => ready") (("✓")) t)
```

```rbel id=rejoin-empty example timing=closure calls=100
((rbel-closure (sections) (rbel/repl-rejoin-output sections nil nil nil nil)) nil)
=> nil
```

```rbel id=rejoin-checked-ready example timing=closure calls=100
((rbel-closure (sections) (rbel/repl-rejoin-output sections nil nil nil nil)) '((example "'ready => ready" nil nil nil ("```" example nil))))
=> ((example "'ready => ready" nil nil nil ("```" example nil)))
```

```rbel id=rejoin-checked-ready-long example timing=closure calls=4000
((rbel-closure (sections) (rbel/repl-rejoin-output sections nil nil nil nil)) '((example "'ready => ready" nil nil nil ("```" example nil))))
=> ((example "'ready => ready" nil nil nil ("```" example nil)))
```

```rbel id=rejoin-output-interruption example timing=closure calls=100
((rbel-closure (sections) (rbel/repl-rejoin-output sections nil nil nil nil)) '((example "'ready" nil nil nil ("```" example nil)) (stdout "hello" nil nil nil ("```" stdout nil)) (example "=> ready" nil nil nil ("```" example nil))))
=> ((example "'ready
=> ready" nil nil nil ("```" example nil)))
```
