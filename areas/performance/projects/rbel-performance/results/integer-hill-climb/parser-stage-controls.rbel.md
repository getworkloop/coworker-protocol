# Decimal parser stage controls

Arguments are prepared outside the measured calls; these controls supplement the checked 999 round trip.

```rbel code
(set parser-stage-digits (rev "999")
     parser-stage-whole (parseint parser-stage-digits i10)
     parser-stage-dot-predicate (is \.)
     parser-stage-sign-predicate signc)
```

```rbel id=split-dot-999 example
(do (split parser-stage-dot-predicate "999") (quote done))
=> done
```

```rbel id=split-sign-999 example
(do (split parser-stage-sign-predicate "999") (quote done))
=> done
```

```rbel id=reverse-999-digits example
(do (rev "999") (quote done))
=> done
```

```rbel id=charint-9 example
(do (charint \9) (quote done))
=> done
```

```rbel id=append-999-and-nine example
(do (i+ parser-stage-whole (charint \9)) (quote done))
=> done
```

```rbel id=parsed-999 example
(do (parsed "999" i10) (quote done))
=> done
```
