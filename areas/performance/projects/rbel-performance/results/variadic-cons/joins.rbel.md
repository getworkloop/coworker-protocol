```rbel id=direct-join-pair example calls=35
(join 'red (join 'green '(blue gold silver)))
=> (red green blue gold silver)
```

```rbel id=direct-reduce-join example calls=35
(reduce join '(red green (blue gold silver)))
=> (red green blue gold silver)
```
