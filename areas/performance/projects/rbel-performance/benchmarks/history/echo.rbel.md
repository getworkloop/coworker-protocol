# Echo after the last reply

[Echo's worker](../../../../../../projects/rbel-log/runner.rbel.md) polls once more after
replying. Each synthetic exchange adds a pending response and its completion,
newest first. The control changes only the older row’s integration to Mirror. It
retains both versions and the same traversal length but skips current-state
reads. Neither case should deliver a response.

```rbel code
(namespace nil)
(require "~@/projects/rbel-log/runner.rbel.md")
(require "~@/projects/echo/cwp.rbel.md")
(set history/echo (cwr/create--graph project/pack 'console
  (runner/setup 'echo-graph project/names '(echo)) '((rbel-session session nil))))

(def history/row (ref version state integration)
  (list ref version '(echo)
    (list (list 'state state) '(action respond_to--message)
          '(executor_ref echo) (list 'execution_integration_ref integration))))

(def history/session (count integration)
  (let rows nil
    (let version 0
      (repeat count
        (let ref (list 'echo-graph 'response (+ version 1))
          (push (history/row ref (+ version 1) 'pending integration) rows)
          (set version (+ version 2))
          (push (history/row ref version 'completed 'echo) rows)))
      (cwr/open--session (list (first history/echo) (list (list version rows nil))) 'echo 'echo))))

(set history/stale4 (history/session 4 'echo) history/other4 (history/session 4 'mirror)
     history/stale16 (history/session 16 'echo) history/other16 (history/session 16 'mirror)
     history/stale64 (history/session 64 'echo) history/other64 (history/session 64 'mirror)
     history/stale256 (history/session 256 'echo) history/other256 (history/session 256 'mirror))
```

```rbel id=echo-stale-4 example calls=3
(cwr/next--response history/stale4 '(echo))
=> nil
```

```rbel id=echo-other-4 example calls=3
(cwr/next--response history/other4 '(echo))
=> nil
```

```rbel id=echo-stale-16 example calls=3
(cwr/next--response history/stale16 '(echo))
=> nil
```

```rbel id=echo-other-16 example calls=3
(cwr/next--response history/other16 '(echo))
=> nil
```

```rbel id=echo-stale-64 example calls=3
(cwr/next--response history/stale64 '(echo))
=> nil
```

```rbel id=echo-other-64 example calls=3
(cwr/next--response history/other64 '(echo))
=> nil
```

```rbel id=echo-stale-256 example calls=3
(cwr/next--response history/stale256 '(echo))
=> nil
```

```rbel id=echo-other-256 example calls=3
(cwr/next--response history/other256 '(echo))
=> nil
```

## Replay the version searches alone

Prepare the expected latest rows in oldest-request order. Each lookup
must recover the original completion row. This includes the loop and
identity check but omits authorization and the outer history scan.

```rbel code
(def history/searches (session)
  (withs (graph (second (cwr/resolve--session session))
          snapshot (cwr/get--graph-state graph)
          rows (second snapshot)
          expected nil)
    (while rows
      (push (first rows) expected)
      (set rows (drop rows 2)))
    (list graph (first snapshot) expected)))

(def history/mismatch ((graph checkpoint expected))
  (bel/some (fn (row) (not (id row (cwr/find--record graph (first row) checkpoint)))) expected))

(set history/keys64 (history/searches history/stale64)
     history/keys256 (history/searches history/stale256))
```

```rbel id=echo-searches-64 example calls=3
(history/mismatch history/keys64)
=> nil
```

```rbel id=echo-searches-256 example calls=3
(history/mismatch history/keys256)
=> nil
```

## Replay the same searches through the session

Keep the latest-state check and the worker grant. A failure to resolve
any response or a pending result invalidates the run.

```rbel code
(def history/not-completed (session (graph checkpoint expected))
  (bel/some (fn (row)
          (not (id 'completed (record/get (cwr/read--resource session (first row) '(echo)) 'state))))
        expected))
```

```rbel id=echo-reads-64 example calls=3
(history/not-completed history/stale64 history/keys64)
=> nil
```

```rbel id=echo-reads-256 example calls=3
(history/not-completed history/stale256 history/keys256)
=> nil
```
