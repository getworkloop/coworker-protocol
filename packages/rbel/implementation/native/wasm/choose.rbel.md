# Choosing on truth

This one-argument function returns `nil` for an empty input and `t`
for any other value. The small Wasm compiler takes the function literal
as its input.

```rbel code
(fn (x) (if x 't 'nil))
```

```rbel example
((fn (x) (if x 't 'nil)) nil)
=>
nil

((fn (x) (if x 't 'nil)) 'ready)
=>
t
```
