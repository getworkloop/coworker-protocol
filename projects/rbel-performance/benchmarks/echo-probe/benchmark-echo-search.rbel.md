# Echo full scans · 1 ms target

Both lookups visit all 256 [prepared rows](echo-setup.rbel.md).
The first must find the original last row. The second asks for zero,
which never appears. Compare their timings to see what changes when
the scan ends without a match.

```rbel code
(namespace nil)
(require "echo-setup.rbel.md")
```

```rbel id=echo-find-last-256 example calls=3
(bel/id (bench/lookup bench/long bench/large) bench/last-long)
=> t
```

```rbel id=echo-find-missing-256 example calls=3
(bench/lookup bench/long bench/zero)
=> nil
```
