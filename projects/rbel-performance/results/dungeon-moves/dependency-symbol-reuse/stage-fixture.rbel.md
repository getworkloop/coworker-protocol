# Cold dependency-walk stage fixture

```rbel code
(load "benchmark-graph-setup.rbel.md")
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
