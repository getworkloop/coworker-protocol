# Echo list workloads

Prepare newest-first records with distinct, structurally comparable keys.
The last lookup must walk the whole list. The missing key shares its first
two fields with every row. No CWR graph, log or session is opened.

```rbel code
(namespace nil)
(require "echo-setup.rbel.md")
```

```rbel id=echo-rev-32 example calls=10
(id (car (reverse bench/short)) bench/last-short)
=> t
```

```rbel id=echo-rev-256 example calls=3
(id (car (reverse bench/long)) bench/last-long)
=> t
```

```rbel id=echo-find-first-256 example calls=20
(id (bench/lookup bench/long bench/one) (car bench/long))
=> t
```

```rbel id=echo-find-last-32 example calls=5
(id (bench/lookup bench/short bench/small) bench/last-short)
=> t
```
