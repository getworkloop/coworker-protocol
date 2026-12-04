# Prepared private short-circuit evaluation

```rbel id=named-two-true example timing=closure calls=10000
((rbel-closure (a b) (and a b)) t (quote tail))
=> tail
```

```rbel id=named-two-false example timing=closure calls=10000
((rbel-closure (a b) (and a b)) nil (quote tail))
=> nil
```

```rbel id=named-three-true example timing=closure calls=10000
((rbel-closure (a b) (and a a b)) t (quote tail))
=> tail
```

```rbel id=named-three-mid example timing=closure calls=10000
((rbel-closure (a b) (and a b missing)) t nil)
=> nil
```

```rbel id=named-five-true example timing=closure calls=10000
((rbel-closure (a b) (and a a a a b)) t (quote tail))
=> tail
```

```rbel id=one example timing=closure calls=10000
((rbel-closure (a) (and a)) (quote tail))
=> tail
```

```rbel id=transformer-two example timing=closure calls=10000
((car (cdr (cdr and))) 'a 'b)
=> (if a (and b))
```

```rbel id=shadowed-if example timing=closure calls=10000
((rbel-closure (if) (and t 'tail)) (rbel-closure args 'control))
=> control
```

```rbel id=named-3-false example timing=closure calls=10000
((rbel-closure (a) (and a missing missing)) nil)
=> nil
```

```rbel id=named-4-false example timing=closure calls=10000
((rbel-closure (a) (and a missing missing missing)) nil)
=> nil
```

```rbel id=named-5-false example timing=closure calls=10000
((rbel-closure (a) (and a missing missing missing missing)) nil)
=> nil
```

```rbel id=named-6-false example timing=closure calls=10000
((rbel-closure (a) (and a missing missing missing missing missing)) nil)
=> nil
```

```rbel id=named-7-false example timing=closure calls=10000
((rbel-closure (a) (and a missing missing missing missing missing missing)) nil)
=> nil
```

```rbel id=named-8-false example timing=closure calls=10000
((rbel-closure (a) (and a missing missing missing missing missing missing missing)) nil)
=> nil
```

```rbel id=named-9-false example timing=closure calls=10000
((rbel-closure (a) (and a missing missing missing missing missing missing missing missing)) nil)
=> nil
```

```rbel id=named-10-false example timing=closure calls=10000
((rbel-closure (a) (and a missing missing missing missing missing missing missing missing missing)) nil)
=> nil
```

```rbel id=named-11-false example timing=closure calls=10000
((rbel-closure (a) (and a missing missing missing missing missing missing missing missing missing missing)) nil)
=> nil
```

```rbel id=named-12-false example timing=closure calls=10000
((rbel-closure (a) (and a missing missing missing missing missing missing missing missing missing missing missing)) nil)
=> nil
```

