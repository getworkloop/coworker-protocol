```rbel code runtime
(def expect-proper (actual expected label)
  (if (= actual expected) t (err label)))
(let new-macro (join 'lit (join 'mac (join (fn args ''late-or-value) nil)))
  (let orig-no no
  (let orig-or or
  (let installed0 (rbel-bind 'no (fn (x) (let change (rbel-bind 'or new-macro) nil)))
  (let result (proper '(a))
  (let restored1 (rbel-bind 'or orig-or)
  (let restored0 (rbel-bind 'no orig-no)
  (expect-proper result 'late-or-value 'late-or)))))))

)
(let new-macro (join 'lit (join 'mac (join (fn args ''late-and-value) nil)))
  (let orig-no no
  (let orig-and and
  (let installed0 (rbel-bind 'no (fn (x) (let change (rbel-bind 'and new-macro) nil)))
  (let result (proper '(a))
  (let restored1 (rbel-bind 'and orig-and)
  (let restored0 (rbel-bind 'no orig-no)
  (expect-proper result 'late-and-value 'late-and)))))))

)
(let orig-no no
  (let orig-pair pair
  (let installed0 (rbel-bind 'no (fn (x) (let change (rbel-bind 'pair (fn (y) nil)) nil)))
  (let result (proper '(a))
  (let restored1 (rbel-bind 'pair orig-pair)
  (let restored0 (rbel-bind 'no orig-no)
  (expect-proper result nil 'late-pair)))))))

(let orig-pair pair
  (let orig-proper proper
  (let installed0 (rbel-bind 'pair (fn (x) (let change (rbel-bind 'proper (fn (tail) tail)) t)))
  (let result (proper '(a . expected))
  (let restored1 (rbel-bind 'proper orig-proper)
  (let restored0 (rbel-bind 'pair orig-pair)
  (expect-proper result 'expected 'late-proper)))))))

(let orig-pair pair
  (let orig-no no
  (let installed0 (rbel-bind 'pair (fn (x) (let change (rbel-bind 'no (fn (tail) 'next-no)) t)))
  (let result (proper '(a . b))
  (let restored1 (rbel-bind 'no orig-no)
  (let restored0 (rbel-bind 'pair orig-pair)
  (expect-proper result 'next-no 'late-no)))))))


```
