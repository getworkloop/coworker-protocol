# Encode an Echo reference

How much does the host spend turning a message reference into the text
stored in SQLite? The expected entry preserves the symbols and integer.

```rbel code=setup
(set ref '(graph message 42))
```

```rbel id=echo-encode-ref example calls=5
(rbel/capability "log/encode-entry" ref)
=> "[\"list\",[\"symbol\",\"graph\"],[\"symbol\",\"message\"],[\"integer\",\"42\"]]"
```
