```rbel code runtime
(let saved-and and
 (let saved-no no
  (let edits (join nil nil)
   (let writer
        (fn args
          (let target (car (cdr args))
            (let saved (xdr edits (join target (cdr target)))
              (let changed (xdr target (join nil nil)) ''wrote))))
    (let installed (rbel-bind 'and (join 'lit (join 'mac (join writer nil))))
     (let first (proper '(a . tail))
      (let restored-and (rbel-bind 'and saved-and)
       (let equivalent (rbel-bind 'no (fn (x) (id x nil)))
        (let result (proper '(a . tail))
         (let restored-no (rbel-bind 'no saved-no)
          (let restored-operand (xdr (car (cdr edits)) (cdr (cdr edits)))
           (if (id first 'wrote)
               (if result t (err 'lost-mutated-proper-operand))
               (err 'writer-was-skipped)))))))))))))
```
