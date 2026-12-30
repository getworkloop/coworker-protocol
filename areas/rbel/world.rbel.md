# Run a program in a fresh world

Describe a run with a named input, a list of requested capability names,
and a maximum number of UTF-8 bytes to return. The host decides which
combinations it allows and how many children it will launch.

```rbel code=description
(namespace world)
(define-function new (input grants max-bytes)
  (list input grants max-bytes))
(export new)
```

Keep the description and program alongside the reply so the parent can
compare runs after the children close. Use ordinary immutable-by-convention
lists here. Mutating a shared pair can also change a saved description.

```rbel code=run
(define-function run (description program)
  (let request (append (list program (first description)
                             (to-text (third description)))
                       (second description))
    (list description program (rbel/capability "world/run" request))))
(export run)
```

Inspecting a run returns a status and a text value or reason, without
launching another child. For example, a parent could evaluate
`(world/inspect (world/run (world/new "sample" nil 64) "echo"))`
and receive `("ok" "hello")`.

```rbel code=inspect
(define-function inspect (result)
  (third result))
(export inspect)
```

See the [TypeScript host](integrations/typescript/README.md#worlds)
for registration and limits. Use only trusted programs.
