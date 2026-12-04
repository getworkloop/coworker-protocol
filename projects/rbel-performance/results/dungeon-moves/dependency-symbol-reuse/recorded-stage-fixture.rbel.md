# Prepared Dungeon graph microbenchmarks

Look up one prepared session binding or inbox record. The variants exercise error handling, lock binding, and the record’s access check. Each case checks the original value by identity.

```rbel code
(load "benchmark-graph-setup.rbel.md")
```

```rbel code
(set bench-session-binding (cwr/demo-session-binding bench-gm))
```

```rbel code
(set bench-read-actor (car (cwr/demo-session-binding bench-gm)))
```

```rbel id=dungeon-find-record example calls=20
(id (cwr/demo-find dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)
=> t
```

```rbel id=dungeon-find-record-dynamic-err example calls=20
(dyn err (fn (message) 'caught) (id (cwr/demo-find dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox))
=> t
```

```rbel id=dungeon-session-binding-dynamic example calls=20
(dyn lock t (dyn err (fn (message) 'caught)
  (id (cwr/demo-session-binding bench-gm) bench-session-binding)))
=> t
```

```rbel id=dungeon-find-record-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (id (cwr/demo-find dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)))
=> t
```

```rbel id=dungeon-demo-read-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (id (cwr/demo-read dungeon-crawler/graph bench-read-actor dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)))
=> t
```

## Cold dependency-budget decline

The loaded request dispatcher reaches the dependency walk's node budget on
both Dungeon moves. The unsupported action returns immediately in the
reference evaluator without recording a request. Time the first evaluation
of this call in each fresh benchmark document. The warm control uses the
same inputs and returns the same symbol from a smaller, admitted closure.

```rbel code
(def bench-warm-request-control (bench-region-session target action request grants) action)
```

```rbel id=dungeon-request-dependency-budget-decline example timing=eval-once
(dyn lock t
  (dyn err (fn (message) message)
    (cwr/demo-request-message-invocation bench-gm dungeon-crawler/inbox-ref
      'unsupported-invocation nil nil)))
=> unsupported-invocation
```

```rbel id=dungeon-request-dependency-warm-reuse example calls=20
(dyn lock t
  (dyn err (fn (message) message)
    (bench-warm-request-control bench-gm dungeon-crawler/inbox-ref
      'unsupported-invocation nil nil)))
=> unsupported-invocation
```

## Destructure a loaded record

The inbox row has the same four fields used by the resource and response paths.
Prepare the row and its field references together with the graph. Check the
identities of the destructured values while the lock and error handler are live.

```rbel code
(set bench-record-ref (car bench-first-inbox)
     bench-record-version (cadr bench-first-inbox)
     bench-record-readers (caddr bench-first-inbox)
     bench-record-data (car (cdr (cddr bench-first-inbox))))
(def bench-record-fields-identical (row ref version readers data)
  (let (row-ref row-version row-readers row-data) row
    (and (id row-ref ref) (id row-version version)
         (id row-readers readers) (id row-data data))))
```

```rbel id=dungeon-destructure-record-lock-err example calls=20
(dyn lock t
  (dyn err (fn (message) 'caught)
    (bench-record-fields-identical bench-first-inbox bench-record-ref
      bench-record-version bench-record-readers bench-record-data)))
=> t
```
