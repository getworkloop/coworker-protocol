# Closure-factory controls

```rbel code
(def cf-maker (v) (fn (x) v))
(def cf-immediate (v x) ((cf-maker v) x))
(def cf-named (v x) (let f (cf-maker v) (f x)))
(def cf-plain (v x) v)
```

```rbel id=factory-immediate example
(cf-immediate (quote expected) (quote arg))
=> expected
```

```rbel id=factory-named example
(cf-named (quote expected) (quote arg))
=> expected
```

```rbel id=factory-plain example
(cf-plain (quote expected) (quote arg))
=> expected
```
