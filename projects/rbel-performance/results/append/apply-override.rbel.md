```rbel code runtime
(def assert-append (ok label) (if ok t (err label)))
(let saved apply
  (let installed (rbel-bind 'apply (fn args 'custom-apply))
    (let observed (append '(a) 'tail)
      (let restored (rbel-bind 'apply saved)
        (assert-append (= observed '(a . custom-apply)) 'runtime-apply-redefinition)))))
```
