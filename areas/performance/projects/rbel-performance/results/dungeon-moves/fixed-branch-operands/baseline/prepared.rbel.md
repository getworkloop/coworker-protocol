# Fixed-arity branch operands

The outer private closure has an ordinary symbol-headed body. Its argument
contains the branch so the branch takes ordinary evaluator entry.

```rbel id=private-branch-operands-true example timing=closure calls=100000
((rbel-closure nil (id (rbel-branch t t nil) t)))
=> t
```

```rbel id=private-branch-operands-false example timing=closure calls=100000
((rbel-closure nil (id (rbel-branch nil nil t) t)))
=> t
```

```rbel id=private-branch-operands-control example timing=closure calls=100000
((rbel-closure nil (id t t)))
=> t
```

```rbel id=private-branch-operands-compiled example timing=closure calls=100000
((rbel-closure nil (rbel-branch t t nil)))
=> t
```
