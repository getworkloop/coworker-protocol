```rbel code runtime
(let arguments (list ''old)
  (let phase (list t)
    (let choose
         (fn ()
           (let changed
                (if (car phase)
                    (let rewritten (xar arguments ''new)
                      (xar phase nil)))
             and))
      (let source (join (list choose) arguments)
        (let future (apply fu (list nil source))
          (let thunk (caddr (car future))
            (let first (thunk)
              (let second (thunk)
                ((lit prim err) (list first second))))))))))
```
