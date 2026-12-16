# Write a greeting

On a new log the first append returns 1. Running this again on the same
file reports `stale` and leaves the original greeting intact.

```rbel code=send
(rbel/write-text (to-text (log/append "log" 0 '(message "hello"))) rbel/stdout)
(rbel/write-text (list \lf) rbel/stdout)
```
