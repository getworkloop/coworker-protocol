```rbel code runtime
(let err (list 'lit 'mac (fn (message) (list 'quote message)))
  (let first (caddr (car (fu ((x)) 'ready)))
    (let second (caddr (car (fu ((x)) 'ready)))
      (if (id (first 'atom) (second 'atom))
          ((lit prim err) 'shared-generated-error-payload)
          ((lit prim err) 'fresh-generated-error-payload)))))
```
