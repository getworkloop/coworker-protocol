# Prepared private begins with the binding marker and explicit id comparator

```rbel id=begins-bind-marker-id example timing=closure calls=10000
(begins (list smark 'bind (cons 'v 'value)) (list smark 'bind) id)
=> t
```
