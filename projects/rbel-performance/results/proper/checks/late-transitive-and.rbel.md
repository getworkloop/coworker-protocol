```rbel code runtime
; no and pair stay at their installed bindings. pair calls the mutable
; equality function, which changes the and used by the remainder of this call.
(let saved-and and
  (let saved-equal =
    (let new-and (join 'lit (join 'mac (join (fn args ''new-and) nil)))
      (let installed (rbel-bind '= (fn (x y) (let changed (rbel-bind 'and new-and) t)))
        (let observed (proper '(a))
          (let restored-and (rbel-bind 'and saved-and)
            (let restored-equal (rbel-bind '= saved-equal)
              (if (id observed 'new-and) t (err 'proper-lost-transitive-and)))))))))
```
