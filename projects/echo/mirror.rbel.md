# Mirror

Mirror reverses the order of characters. Send `Hello` to Mirror in the
[console](README.md) and look for `olleH`. The capital H moves to the
end and keeps its case.

```rbel code=mirror
(namespace nil)
(define-function mirror-transform (text) (reverse text))
```
