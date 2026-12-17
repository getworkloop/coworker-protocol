```rbel code runtime
(let original mev
  (let installed (rbel-bind 'mev (fn (stack results machine)
                                   (if results 'after-binding 'before-binding)))
    (let observed (applyclo nil nil nil nil nil nil (list nil globe))
      (let restored (rbel-bind 'mev original)
        (if (id observed 'before-binding) t (err 'scheduler-was-skipped))))))
```
