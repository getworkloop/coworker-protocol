# Measure JSON string length with ordinary ASCII characters

The 69-character and 113-character cases match lengths in the sanitized
thread response. Shorter inputs isolate the fixed cost of preparing
control rows. Measure the original public decoder with text prepared
outside the timed call and check the entire string in each case.

```rbel code
(set probe/string-0 "\"\"")
(set probe/string-1 "\"x\"")
(set probe/string-8 "\"xxxxxxxx\"")
(set probe/string-16 "\"xxxxxxxxxxxxxxxx\"")
(set probe/string-32 "\"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\"")
(set probe/string-64 "\"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\"")
(set probe/string-69 "\"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\"")
(set probe/string-113 "\"xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx\"")
```

```rbel id=ordinary-string-0 example calls=3
(std/json/decode probe/string-0)
=> ""
```

```rbel id=ordinary-string-1 example calls=3
(std/json/decode probe/string-1)
=> "x"
```

```rbel id=ordinary-string-8 example calls=3
(std/json/decode probe/string-8)
=> "xxxxxxxx"
```

```rbel id=ordinary-string-16 example calls=3
(std/json/decode probe/string-16)
=> "xxxxxxxxxxxxxxxx"
```

```rbel id=ordinary-string-32 example calls=3
(std/json/decode probe/string-32)
=> "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
```

```rbel id=ordinary-string-64 example calls=3
(std/json/decode probe/string-64)
=> "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
```

```rbel id=ordinary-string-69 example calls=3
(std/json/decode probe/string-69)
=> "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
```

```rbel id=ordinary-string-113 example calls=3
(std/json/decode probe/string-113)
=> "xxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxx"
```
