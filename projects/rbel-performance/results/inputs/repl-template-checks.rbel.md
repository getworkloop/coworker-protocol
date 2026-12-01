```rbel code runtime
(def check-repl-template (ok label) (if ok t (err label)))
(set repl-expansion ((caddr repl-let) '(x y) '(list 'first 'second) 'answer))
(check-repl-template
  (= repl-expansion '(let repl-fields (list 'first 'second)
                       (let x (car repl-fields)
                         (let y (car (cdr repl-fields)) answer))))
  'expansion-shape)
(set repl-next-expansion ((caddr repl-let) '(x y) '(list 'first 'second) 'answer))
(check-repl-template (no (id repl-expansion repl-next-expansion)) 'fresh-list)
(check-repl-template (no (id (car (cddr (cdr repl-expansion))) (car (cddr (cdr repl-next-expansion))))) 'fresh-field-binding)
(set repl-call-count (join nil nil))
(check-repl-template
  (= (repl-let (x y) (xdr repl-call-count (join 'first (cdr repl-call-count)))
       (list x y)) '(first nil))
  'missing-fields)
(check-repl-template (= (cdr repl-call-count) '(first)) 'evaluated-once)
(check-repl-template
  (let y 'outer (repl-let (x) '(first extra) (= (list x y) '(first outer))))
  'extra-fields-and-scope)
(let original repl-bind-fields
  (let installed (rbel-bind 'repl-bind-fields (fn (names fields body) ''intercepted))
    (let observed (repl-let (x) nil x)
      (let restored (rbel-bind 'repl-bind-fields original)
        (check-repl-template (id observed 'intercepted) 'helper-redefinition)))))
```
