# Prepared graph authorization and resource reads · 1 ms target (+1 ms buffer)

Use the prepared adventure graph and Dungeon lock and error handler. The authorized read checks the checkpoint, version, and empty inbox payload. The authorization case checks the actor and graph identity.

```rbel code
(namespace nil)
(load "benchmark-graph-setup.rbel.md")
```

```rbel id=dungeon-read-resource-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (cwr/read--resource-version bench-gm dungeon-crawler/inbox-ref 'latest '(gm-read-grant))))
=> ((checkpoint_ref (lit num (+ nil (t)) (+ nil (t)))) (version_ref (lit num (+ nil (t)) (+ nil (t)))) (data ((items nil))))
```

```rbel code
(set auth/gm bench-gm
     auth/operation 'read-resource
     auth/gm-grants '(gm-read-grant))
```

```rbel id=authorize-gm-read-resource-lock-err example calls=20
(dyn lock t (dyn err (fn (message) 'caught) (let (actor instance) (cwr/authorize--operation auth/gm auth/operation auth/gm-grants) (list actor (id instance dungeon-crawler/graph)))))
=> (gm t)
```
