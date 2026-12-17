# Compact integer comparisons

These examples describe exact integer comparisons. The public integer
constructor currently uses compact values for magnitudes of 1,000 or more.
Ordering examples remain pending. Values are constructed from decimal text so the
examples exercise both representations without allocating large unary lists.

```rbel example=compact-equal-same-value
(= (rbel/integer/from-text "128512") (rbel/integer/from-text "128512"))
=> t
```

```rbel example=compact-equal-different-value
(= (rbel/integer/from-text "128512") (rbel/integer/from-text "128513"))
=> nil
```

Mixed representation equality is checked with an explicitly compact encoding
of 42 and the ordinary number constructed by the public API.

```rbel example=compact-equal-ordinary
(= (list 'lit 'num 'foreign 'integer (list 'foreign-integer "42"))
   (rbel/integer/from-text "42"))
=> t
```

```rbel example=compact-inequal-ordinary
(= (rbel/integer/from-text "999") (rbel/integer/from-text "1000"))
=> nil
```

```rbel example=compact-order-boundary pending
(let a (rbel/integer/from-text "999")
  (let b (rbel/integer/from-text "1000")
    (list (< a b) (> b a) (<= a b) (>= b a) (< b a) (> a b))))
=> (t t t t nil nil)
```

```rbel example=compact-order-negative-and-large pending
(let a (rbel/integer/from-text "-1114112")
  (let b (rbel/integer/from-text "-1000")
    (let c (rbel/integer/from-text "1114111")
      (list (< a b c) (>= c b a) (<= b b) (> a b)))))
=> (t t t nil)
```

```rbel example=compact-equal-nested
(= (list 'code (rbel/integer/from-text "128512"))
   (list 'code (rbel/integer/from-text "128512")))
=> t
```

```rbel example=compact-membership
(let needle (rbel/integer/from-text "128512")
  (not (not (bel/mem needle (list (rbel/integer/from-text "128512"))))))
=> t
```

```rbel example=compact-association-lookup
(let needle (rbel/integer/from-text "128512")
  (second (get needle (list (list (rbel/integer/from-text "128512") 'found)))))
=> found
```
