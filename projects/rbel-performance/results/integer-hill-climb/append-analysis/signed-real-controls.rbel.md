# Signed-real parsing controls

Prepared arguments correspond to `parsesr` of `999` in base ten.

```rbel code
(set signed-real-numerator (parsed "999" i10)
     signed-real-denominator (list i1 i1)
     signed-real-ratio (r/ signed-real-numerator signed-real-denominator)
     signed-real-value (cons (quote +) signed-real-ratio))
```

```rbel id=parsed-999 example
(do (parsed "999" i10) (quote done))
=> done
```

```rbel id=divide-parsed-999 example
(do (r/ signed-real-numerator signed-real-denominator) (quote done))
=> done
```

```rbel id=simplify-parsed-999 example
(do (simplify signed-real-value) (quote done))
=> done
```
