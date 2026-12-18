# Evaluator marker dispatch checks

```rbel code runtime
(def check-marker (ok label) (if ok t (err label)))
(let stack (list 'stack)
  (let results (list 'result)
    (let machine (list nil globe)
      (let future (fn (s r m)
                    (and (id s stack) (id r results) (id m machine)))
        (check-marker (evmark (list 'fut future) nil stack results machine)
                      'future-frame-arguments)))))
(check-marker (id (evmark '(bind) nil nil '(kept) (list nil globe)) 'kept)
              'binding-frame-result)
(check-marker (id (evmark '(prot (quote discarded)) nil nil '(kept) (list nil globe)) 'kept)
              'protection-result)
(let saved forms
  (let handler (fn (operands a s r m)
                 (mev s (cons (car operands) r) m))
    (let installed (rbel-bind 'forms (join (join smark handler) forms))
      (let observed (bel (list smark 'replacement))
        (let restored (rbel-bind 'forms saved)
          (check-marker (id observed 'replacement) 'overridden-marker-handler))))))
```
