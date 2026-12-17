```rbel code runtime
(let hits (join nil nil)
  (let installed (rbel-bind 'branch-hits hits)
    (let transformer (fn (syntax)
                       (let written (xdr branch-hits (join 'hit (cdr branch-hits))) syntax))
      (let macro-binding (rbel-bind 'branch-probe (list 'lit 'mac transformer))
        (let run (fn ()
                   (rbel-branch (id t (branch-probe t))
                     'chosen
                     (err 'wrong-branch)))
          (let first (run)
            (let second (run)
              (if (= (list first second hits) '(chosen chosen (nil hit hit)))
                  t
                  (err 'branch-test-effects)))))))))
```
