# Local coworkers

The [console](README.md) needs names for both workers before it can
address a request. This pack registers [Echo](echo.rbel.md) and
[Mirror](mirror.rbel.md) together. Each worker supplies its own text
transformation.

```rbel code=pack
(namespace nil)
(set project/names '(echo mirror))
(set project/pack (runner/pack 'echo-pack project/names))
```
