# Changing source previously exposed to a transformer

A temporary macro in place of the runtime OR template helper records its
first syntax argument. Restore the helper before editing that syntax. The
new call records its invocation while returning the original argument list.

```rbel code runtime
(let held (join nil nil)
  (let original bootstrap-or-form
    (let inspect (list 'lit 'mac
                       (fn (first rest)
                         (let saved (xdr held first) ''inspected)))
      (let installed (rbel-bind 'bootstrap-or-form inspect)
        (let ignored (rbel-host-call (caddr or) '(left right))
          (let restored (rbel-bind 'bootstrap-or-form original)
            (let operand (cdr held)
              (let tail (cdr operand)
                (let hits (join nil nil)
                  (let hook (rbel-bind 'e15-observe
                              (fn (items)
                                (let recorded (xdr hits (join t (cdr hits))) items)))
                    (let changed (xdr operand (list '(e15-observe args)))
                      (let reset (xdr hits nil)
                        (let first (proper nil)
                          (let second (proper nil)
                            (let observed (cdr hits)
                              (let restore-source (xdr operand tail)
                                (if (= observed '(t t)) t
                                    (err 'skipped-dynamic-or-effects))))))))))))))))))
```
