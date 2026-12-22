# JSON string reader costs with `slow-json/decode`

Use these checked probes to separate control table construction from
scanning and the rest of a one-character decode. The first case keeps
the same count and character table as the reader. Check its result by
comparing every row with the prepared prefix.

```rbel code=setup
(namespace nil)
(set bench/count 32
     bench/controls (bel/first 32 bel/chars)
     bench/quoted-a "\"a\""
     bench/quoted-empty "\"\"")
```

```rbel id=control-prefix example calls=5
(= (bel/first bench/count bel/chars) bench/controls)
=> t
```

```rbel id=control-check example calls=10
(std/json/reader/control-character? \a bench/controls)
=> nil
```

```rbel id=read-empty example calls=5
(std/json/reader/string bench/quoted-empty)
=> (nil nil)
```

```rbel id=read-one example calls=5
(std/json/reader/string bench/quoted-a)
=> ("a" nil)
```

```rbel id=decode-one example calls=5
(slow-json/decode bench/quoted-a)
=> "a"
```
