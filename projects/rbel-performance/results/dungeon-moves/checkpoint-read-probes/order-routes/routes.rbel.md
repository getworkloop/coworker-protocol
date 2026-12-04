# Prepared public and private checkpoint comparison routes

```rbel id=prepared-public-le-binary example timing=closure calls=100
((let callable (cdr (get '<= globe id))
  (let arguments (list (lit num (+ (t t t t t) (t)) (+ nil (t))) (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
    (let handler (list 'lit 'clo nil '(message) ''caught)
      (let stack (list (list (list smark 'bind (cons 'err handler)) nil)
                        (list (list smark 'bind (cons 'lock t)) nil))
        (let machine (list nil globe)
          (if (= (rbel/fast-library callable arguments stack globe) '(t)) (fn () (applyf callable arguments nil stack nil machine)) (err 'unexpected-comparison-bridge-decline))))))))
=> t
```

```rbel id=prepared-public-rest-identity-binary example timing=closure calls=100
((let callable (list 'lit 'clo nil 'args '(car args))
  (let arguments (list (lit num (+ (t t t t t) (t)) (+ nil (t))) (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
    (let handler (list 'lit 'clo nil '(message) ''caught)
      (let stack (list (list (list smark 'bind (cons 'err handler)) nil)
                        (list (list smark 'bind (cons 'lock t)) nil))
        (let machine (list nil globe)
          (fn () (applyf callable arguments nil stack nil machine))))))))
=> (lit num (+ (t t t t t) (t)) (+ nil (t)))
```

```rbel id=prepared-public-bridge-binary example timing=closure calls=100
((let callable (cdr (get '<= globe id))
  (let arguments (list (lit num (+ (t t t t t) (t)) (+ nil (t))) (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
    (let handler (list 'lit 'clo nil '(message) ''caught)
      (let stack (list (list (list smark 'bind (cons 'err handler)) nil)
                        (list (list smark 'bind (cons 'lock t)) nil))
        (let machine (list nil globe)
          (fn () (rbel/fast-library callable arguments stack globe))))))))
=> (t)
```

```rbel id=private-whole-le-binary example timing=closure calls=100
(rbel/whole-le (lit num (+ (t t t t t) (t)) (+ nil (t))) (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
=> (t)
```

```rbel id=prepared-public-le-ternary example timing=closure calls=100
((let callable (cdr (get '<= globe id))
  (let arguments (list (lit num (+ nil (t)) (+ nil (t))) (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))) (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
    (let handler (list 'lit 'clo nil '(message) ''caught)
      (let stack (list (list (list smark 'bind (cons 'err handler)) nil)
                        (list (list smark 'bind (cons 'lock t)) nil))
        (let machine (list nil globe)
          (if (= (rbel/fast-library callable arguments stack globe) '(t)) (fn () (applyf callable arguments nil stack nil machine)) (err 'unexpected-comparison-bridge-decline))))))))
=> t
```

```rbel id=prepared-public-rest-identity-ternary example timing=closure calls=100
((let callable (list 'lit 'clo nil 'args '(car (cdr args)))
  (let arguments (list (lit num (+ nil (t)) (+ nil (t))) (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))) (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
    (let handler (list 'lit 'clo nil '(message) ''caught)
      (let stack (list (list (list smark 'bind (cons 'err handler)) nil)
                        (list (list smark 'bind (cons 'lock t)) nil))
        (let machine (list nil globe)
          (fn () (applyf callable arguments nil stack nil machine))))))))
=> (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=prepared-public-bridge-ternary example timing=closure calls=100
((let callable (cdr (get '<= globe id))
  (let arguments (list (lit num (+ nil (t)) (+ nil (t))) (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))) (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
    (let handler (list 'lit 'clo nil '(message) ''caught)
      (let stack (list (list (list smark 'bind (cons 'err handler)) nil)
                        (list (list smark 'bind (cons 'lock t)) nil))
        (let machine (list nil globe)
          (fn () (rbel/fast-library callable arguments stack globe))))))))
=> (t)
```

```rbel id=private-whole-le-ternary example timing=closure calls=100
(rbel/whole-le (lit num (+ nil (t)) (+ nil (t))) (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))) (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
=> (t)
```

```rbel id=private-whole-count-5 example timing=closure calls=100
(rbel/whole-count (lit num (+ (t t t t t) (t)) (+ nil (t))))
=> ((t t t t t))
```

```rbel id=compiled-checked-real-part-5-fuel64 example timing=closure calls=100
((let value (lit num (+ (t t t t t) (t)) (+ nil (t)))
  (let fuel '(nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil)
    (let real (car (cdr (cdr value)))
      (if (id (rbel/checked-real-part value fuel) real)
          (fn () (rbel/checked-real-part value fuel))
          (err 'checked-real-part-lost-input-identity))))))
=> (+ (t t t t t) (t))
```

```rbel id=private-whole-count-18 example timing=closure calls=100
(rbel/whole-count (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
=> ((t t t t t t t t t t t t t t t t t t))
```

```rbel id=compiled-checked-real-part-18-fuel64 example timing=closure calls=100
((let value (lit num (+ (t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
  (let fuel '(nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil nil)
    (let real (car (cdr (cdr value)))
      (if (id (rbel/checked-real-part value fuel) real)
          (fn () (rbel/checked-real-part value fuel))
          (err 'checked-real-part-lost-input-identity))))))
=> (+ (t t t t t t t t t t t t t t t t t t) (t))
```

