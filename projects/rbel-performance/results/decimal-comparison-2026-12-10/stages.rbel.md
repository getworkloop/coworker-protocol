# Compare public decimal paths

```rbel code
(set profile/a (rbel/decimal/from-text "0.25")
     profile/b (rbel/decimal/from-text "0.5"))
```

```rbel id=public-less example calls=100
(< profile/a profile/b)
=> t
```

```rbel id=public-bin-less example calls=100
(bin< profile/a profile/b)
=> t
```

```rbel id=public-real example calls=100
(real profile/a)
=> t
```

```rbel id=native-less example calls=100
(rbel/exact/native-compare profile/a profile/b)
=> t
```

```rbel id=decimal-recognition example calls=100
(rbel/decimal/compact? profile/a)
=> t
```
