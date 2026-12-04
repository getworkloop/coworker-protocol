# Prepared direct private fn transformers


```rbel id=host-expand-pattern-fn-one-direct example timing=closure calls=100
(host-expand-pattern-fn '(x) '(cons x nil))
=> (rbel-closure (x) (cons x nil))
```

```rbel id=bootstrap-expand-fn-one-direct example timing=closure calls=10000
(bootstrap-expand-fn '(x) '(cons x nil))
=> (rbel-closure (x) (cons x nil))
```

```rbel id=host-expand-pattern-fn-empty example timing=closure calls=100
((let parameters nil
   (let body '(cons x nil)
     (let proof (host-expand-pattern-fn parameters body)
       (if (and (id (car proof) 'rbel-closure)
                (id (cadr proof) parameters)
                (id (caddr proof) body)
                (no (cdr (cdr (cdr proof)))))
           (fn () (host-expand-pattern-fn parameters body))
           (err 'transformer-sharing-or-shape-failure))))))
=> (rbel-closure nil (cons x nil))
```

```rbel id=bootstrap-expand-fn-empty example timing=closure calls=100
((let parameters nil
   (let body '(cons x nil)
     (let proof (bootstrap-expand-fn parameters body)
       (if (and (id (car proof) 'rbel-closure)
                (id (cadr proof) parameters)
                (id (caddr proof) body)
                (no (cdr (cdr (cdr proof)))))
           (fn () (bootstrap-expand-fn parameters body))
           (err 'transformer-sharing-or-shape-failure))))))
=> (rbel-closure nil (cons x nil))
```

```rbel id=host-expand-pattern-fn-one example timing=closure calls=100
((let parameters '(x)
   (let body '(cons x nil)
     (let proof (host-expand-pattern-fn parameters body)
       (if (and (id (car proof) 'rbel-closure)
                (id (cadr proof) parameters)
                (id (caddr proof) body)
                (no (cdr (cdr (cdr proof)))))
           (fn () (host-expand-pattern-fn parameters body))
           (err 'transformer-sharing-or-shape-failure))))))
=> (rbel-closure (x) (cons x nil))
```

```rbel id=bootstrap-expand-fn-one example timing=closure calls=10000
((let parameters '(x)
   (let body '(cons x nil)
     (let proof (bootstrap-expand-fn parameters body)
       (if (and (id (car proof) 'rbel-closure)
                (id (cadr proof) parameters)
                (id (caddr proof) body)
                (no (cdr (cdr (cdr proof)))))
           (fn () (bootstrap-expand-fn parameters body))
           (err 'transformer-sharing-or-shape-failure))))))
=> (rbel-closure (x) (cons x nil))
```

```rbel id=host-expand-pattern-fn-two example timing=closure calls=100
((let parameters '(x y)
   (let body '(cons x nil)
     (let proof (host-expand-pattern-fn parameters body)
       (if (and (id (car proof) 'rbel-closure)
                (id (cadr proof) parameters)
                (id (caddr proof) body)
                (no (cdr (cdr (cdr proof)))))
           (fn () (host-expand-pattern-fn parameters body))
           (err 'transformer-sharing-or-shape-failure))))))
=> (rbel-closure (x y) (cons x nil))
```

```rbel id=bootstrap-expand-fn-two example timing=closure calls=100
((let parameters '(x y)
   (let body '(cons x nil)
     (let proof (bootstrap-expand-fn parameters body)
       (if (and (id (car proof) 'rbel-closure)
                (id (cadr proof) parameters)
                (id (caddr proof) body)
                (no (cdr (cdr (cdr proof)))))
           (fn () (bootstrap-expand-fn parameters body))
           (err 'transformer-sharing-or-shape-failure))))))
=> (rbel-closure (x y) (cons x nil))
```

```rbel id=host-expand-pattern-fn-dotted example timing=closure calls=100
((let parameters '(x . rest)
   (let body '(cons x nil)
     (let proof (host-expand-pattern-fn parameters body)
       (if (and (id (car proof) 'rbel-closure)
                (id (cadr proof) parameters)
                (id (caddr proof) body)
                (no (cdr (cdr (cdr proof)))))
           (fn () (host-expand-pattern-fn parameters body))
           (err 'transformer-sharing-or-shape-failure))))))
=> (rbel-closure (x . rest) (cons x nil))
```

```rbel id=bootstrap-expand-fn-dotted example timing=closure calls=100
((let parameters '(x . rest)
   (let body '(cons x nil)
     (let proof (bootstrap-expand-fn parameters body)
       (if (and (id (car proof) 'rbel-closure)
                (id (cadr proof) parameters)
                (id (caddr proof) body)
                (no (cdr (cdr (cdr proof)))))
           (fn () (bootstrap-expand-fn parameters body))
           (err 'transformer-sharing-or-shape-failure))))))
=> (rbel-closure (x . rest) (cons x nil))
```

```rbel id=host-expand-pattern-fn-rest example timing=closure calls=100
((let parameters 'args
   (let body '(cons x nil)
     (let proof (host-expand-pattern-fn parameters body)
       (if (and (id (car proof) 'rbel-closure)
                (id (cadr proof) parameters)
                (id (caddr proof) body)
                (no (cdr (cdr (cdr proof)))))
           (fn () (host-expand-pattern-fn parameters body))
           (err 'transformer-sharing-or-shape-failure))))))
=> (rbel-closure args (cons x nil))
```

```rbel id=bootstrap-expand-fn-rest example timing=closure calls=100
((let parameters 'args
   (let body '(cons x nil)
     (let proof (bootstrap-expand-fn parameters body)
       (if (and (id (car proof) 'rbel-closure)
                (id (cadr proof) parameters)
                (id (caddr proof) body)
                (no (cdr (cdr (cdr proof)))))
           (fn () (bootstrap-expand-fn parameters body))
           (err 'transformer-sharing-or-shape-failure))))))
=> (rbel-closure args (cons x nil))
```

```rbel id=host-expand-pattern-fn-destructuring example timing=closure calls=100
((let parameters '((x))
   (let body '(cons x nil)
     (let proof (host-expand-pattern-fn parameters body)
       (if (and (id (car proof) 'rbel-closure)
                (id (cadr proof) 'rbel/arguments)
                (host-pattern-contains body proof))
           (fn () (host-expand-pattern-fn parameters body))
           (err 'destructuring-body-sharing-failure))))))
=> (rbel-closure rbel/arguments (if (id (type rbel/arguments) 'pair) (if (id (type (car rbel/arguments)) 'pair) ((rbel-closure (x) (if (cdr (car rbel/arguments)) (err 'overargs) (if (cdr rbel/arguments) (err 'overargs) (cons x nil)))) (car (car rbel/arguments))) (err 'underargs)) (err 'underargs)))
```
