```rbel code runtime
(def expect-proper (actual expected label)
  (if (= actual expected) t (err label)))
(let original-tail (cdr or)
  (let replacement-tail (cdr (join 'lit (join 'mac (join (fn args ''mutated-or) nil))))
    (let mutate (xdr or replacement-tail)
      (let observed (proper '(a))
        (let restore (xdr or original-tail)
          (expect-proper observed 'mutated-or 'in-place-or))))))

(let original-tail (cdr and)
  (let replacement-tail (cdr (join 'lit (join 'mac (join (fn args ''mutated-and) nil))))
    (let mutate (xdr and replacement-tail)
      (let observed (proper '(a))
        (let restore (xdr and original-tail)
          (expect-proper observed 'mutated-and 'in-place-and))))))

(let orig-bootstrap-or-form bootstrap-or-form
  (let installed0 (rbel-bind 'bootstrap-or-form (fn (first rest) ''dynamic-or-helper))
  (let result (proper '(a))
  (let restored0 (rbel-bind 'bootstrap-or-form orig-bootstrap-or-form)
  (expect-proper result 'dynamic-or-helper 'or-expansion-helper)))))


```
