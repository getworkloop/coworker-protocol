# Prepared public calls with identical dynamic bindings

```rbel id=public-inc-locked-0 example timing=closure calls=100
((let callable (cdr (get 'inc globe id))
   (let arguments (list (lit num (+ nil (t)) (+ nil (t))))
     (let handler (list 'lit 'clo nil '(message) ''caught)
       (let stack
            (list (list (list smark 'bind (cons 'err handler)) nil)
                  (list (list smark 'bind (cons 'lock t)) nil))
         (let machine (list nil globe)
           (fn () (applyf callable arguments nil stack nil machine))))))))
=> (lit num (+ (t) (t)) (+ nil (t)))
```

```rbel id=public-identity-control-locked-0 example timing=closure calls=100
((let callable (list 'lit 'clo nil '(value) 'value)
   (let arguments (list (lit num (+ nil (t)) (+ nil (t))))
     (let handler (list 'lit 'clo nil '(message) ''caught)
       (let stack
            (list (list (list smark 'bind (cons 'err handler)) nil)
                  (list (list smark 'bind (cons 'lock t)) nil))
         (let machine (list nil globe)
           (fn () (applyf callable arguments nil stack nil machine))))))))
=> (lit num (+ nil (t)) (+ nil (t)))
```

```rbel id=public-inc-locked-7 example timing=closure calls=100
((let callable (cdr (get 'inc globe id))
   (let arguments (list (lit num (+ (t t t t t t t) (t)) (+ nil (t))))
     (let handler (list 'lit 'clo nil '(message) ''caught)
       (let stack
            (list (list (list smark 'bind (cons 'err handler)) nil)
                  (list (list smark 'bind (cons 'lock t)) nil))
         (let machine (list nil globe)
           (fn () (applyf callable arguments nil stack nil machine))))))))
=> (lit num (+ (t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=public-identity-control-locked-7 example timing=closure calls=100
((let callable (list 'lit 'clo nil '(value) 'value)
   (let arguments (list (lit num (+ (t t t t t t t) (t)) (+ nil (t))))
     (let handler (list 'lit 'clo nil '(message) ''caught)
       (let stack
            (list (list (list smark 'bind (cons 'err handler)) nil)
                  (list (list smark 'bind (cons 'lock t)) nil))
         (let machine (list nil globe)
           (fn () (applyf callable arguments nil stack nil machine))))))))
=> (lit num (+ (t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=public-inc-locked-31 example timing=closure calls=100
((let callable (cdr (get 'inc globe id))
   (let arguments (list (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
     (let handler (list 'lit 'clo nil '(message) ''caught)
       (let stack
            (list (list (list smark 'bind (cons 'err handler)) nil)
                  (list (list smark 'bind (cons 'lock t)) nil))
         (let machine (list nil globe)
           (fn () (applyf callable arguments nil stack nil machine))))))))
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

```rbel id=public-identity-control-locked-31 example timing=closure calls=100
((let callable (list 'lit 'clo nil '(value) 'value)
   (let arguments (list (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t))))
     (let handler (list 'lit 'clo nil '(message) ''caught)
       (let stack
            (list (list (list smark 'bind (cons 'err handler)) nil)
                  (list (list smark 'bind (cons 'lock t)) nil))
         (let machine (list nil globe)
           (fn () (applyf callable arguments nil stack nil machine))))))))
=> (lit num (+ (t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t t) (t)) (+ nil (t)))
```

