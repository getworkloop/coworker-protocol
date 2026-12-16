# Guarded search over response history

Twenty groups each contain nine unrelated records, one old pending
response and its completed version. Six initial records and a final
current response bring the total to 227.
Count the calls past the cheap predicates to check order and laziness.
The final test stands in for a public read, excluding its storage and
authorization costs.

```rbel code
(namespace nil)
(def probe/response (n state)
  (list (list 'project 'response n) n '(worker)
    (list (list 'state state)
          '(source_message_ref source)
          '(conversation_ref room)
          '(executor_ref worker)
          '(execution_integration_ref provider)
          '(action answer))))
(def probe/history (last)
  (let rows (list last)
    (let n 20
      (repeat 20
        (push (probe/response n 'done) rows)
        (push (probe/response n 'pending) rows)
        (repeat 9 (push (list (list 'project 'note n) n nil nil) rows))
        (set n (- n 1))))
    (repeat 6 (push (list (list 'project 'initial 0) 0 nil nil) rows))
    rows))
(set probe/count 21 probe/zero 0 probe/latest (probe/response 21 'pending)
     probe/rows (probe/history probe/latest))
(def probe/check (actor integration)
  (let seen nil
    (let hit (bel/find (fn ((ref version readers data))
                (and (pair? ref) (id 'response (cadr ref))
                     (id 'pending (record/get data 'state))
                     (id 'answer (record/get data 'action))
                     (id actor (record/get data 'executor_ref))
                     (id integration (record/get data 'execution_integration_ref))
                     (do (push version seen) (id ref (car probe/latest)))))
              probe/rows)
      (list (id hit probe/latest) (len seen) (car seen)))))
```

```rbel id=echo-response-latest example calls=3
(= (probe/check 'worker 'provider) (list t probe/count probe/count))
=> t
```

```rbel id=echo-response-other example calls=3
(= (probe/check 'other 'provider) (list nil probe/zero nil))
=> t
```

```rbel id=echo-response-other-provider example calls=3
(= (probe/check 'worker 'other) (list nil probe/zero nil))
=> t
```
