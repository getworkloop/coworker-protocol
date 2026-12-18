```rbel code runtime
(let events (list nil)
  (let predicate
       (list 'lit 'mac
         (fn (operand)
           (let recorded (xdr events (join operand (cdr events))) ''t)))
    (let make (fn () (fu ((t x predicate)) 'ready))
      (let first (caddr (car (make)))
        (let second (caddr (car (make)))
          (let one (first 'atom)
            (let two (second 'atom)
              (if (id (cadr events) (caddr events))
                  ((lit prim err) 'shared-generated-predicate-operand)
                  ((lit prim err) 'fresh-generated-predicate-operand)))))))))
```
