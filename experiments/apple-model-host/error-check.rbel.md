# Apple adapter error cleanup

What happens to the server when a turn fails? This check gives the
adapter one second and expects the turn to fail. The adapter must
clear its server reference before the error reaches the caller.

```rbel code=check
(namespace nil)
(require "apple.rbel.md")
(set apple/timeout-seconds 1)
(try problem (apple/turn "test" "test" "test")
  (if apple/server (error 'host-not-cleaned))
  (error 'expected-failure))
(rbel/write-text "error-cleanup-passed
" rbel/stdout)
```
