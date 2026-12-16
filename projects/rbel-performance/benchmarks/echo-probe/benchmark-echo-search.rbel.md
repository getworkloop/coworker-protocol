# Echo full scans · 1 ms target

```rbel code
(namespace nil)
(require "echo-setup.rbel.md")
```

```rbel id=echo-find-last-256 example calls=3
(id (bench/lookup bench/long bench/large) bench/last-long)
=> t
```

```rbel id=echo-find-missing-256 example calls=3
(bench/lookup bench/long bench/zero)
=> nil
```
