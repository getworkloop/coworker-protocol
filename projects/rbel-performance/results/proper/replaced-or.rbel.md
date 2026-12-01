```rbel code runtime
(let saved or
  (let installed (rbel-bind 'or (join 'lit (join 'mac (join (fn args ''changed) nil))))
    (let observed (proper nil)
      (let restored (rbel-bind 'or saved)
        (if (id observed 'changed) t (err 'proper-overrode-private-or))))))
```
