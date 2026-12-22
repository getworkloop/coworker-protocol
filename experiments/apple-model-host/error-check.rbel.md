# Apple adapter cleanup

The fake host normally returns `"ok"`. When a reply fails, the adapter
must close the host before handing the error to the caller. Check the
specific error so a missing executable cannot count as a passing test.

```rbel code=check
(namespace nil)
(require "apple.rbel.md")
(let mode (rbel/getenv "APPLE_FAKE_MODE")
  (let expected (if (= mode "ok") nil
                    (= mode "wrong-id") 'apple-response-id-mismatch
                    (= mode "timeout") 'apple-timeout
                    (= mode "malformed") (text-to-symbol "invalid JSON: invalid JSON literal")
                    (error 'unknown-fake-mode))
    (when (= mode "timeout") (set apple/timeout-seconds 1))
    (try result (apple/turn "test" "test" "test")
      (do (unless (and expected (identical? result expected)) (error result))
          (when apple/server (error 'host-not-cleaned)))
      (do (apple/shutdown)
          (when expected (error 'expected-failure))
          (unless (= result "ok") (error 'unexpected-reply))))))
(rbel/write-text (append "cleanup-passed" (list \lf)) rbel/stdout)
```
