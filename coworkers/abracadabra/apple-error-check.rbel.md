# Apple adapter error cleanup

```rbel code=check
(load "proposal.rbel.md")
(set apple/timeout-seconds 1)
(eif problem (apple/turn "test" "test" "test")
  (if apple/server (err 'host-not-cleaned))
  (err 'expected-failure))
(rbel/write-text "error-cleanup-passed
" rbel/stdout)
```
