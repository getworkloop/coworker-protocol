# Echo after the last reply

[Echo's worker](../../../rbel-log/runner.rbel.md) polls once more after
replying. Each synthetic exchange adds a pending response and its completion,
newest first. The control changes only the older row’s integration to Mirror. It
retains both versions and the same traversal length but skips current-state
reads. Neither case should deliver a response.

```rbel code
(namespace nil)
(load "~@/projects/rbel-log/runner.rbel.md")
(load "~@/projects/echo/cwp.rbel.md")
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
      (cwr/open--session (list (car history/echo) (list (list version rows nil))) 'echo 'echo))))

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
