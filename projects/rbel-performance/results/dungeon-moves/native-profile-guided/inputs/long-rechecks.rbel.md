```rbel id=bel-format-integer-long example timing=format calls=4000
(lit num (+ (t) (t)) (+ nil (t)))
=> "1"
```

```rbel id=bel-format-fraction-long example timing=format calls=4000
(lit num (+ (t t t) (t t)) (+ nil (t)))
=> "3/2"
```

```rbel id=bel-compare-integers-long example calls=30000
(> bench-integer-left bench-integer-right)
=> t
```
