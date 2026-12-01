```rbel code runtime
(def expect-proper (actual expected label)
  (if (= actual expected) t (err label)))
(let orig-proper proper
  (let installed0 (rbel-bind 'proper (fn (x) x))
  (let result (orig-proper '(a . tail))
  (let restored0 (rbel-bind 'proper orig-proper)
  (expect-proper result 'tail 'saved-proper-tail-binding)))))

(let orig-pair pair
  (let orig-no no
  (let installed0 (rbel-bind 'pair (fn (x) (err 'pair-must-stay-lazy)))
  (let installed1 (rbel-bind 'no (fn (x) 'truth-token))
  (let result (proper 'anything)
  (let restored1 (rbel-bind 'no orig-no)
  (let restored0 (rbel-bind 'pair orig-pair)
  (expect-proper result 'truth-token 'truthy-no-keeps-its-value))))))))

(let orig-pair pair
  (let orig-no no
  (let installed0 (rbel-bind 'pair (fn (x) nil))
  (let installed1 (rbel-bind 'no (fn (x) nil))
  (let result (proper nil)
  (let restored1 (rbel-bind 'no orig-no)
  (let restored0 (rbel-bind 'pair orig-pair)
  (expect-proper result nil 'nil-no-falls-through))))))))

(let orig-proper proper
  (let orig-pair pair
  (let installed0 (rbel-bind 'proper (fn (x) (err 'recursion-must-stay-lazy)))
  (let installed1 (rbel-bind 'pair (fn (x) nil))
  (let result (orig-proper '(has elements))
  (let restored1 (rbel-bind 'pair orig-pair)
  (let restored0 (rbel-bind 'proper orig-proper)
  (expect-proper result nil 'replaced-pair-stops-recursion))))))))

(let orig-or or
  (let installed0 (rbel-bind 'or (join 'lit (join 'mac (join (fn args ''entry-or-value) nil))))
  (let result (proper nil)
  (let restored0 (rbel-bind 'or orig-or)
  (expect-proper result 'entry-or-value 'entry-or)))))

(let orig-and and
  (let installed0 (rbel-bind 'and (join 'lit (join 'mac (join (fn args ''entry-and-value) nil))))
  (let result (proper '(a))
  (let restored0 (rbel-bind 'and orig-and)
  (expect-proper result 'entry-and-value 'entry-and)))))

(let events (join 'log nil)
  (let orig-pair pair
  (let orig-no no
  (let installed0 (rbel-bind 'pair (fn (x) (let hit (xdr events (join (join 'pair x) (cdr events))) (id (type x) 'pair))))
  (let installed1 (rbel-bind 'no (fn (x) (let hit (xdr events (join (join 'no x) (cdr events))) (id x nil))))
  (let result (let answer (proper '(a)) (join answer (cdr events)))
  (let restored1 (rbel-bind 'no orig-no)
  (let restored0 (rbel-bind 'pair orig-pair)
  (expect-proper result '(t (no) (pair a) (no a)) 'call-order))))))))

)

```
