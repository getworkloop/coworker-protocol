# One-byte text file read

Read one ASCII byte through the same public reader and check the exact string.

```rbel id=read-text-single-byte example
(std/io/read-text "areas/rbel/benchmark-fixtures/read-text-one.txt")
=> "T"
```
