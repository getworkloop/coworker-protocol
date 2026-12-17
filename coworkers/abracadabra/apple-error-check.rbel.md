# Apple adapter error cleanup

```rbel code=check
(namespace nil)
(require "host.rbel.md")
(set apple/timeout-seconds 1)
(try problem (apple/turn "test" "test" "test")
  (if apple/server (error 'host-not-cleaned))
  (error 'expected-failure))
(rbel/write-text "error-cleanup-passed
" rbel/stdout)
```
