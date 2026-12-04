# Frozen measured equality screen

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

```rbel id=whole-count-original-5 example timing=closure calls=100
(rbel/whole-count (lit num (+ (t t t t t) (t)) (+ nil (t))))
=> ((t t t t t))
```

```rbel id=whole-count-original-18 example timing=closure calls=100
(rbel/whole-count (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
=> ((t t t t t t t t t t t t t t t t t t))
```
