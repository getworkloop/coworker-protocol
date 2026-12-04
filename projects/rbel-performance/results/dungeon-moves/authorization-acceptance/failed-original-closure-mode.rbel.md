# Prepared Dungeon authorization components

```rbel code
(load "../cwp/text-adventuring/instance-dungeon-crawler.rbel.md")
(set auth/you (cwr/open-session dungeon-crawler/runtime dungeon-crawler/graph 'you 'you-rbel-session)
     auth/gm (cwr/open-session dungeon-crawler/runtime dungeon-crawler/graph 'gm 'gm-person-integration))
(set auth/rows (std/field (car dungeon-crawler/graph) 'grants)
     auth/operation 'read-resource)
```

```rbel code
(set auth/gm-expected-suffix (cdr (cdr (cdr (cdr auth/rows)))))
(if (id (car (car auth/gm-expected-suffix)) 'gm-read-grant) t (err 'unexpected-grant-position))
```

```rbel code
(set auth/gm-grants '(gm-read-grant))
(set auth/gm-predicate
  (let actor 'gm
    (let grants auth/gm-grants
      (let operation auth/operation
        (fn ((ref grantee operations))
          (and (id actor grantee) (mem ref grants) (mem operation operations)))))))
(set auth/gm-accepted-row (find (fn ((ref grantee operations)) (id ref 'gm-read-grant)) auth/rows))
(if (and auth/gm-accepted-row
         (id (car auth/gm-accepted-row) 'gm-read-grant)
         (id (cadr auth/gm-accepted-row) 'gm)
         (= (caddr auth/gm-accepted-row) '(read-resource)))
    t (err 'unexpected-accepted-grant-row))
```

```rbel id=authorize-gm-read-resource-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (let (actor instance) (cwr/demo-authorize auth/gm auth/operation auth/gm-grants) (list actor (id instance dungeon-crawler/graph)))))
=> (gm t)
```

```rbel id=authorize-gm-some-inline-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (let actor 'gm (let grants auth/gm-grants (let operation auth/operation (id (some (fn ((ref grantee operations)) (and (id actor grantee) (mem ref grants) (mem operation operations))) auth/rows) auth/gm-expected-suffix))))))
=> t
```

```rbel id=authorize-gm-some-prepared-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (id (some auth/gm-predicate auth/rows) auth/gm-expected-suffix)))
=> t
```

```rbel id=authorize-gm-accepted-row-predicate-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (auth/gm-predicate auth/gm-accepted-row)))
=> (read-resource)
```

```rbel id=authorize-gm-accepted-row-grantee-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (id 'gm (cadr auth/gm-accepted-row))))
=> t
```

```rbel id=authorize-gm-accepted-row-ref-membership-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (mem (car auth/gm-accepted-row) auth/gm-grants)))
=> (gm-read-grant)
```

```rbel id=authorize-gm-accepted-row-operation-membership-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (mem auth/operation (caddr auth/gm-accepted-row))))
=> (read-resource)
```

```rbel code
(set auth/you-expected-suffix (cdr (cdr auth/rows)))
(if (id (car (car auth/you-expected-suffix)) 'you-read-grant) t (err 'unexpected-grant-position))
```

```rbel code
(set auth/you-grants '(you-read-grant))
(set auth/you-predicate
  (let actor 'you
    (let grants auth/you-grants
      (let operation auth/operation
        (fn ((ref grantee operations))
          (and (id actor grantee) (mem ref grants) (mem operation operations)))))))
(set auth/you-accepted-row (find (fn ((ref grantee operations)) (id ref 'you-read-grant)) auth/rows))
(if (and auth/you-accepted-row
         (id (car auth/you-accepted-row) 'you-read-grant)
         (id (cadr auth/you-accepted-row) 'you)
         (= (caddr auth/you-accepted-row) '(read-resource)))
    t (err 'unexpected-accepted-grant-row))
```

```rbel id=authorize-you-read-resource-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (let (actor instance) (cwr/demo-authorize auth/you auth/operation auth/you-grants) (list actor (id instance dungeon-crawler/graph)))))
=> (you t)
```

```rbel id=authorize-you-some-inline-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (let actor 'you (let grants auth/you-grants (let operation auth/operation (id (some (fn ((ref grantee operations)) (and (id actor grantee) (mem ref grants) (mem operation operations))) auth/rows) auth/you-expected-suffix))))))
=> t
```

```rbel id=authorize-you-some-prepared-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (id (some auth/you-predicate auth/rows) auth/you-expected-suffix)))
=> t
```

```rbel id=authorize-you-accepted-row-predicate-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (auth/you-predicate auth/you-accepted-row)))
=> (read-resource)
```

```rbel id=authorize-you-accepted-row-grantee-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (id 'you (cadr auth/you-accepted-row))))
=> t
```

```rbel id=authorize-you-accepted-row-ref-membership-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (mem (car auth/you-accepted-row) auth/you-grants)))
=> (you-read-grant)
```

```rbel id=authorize-you-accepted-row-operation-membership-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (mem auth/operation (caddr auth/you-accepted-row))))
=> (read-resource)
```

```rbel code
(set auth/first-row (car auth/rows)
     auth/gm-other-row (find (fn ((ref grantee operations)) (id ref 'gm-read-receipt-grant)) auth/rows))
(if (and (= auth/first-row '(roller-execute-grant roller/coworker (execute--invocation complete--invocation)))
         (= auth/gm-other-row '(gm-read-receipt-grant gm (publish-read-receipt))))
    t (err 'unexpected-negative-grant-rows))
```

```rbel id=authorize-gm-foreign-actor-row-predicate-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (auth/gm-predicate auth/first-row)))
=> nil
```

```rbel id=authorize-gm-other-ref-row-predicate-lock-err example timing=closure calls=20
(dyn lock t (dyn err (fn (message) 'caught) (auth/gm-predicate auth/gm-other-row)))
=> nil
```
