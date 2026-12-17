# Prepared original private whole-count legs

```rbel id=whole-count-original-5 example timing=closure calls=100
(rbel/whole-count (lit num (+ (t t t t t) (t)) (+ nil (t))))
=> ((t t t t t))
```

```rbel id=extract-unary-5 example timing=closure calls=100
((fn (n) (cadr (caddr n))) (lit num (+ (t t t t t) (t)) (+ nil (t))))
=> (t t t t t)
```

```rbel id=finite-spine-same-unary-5 example timing=closure calls=100
((let n (lit num (+ (t t t t t) (t)) (+ nil (t)))
  (let u (cadr (caddr n))
    (fn () (rbel/finite-spine u u)))))
=> t
```

```rbel id=proper-unary-5 example timing=closure calls=100
((let n (lit num (+ (t t t t t) (t)) (+ nil (t)))
  (let u (cadr (caddr n))
    (fn () (proper u)))))
=> t
```

```rbel id=all-identity-inline-callback-5 example timing=closure calls=100
((let n (lit num (+ (t t t t t) (t)) (+ nil (t)))
  (let u (cadr (caddr n))
    (fn () (all [id _ t] u)))))
=> t
```

```rbel id=all-identity-prepared-callback-5 example timing=closure calls=100
((let n (lit num (+ (t t t t t) (t)) (+ nil (t)))
  (let u (cadr (caddr n))
    (let callback [id _ t]
      (fn () (all callback u))))))
=> t
```

```rbel id=reconstruct-litnum-from-unary-5 example timing=closure calls=100
((let n (lit num (+ (t t t t t) (t)) (+ nil (t)))
  (let u (cadr (caddr n))
    (fn () (litnum (list '+ u i1))))))
=> (lit num (+ (t t t t t) (t)) (+ nil (t)))
```

```rbel id=equal-input-to-prepared-reconstruction-5 example timing=closure calls=100
((let n (lit num (+ (t t t t t) (t)) (+ nil (t)))
  (let u (cadr (caddr n))
    (let rebuilt (litnum (list '+ u i1))
      (if (and (no (id n rebuilt))
               (id u (cadr (caddr rebuilt)))
               (id (caddr (caddr rebuilt)) i1)
               (id (car (cdr (cdr (cdr rebuilt)))) srzero))
          (fn () (= n rebuilt))
          (err 'unexpected-number-reconstruction-sharing))))))
=> t
```

```rbel id=whole-count-original-18 example timing=closure calls=100
(rbel/whole-count (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
=> ((t t t t t t t t t t t t t t t t t t))
```

```rbel id=extract-unary-18 example timing=closure calls=100
((fn (n) (cadr (caddr n))) (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
=> (t t t t t t t t t t t t t t t t t t)
```

```rbel id=finite-spine-same-unary-18 example timing=closure calls=100
((let n (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
  (let u (cadr (caddr n))
    (fn () (rbel/finite-spine u u)))))
=> t
```

```rbel id=proper-unary-18 example timing=closure calls=100
((let n (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
  (let u (cadr (caddr n))
    (fn () (proper u)))))
=> t
```

```rbel id=all-identity-inline-callback-18 example timing=closure calls=100
((let n (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
  (let u (cadr (caddr n))
    (fn () (all [id _ t] u)))))
=> t
```

```rbel id=all-identity-prepared-callback-18 example timing=closure calls=100
((let n (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
  (let u (cadr (caddr n))
    (let callback [id _ t]
      (fn () (all callback u))))))
=> t
```

```rbel id=reconstruct-litnum-from-unary-18 example timing=closure calls=100
((let n (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
  (let u (cadr (caddr n))
    (fn () (litnum (list '+ u i1))))))
=> (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=equal-input-to-prepared-reconstruction-18 example timing=closure calls=100
((let n (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
  (let u (cadr (caddr n))
    (let rebuilt (litnum (list '+ u i1))
      (if (and (no (id n rebuilt))
               (id u (cadr (caddr rebuilt)))
               (id (caddr (caddr rebuilt)) i1)
               (id (car (cdr (cdr (cdr rebuilt)))) srzero))
          (fn () (= n rebuilt))
          (err 'unexpected-number-reconstruction-sharing))))))
=> t
```

