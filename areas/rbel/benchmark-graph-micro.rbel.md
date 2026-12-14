# Prepared Dungeon graph microbenchmarks

Look up one prepared session binding or inbox record. The variants exercise error handling, lock binding, and the record’s access check. Each case checks the original value by identity.

```rbel code
(namespace nil)
(load "benchmark-graph-setup.rbel.md")
```

```rbel code
(set bench-session-binding (cwr/get--session-binding bench-gm))
```

```rbel code
(set bench-read-actor (car (cwr/get--session-binding bench-gm)))
```

```rbel id=dungeon-find-record example calls=20
(id (cwr/find--record dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)
=> t
```

```rbel id=dungeon-find-record-dynamic-err example calls=20
(dyn err (fn (message) 'caught) (id (cwr/find--record dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox))
=> t
```

```rbel id=dungeon-session-binding-dynamic example calls=20
(dyn lock t (dyn err (fn (message) 'caught)
  (id (cwr/get--session-binding bench-gm) bench-session-binding)))
=> t
```

```rbel id=dungeon-find-record-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (id (cwr/find--record dungeon-crawler/graph dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)))
=> t
```

```rbel id=dungeon-demo-read-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (id (cwr/read--record dungeon-crawler/graph bench-read-actor dungeon-crawler/inbox-ref bench-checkpoint) bench-first-inbox)))
=> t
```
