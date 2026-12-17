```rbel code runtime
(let initial (rbel-bind 'argument-probe 'before)
  (let collect (fn (before write after literal)
                  (list before write after literal))
    (let observed (collect argument-probe
                           (rbel-bind 'argument-probe 'after)
                           argument-probe
                           (lit . boxed))
      (if (= observed '(before after after (lit . boxed)))
          t
          (err 'bootstrap-argument-order)))))
```
