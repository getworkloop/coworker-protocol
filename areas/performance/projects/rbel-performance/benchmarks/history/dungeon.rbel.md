# Dungeon Crawler GM inbox reads

Use the prepared GM graph and checkpoint-zero inbox. Each synthetic
checkpoint prepends another version of that inbox. Read through the
public session API with the same grant for both ends of each history.

```rbel code
(namespace nil)
(require "~@/areas/rbel/benchmark-graph-setup.rbel.md")
(def history/gm (count)
  (let rows (second (cwr/get--graph-state dungeon-crawler/graph))
    (let version 0
      (repeat count
        (set version (+ version 1))
        (push (list dungeon-crawler/inbox-ref version '(gm) '((items (new)))) rows))
      (cwr/open--session (list (first dungeon-crawler/graph) (list (list version rows nil)))
                        'gm 'gm-person-integration))))

(def history/read (session checkpoint expected)
  (let result (cwr/read--resource-version session dungeon-crawler/inbox-ref checkpoint '(gm-read-grant))
    (and (= expected (record/get result 'checkpoint_ref))
         (= expected (record/get result 'version_ref))
         (record/get result 'data))))

(set history/zero 0 history/n4 4 history/n16 16 history/n64 64 history/n256 256)
(set history/small (history/gm 4) history/medium (history/gm 16) history/large (history/gm 64)
     history/long (history/gm 256))
```

```rbel id=gm-current-4 example calls=20
(history/read history/small 'latest history/n4)
=> ((items (new)))
```

```rbel id=gm-original-4 example calls=20
(history/read history/small history/zero history/zero)
=> ((items nil))
```

```rbel id=gm-current-16 example calls=20
(history/read history/medium 'latest history/n16)
=> ((items (new)))
```

```rbel id=gm-original-16 example calls=20
(history/read history/medium history/zero history/zero)
=> ((items nil))
```

```rbel id=gm-current-64 example calls=20
(history/read history/large 'latest history/n64)
=> ((items (new)))
```

```rbel id=gm-original-64 example calls=20
(history/read history/large history/zero history/zero)
=> ((items nil))
```

```rbel id=gm-current-256 example calls=20
(history/read history/long 'latest history/n256)
=> ((items (new)))
```

```rbel id=gm-original-256 example calls=20
(history/read history/long history/zero history/zero)
=> ((items nil))
```
