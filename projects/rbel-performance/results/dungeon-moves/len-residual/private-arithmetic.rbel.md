# Prepared unchanged private addition pipeline

```rbel id=private-plus-no-operands example timing=closure calls=100
(+)
=> (lit num (+ nil (t)) (+ nil (t)))
```

```rbel id=private-plus-two-0 example timing=closure calls=100
(+ (lit num (+ nil (t)) (+ nil (t))) (lit num (+ (t) (t)) (+ nil (t))))
=> (lit num (+ (t) (t)) (+ nil (t)))
```

```rbel id=private-plus-one-0 example timing=closure calls=100
(+ (lit num (+ nil (t)) (+ nil (t))))
=> (lit num (+ nil (t)) (+ nil (t)))
```

```rbel id=private-cadd-0-one example timing=closure calls=100
(c+ '((+ nil (t)) (+ nil (t))) '((+ (t) (t)) (+ nil (t))))
=> ((+ (t) (t)) (+ nil (t)))
```

```rbel id=private-cadd-0-zero example timing=closure calls=100
(c+ '((+ nil (t)) (+ nil (t))) '((+ nil (t)) (+ nil (t))))
=> ((+ nil (t)) (+ nil (t)))
```

```rbel id=private-sradd-0-one example timing=closure calls=100
(sr+ '(+ nil (t)) '(+ (t) (t)))
=> (+ (t) (t))
```

```rbel id=private-sradd-0-zero example timing=closure calls=100
(sr+ '(+ nil (t)) '(+ nil (t)))
=> (+ nil (t))
```

```rbel id=private-radd-0-one example timing=closure calls=100
(r+ '(nil (t)) '((t) (t)))
=> ((t) (t))
```

```rbel id=private-radd-0-zero example timing=closure calls=100
(r+ '(nil (t)) '(nil (t)))
=> (nil (t))
```

```rbel id=private-buildnum-0 example timing=closure calls=100
(buildnum '(+ nil (t)) '(+ nil (t)))
=> (lit num (+ nil (t)) (+ nil (t)))
```

```rbel id=private-simplify-unit-0 example timing=closure calls=100
(simplify '(+ nil (t)))
=> (+ nil (t))
```

```rbel id=private-imul-0-right-unit example timing=closure calls=100
(i* 'nil '(t))
=> nil
```

```rbel id=private-imul-0-left-unit example timing=closure calls=100
(i* '(t) 'nil)
=> nil
```

```rbel id=private-iadd-0-one example timing=closure calls=100
(i+ 'nil '(t))
=> (t)
```

```rbel id=private-iadd-0-zero example timing=closure calls=100
(i+ 'nil 'nil)
=> nil
```

```rbel id=private-unit-quotient-1 example timing=closure calls=100
(rbel/unit-quotient '(t))
=> (t)
```

```rbel id=private-plus-two-7 example timing=closure calls=100
(+ (lit num (+ (t t t t t t t) (t)) (+ nil (t))) (lit num (+ (t) (t)) (+ nil (t))))
=> (lit num (+ (t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-plus-one-7 example timing=closure calls=100
(+ (lit num (+ (t t t t t t t) (t)) (+ nil (t))))
=> (lit num (+ (t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-cadd-7-one example timing=closure calls=100
(c+ '((+ (t t t t t t t) (t)) (+ nil (t))) '((+ (t) (t)) (+ nil (t))))
=> ((+ (t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-cadd-7-zero example timing=closure calls=100
(c+ '((+ (t t t t t t t) (t)) (+ nil (t))) '((+ nil (t)) (+ nil (t))))
=> ((+ (t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-sradd-7-one example timing=closure calls=100
(sr+ '(+ (t t t t t t t) (t)) '(+ (t) (t)))
=> (+ (t t t t t t t t) (t))
```

```rbel id=private-sradd-7-zero example timing=closure calls=100
(sr+ '(+ (t t t t t t t) (t)) '(+ nil (t)))
=> (+ (t t t t t t t) (t))
```

```rbel id=private-radd-7-one example timing=closure calls=100
(r+ '((t t t t t t t) (t)) '((t) (t)))
=> ((t t t t t t t t) (t))
```

```rbel id=private-radd-7-zero example timing=closure calls=100
(r+ '((t t t t t t t) (t)) '(nil (t)))
=> ((t t t t t t t) (t))
```

```rbel id=private-buildnum-7 example timing=closure calls=100
(buildnum '(+ (t t t t t t t) (t)) '(+ nil (t)))
=> (lit num (+ (t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-simplify-unit-7 example timing=closure calls=100
(simplify '(+ (t t t t t t t) (t)))
=> (+ (t t t t t t t) (t))
```

```rbel id=private-imul-7-right-unit example timing=closure calls=100
(i* '(t t t t t t t) '(t))
=> (t t t t t t t)
```

```rbel id=private-imul-7-left-unit example timing=closure calls=100
(i* '(t) '(t t t t t t t))
=> (t t t t t t t)
```

```rbel id=private-iadd-7-one example timing=closure calls=100
(i+ '(t t t t t t t) '(t))
=> (t t t t t t t t)
```

```rbel id=private-iadd-7-zero example timing=closure calls=100
(i+ '(t t t t t t t) 'nil)
=> (t t t t t t t)
```

```rbel id=private-unit-quotient-8 example timing=closure calls=100
(rbel/unit-quotient '(t t t t t t t t))
=> (t t t t t t t t)
```

```rbel id=private-plus-two-31 example timing=closure calls=100
(+ (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))) (lit num (+ (t) (t)) (+ nil (t))))
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-plus-one-31 example timing=closure calls=100
(+ (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-cadd-31-one example timing=closure calls=100
(c+ '((+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))) '((+ (t) (t)) (+ nil (t))))
=> ((+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-cadd-31-zero example timing=closure calls=100
(c+ '((+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))) '((+ nil (t)) (+ nil (t))))
=> ((+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-sradd-31-one example timing=closure calls=100
(sr+ '(+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) '(+ (t) (t)))
=> (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t))
```

```rbel id=private-sradd-31-zero example timing=closure calls=100
(sr+ '(+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) '(+ nil (t)))
=> (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t))
```

```rbel id=private-radd-31-one example timing=closure calls=100
(r+ '((t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) '((t) (t)))
=> ((t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t))
```

```rbel id=private-radd-31-zero example timing=closure calls=100
(r+ '((t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) '(nil (t)))
=> ((t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t))
```

```rbel id=private-buildnum-31 example timing=closure calls=100
(buildnum '(+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) '(+ nil (t)))
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=private-simplify-unit-31 example timing=closure calls=100
(simplify '(+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)))
=> (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t))
```

```rbel id=private-imul-31-right-unit example timing=closure calls=100
(i* '(t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) '(t))
=> (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t)
```

```rbel id=private-imul-31-left-unit example timing=closure calls=100
(i* '(t) '(t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t))
=> (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t)
```

```rbel id=private-iadd-31-one example timing=closure calls=100
(i+ '(t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) '(t))
=> (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t)
```

```rbel id=private-iadd-31-zero example timing=closure calls=100
(i+ '(t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) 'nil)
=> (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t)
```

```rbel id=private-unit-quotient-32 example timing=closure calls=100
(rbel/unit-quotient '(t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t))
=> (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t)
```

```rbel id=private-buildnum-one example timing=closure calls=100
(buildnum '(+ (t) (t)) '(+ nil (t)))
=> (lit num (+ (t) (t)) (+ nil (t)))
```

```rbel id=private-simplify-unit-one example timing=closure calls=100
(simplify '(+ (t) (t)))
=> (+ (t) (t))
```

