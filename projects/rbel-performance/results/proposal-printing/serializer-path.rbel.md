# Serializer admission diagnostics

These private calls check the existing helper's supported shapes. They are
admission diagnostics, not substitutes for public `prs` timing. No definitions
are replaced and no model is invoked.

```rbel id=tree-helper-atoms example timing=closure
(rbel/fresh-readable-text '(a b))
=> "(a b)"
```

```rbel id=tree-helper-root-string example timing=closure
(rbel/fresh-readable-text "hi")
=> "\"hi\""
```

```rbel id=tree-helper-nested-string-declines example timing=closure
(rbel/fresh-readable-text '("hi"))
=> nil
```

```rbel id=prs-helper-root-string-declines example timing=closure
(rbel/prs-tree "hi")
=> nil
```
