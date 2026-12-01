```rbel code runtime
(rbel-bind 'same 'global-marker)
(let old or
  (let changed (rbel-bind 'or (list 'lit 'mac (fn args 'same)))
    (let observed (proper nil)
      (let restore (rbel-bind 'or old)
        (if (id observed 'global-marker) t (err 'captured-same))))))

(rbel-bind 'empty 'outer-marker)
(let old and
  (let changed (rbel-bind 'and (list 'lit 'mac (fn args 'empty)))
    (let observed (proper '(a))
      (let restore (rbel-bind 'and old)
        (if (id observed 'outer-marker) t (err 'captured-empty))))))
```
