```rbel id=bootstrap-or-builder example timing=closure calls=10000
(bootstrap-or-form 'first '(or second third))
=> ((fn (value next) (if value value (next))) first (fn nil (or second third)))
```
