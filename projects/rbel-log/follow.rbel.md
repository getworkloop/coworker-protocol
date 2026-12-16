# Wait for a greeting

Start before or after the writer. Both paths return the first record.

```rbel code=receive
(rbel/write-text (to-text (log/follow "log" 0)) rbel/stdout)
(rbel/write-text (list \lf) rbel/stdout)
```
