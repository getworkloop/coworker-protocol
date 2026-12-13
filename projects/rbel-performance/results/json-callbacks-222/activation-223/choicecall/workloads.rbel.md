# Repeated branch use with prepared closure arguments

Read a captured symbol through both operand choices. Confirm branch,
operand and live argument resolution, including a result consumed by
the second operation.

```rbel id=repeat-branch-return example timing=closure calls=8000
(((rbel-closure (fallback)
   (rbel-closure (flag expected)
     (id (rbel-branch flag expected fallback) expected)))
  (quote empty))
 t (quote found))
=> t
```

```rbel id=repeat-branch-fallback example timing=closure calls=8000
(((rbel-closure (fallback)
   (rbel-closure (flag expected)
     (id (rbel-branch flag expected fallback) fallback)))
  (quote empty))
 nil (quote found))
=> t
```

```rbel id=repeat-branch-lookup example timing=closure calls=1000
(((rbel-closure (key)
   (rbel-closure (row)
     (id (rbel-branch (id (car row) key) (cdr row) nil) 'value)))
  (quote lookup))
 (quote (lookup . value)))
=> t
```
