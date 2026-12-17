# Prepared public calls with identical dynamic bindings

```rbel id=public-inc-locked-0 example timing=closure calls=100
((let callable (cdr (get 'inc globe id))
   (let arguments (list 0)
     (let handler (list 'lit 'clo nil '(message) ''unexpected-handler)
       (let stack
            (list (list (list smark 'bind (cons 'err handler)) nil)
                  (list (list smark 'bind (cons 'lock t)) nil))
         (let machine (list nil globe)
           (fn () (applyf callable arguments nil stack nil machine))))))))
=> 1
```

```rbel id=public-identity-control-locked-0 example timing=closure calls=100
((let callable (list 'lit 'clo nil '(value) 'value)
   (let arguments (list 0)
     (let handler (list 'lit 'clo nil '(message) ''unexpected-handler)
       (let stack
            (list (list (list smark 'bind (cons 'err handler)) nil)
                  (list (list smark 'bind (cons 'lock t)) nil))
         (let machine (list nil globe)
           (fn () (applyf callable arguments nil stack nil machine))))))))
=> 0
```

```rbel id=public-inc-locked-7 example timing=closure calls=100
((let callable (cdr (get 'inc globe id))
   (let arguments (list 7)
     (let handler (list 'lit 'clo nil '(message) ''unexpected-handler)
       (let stack
            (list (list (list smark 'bind (cons 'err handler)) nil)
                  (list (list smark 'bind (cons 'lock t)) nil))
         (let machine (list nil globe)
           (fn () (applyf callable arguments nil stack nil machine))))))))
=> 8
```

```rbel id=public-identity-control-locked-7 example timing=closure calls=100
((let callable (list 'lit 'clo nil '(value) 'value)
   (let arguments (list 7)
     (let handler (list 'lit 'clo nil '(message) ''unexpected-handler)
       (let stack
            (list (list (list smark 'bind (cons 'err handler)) nil)
                  (list (list smark 'bind (cons 'lock t)) nil))
         (let machine (list nil globe)
           (fn () (applyf callable arguments nil stack nil machine))))))))
=> 7
```

```rbel id=public-inc-locked-31 example timing=closure calls=100
((let callable (cdr (get 'inc globe id))
   (let arguments (list 31)
     (let handler (list 'lit 'clo nil '(message) ''unexpected-handler)
       (let stack
            (list (list (list smark 'bind (cons 'err handler)) nil)
                  (list (list smark 'bind (cons 'lock t)) nil))
         (let machine (list nil globe)
           (fn () (applyf callable arguments nil stack nil machine))))))))
=> 32
```

```rbel id=public-identity-control-locked-31 example timing=closure calls=100
((let callable (list 'lit 'clo nil '(value) 'value)
   (let arguments (list 31)
     (let handler (list 'lit 'clo nil '(message) ''unexpected-handler)
       (let stack
            (list (list (list smark 'bind (cons 'err handler)) nil)
                  (list (list smark 'bind (cons 'lock t)) nil))
         (let machine (list nil globe)
           (fn () (applyf callable arguments nil stack nil machine))))))))
=> 31
```

