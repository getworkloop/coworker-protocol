# Batched guardrails

```rbel id=guard-format-integer example timing=format calls=2000
(lit num (+ (t) (t)) (+ nil (t)))
=> "1"
```

```rbel id=guard-format-fraction example timing=format calls=2000
(lit num (+ (t t t) (t t)) (+ nil (t)))
=> "3/2"
```

```rbel id=guard-reader example timing=read-one calls=1000
"1.5"
=> (lit num (+ (t t t) (t t)) (+ nil (t)))
```

```rbel id=guard-bootstrap-closure example timing=closure calls=100000
((rbel-closure (args) (rbel-host-call car args)) (quote ((result))))
=> result
```
