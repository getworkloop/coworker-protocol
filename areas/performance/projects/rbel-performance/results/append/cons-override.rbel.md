```rbel code runtime
(def assert-append (ok label) (if ok t (err label)))
(let saved cons
  (let installed (rbel-bind 'cons (fn (first rest) 'custom-cons))
    (let observed (append '(a) 'tail)
      (let restored (rbel-bind 'cons saved)
        (assert-append (id observed 'custom-cons) 'runtime-cons-redefinition)))))
```
