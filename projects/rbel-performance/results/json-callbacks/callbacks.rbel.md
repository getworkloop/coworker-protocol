# Compare control membership and callback dispatch

Use the same 32 live rows as the JSON reader. All probes look up an absent
character. The public decoder and its original inputs are measured separately.

```rbel code
(set probe/rows (first 32 chars)
     probe/absent \x)

(def probe/through-capture (x rows f)
  (some (fn (row) (f row x)) rows))

(def probe/named (x rows)
  (some (fn (row) (caris row x)) rows))

(def probe/membership (x rows)
  (mem x rows caris))
```

```rbel example id=control-checked calls=100
(std/json/reader/control-character? probe/absent probe/rows)
=> nil
```

```rbel example id=control-membership calls=100
(probe/membership probe/absent probe/rows)
=> nil
```

```rbel example id=control-captured calls=100
(probe/through-capture probe/absent probe/rows caris)
=> nil
```

```rbel example id=control-named calls=100
(probe/named probe/absent probe/rows)
=> nil
```

```rbel example id=control-identity calls=100
(probe/through-capture probe/absent probe/rows id)
=> nil
```
