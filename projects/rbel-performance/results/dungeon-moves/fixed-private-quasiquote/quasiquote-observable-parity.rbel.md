# Fixed-size private quasiquote parity

```rbel id=quasiquote-preserves-spines-and-substitution example timing=closure calls=1
((rbel-closure (answer) answer)
 ((rbel-closure (item)
   ((rbel-closure (make)
      ((rbel-closure (first second)
         (list (id first second)
               (id (cdr first) (cdr second))
               (id (car first) 'prefix)
               (id (car second) 'prefix)
               (id (car (cdr first)) item)
               (id (car (cdr second)) item)
               (id (cdr (cdr first)) nil)
               (id (cdr (cdr second)) nil)))
       (make) (make)))
    (rbel-closure nil (quasiquote (prefix (unquote item))))))
  (list 'shared 'operand)))
=> (nil nil t t t t t t)
```

```rbel id=quasiquote-preserves-lexical-operator example timing=closure calls=1
((rbel-closure (answer) answer)
 ((rbel-closure (quasiquote)
    (quasiquote (prefix (unquote nonexisting))))
  (list 'lit 'mac (rbel-closure (template) '(quote rebound)))))
=> rebound
```

```rbel id=quasiquote-preserves-lexical-substitution example timing=closure calls=1
((rbel-closure (answer) answer)
 ((rbel-closure (item)
   ((rbel-closure (make)
      ((rbel-closure (item) (make)) 'changed))
    (rbel-closure nil (quasiquote (prefix (unquote item))))))
  'captured))
=> (prefix captured)
```

```rbel id=quasiquote-preserves-lexical-quote example timing=closure calls=1
((rbel-closure (answer) answer)
 ((rbel-closure (quote item)
    (quasiquote (prefix (unquote item))))
  (list 'lit 'mac (rbel-closure (form) '(cdr (lit . replacement))))
  'captured))
=> (replacement captured . replacement)
```

```rbel id=quasiquote-isolated-result-mutation example timing=closure calls=1
((rbel-closure (answer) answer)
 ((rbel-closure (item)
   ((rbel-closure (make)
      ((rbel-closure (first second)
         ((rbel-closure (write-first write-second result) result)
          (xar first 'changed)
          (xar (cdr first) 'also-changed)
          (list first second (make))))
       (make) (make)))
    (rbel-closure nil (quasiquote (prefix (unquote item))))))
  'captured))
=> ((changed also-changed) (prefix captured) (prefix captured))
```

```rbel id=quasiquote-effectful-fallback-runs-once example timing=closure calls=1
((rbel-closure (answer) answer)
 ((rbel-closure (state)
    ((rbel-closure (result)
       (list (id (car (cdr result)) (car state)) (car state)))
     (quasiquote (prefix (unquote (xar state (join 'once (car state))))))))
  (list nil)))
=> (t (once))
```
