# Evaluator runtime checks

Dynamic bindings shadow older bindings by identity, including when their value is nil.
Ignore ordinary frames and markers with a different identity.

```rbel code runtime
(let older (join 'x 'old)
  (let inner (join 'x nil)
    (let frame (fn (marker cell) (list (list marker 'bind cell) nil))
      (let stack (list (list 'ordinary nil)
                       (frame (join nil nil) older)
                       (frame smark inner)
                       (frame smark older))
        (if (and (id (binding 'x stack) inner)
                 (id (binding 'absent stack) nil)
                 (id (lookup 'x (list older) stack nil) inner))
            t (err 'binding-shadowing))))))
```

The scheduler runs a lone continuation directly. With another runnable thread
it yields unless the current stack dynamically binds lock to a true value.

```rbel code runtime
(let current (fu (stack results machine) 'current)
  (let queued (list (list (list (fu (stack results machine) 'queued)) nil))
    (let lock-frame (fn (value) (list (list smark 'bind (join 'lock value)) nil))
      (if (and (id (mev (list current) nil (list nil globe)) 'current)
               (id (mev (list current) nil (list queued globe)) 'queued)
               (id (mev (list current (lock-frame t)) nil (list queued globe)) 'current)
               (id (mev (list current (lock-frame nil)) nil (list queued globe)) 'queued)
               (id (mev nil nil (list queued globe)) 'queued))
          t (err 'scheduler-order)))))
```

Identity lookup returns the original cell for its exact key. Default equality
can match a structurally equal key in a different cell.

```rbel code runtime
(let key (list 'a)
  (let equal-key (list 'a)
    (let first (join key 'first)
      (let second (join equal-key 'second)
        (let table (list first second)
          (if (and (id (get key table id) first)
                   (id (get equal-key table id) second)
                   (id (get equal-key table) first)
                   (id (get 'absent table id) nil))
              t (err 'association-identity)))))))
```
