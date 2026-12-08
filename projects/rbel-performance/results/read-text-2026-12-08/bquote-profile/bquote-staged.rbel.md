```rbel code
(def rbel-probe-stage (form)
  (if (atom form) form
      (in (car form) 'quote 'lit) form
      (id (car form) 'bquote) (apply (caddr bquote) (list (cadr form)))
      (cons (rbel-probe-stage (car form)) (rbel-probe-stage (cdr form)))))
(def rbel-probe-rewrap (m)
  (let f (caddr m)
    (list 'lit 'mac (list 'lit 'clo (caddr f) (cadr (cddr f)) (rbel-probe-stage (car (cddr (cddr f))))))))
(set push (rbel-probe-rewrap push)
     zap (rbel-probe-rewrap zap)
     letu (rbel-probe-rewrap letu)
     case (rbel-probe-rewrap case))
```

```rbel id=bquote-push-8 example
(let acc nil (do (map (fn (x) (push x acc)) "Text fil") (rev acc)))
=> "Text fil"
```

```rbel id=bquote-set-8 example
(let acc nil (do (map (fn (x) (set acc (cons x acc))) "Text fil") (rev acc)))
=> "Text fil"
```
