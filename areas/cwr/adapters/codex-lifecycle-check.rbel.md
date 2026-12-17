# Codex model lifecycle check

Two exchanges must each stop their server. A failed receive must also stop it
and preserve the error, so a later exchange can start cleanly.

```rbel code=check
(namespace nil)
(require "codex-app-server.rbel.md")
(require "codex-model.rbel.md")
(require "mocks/codex-app-server.rbel.md")
(require "~@/areas/rbel/mocks.rbel.md")
(set check/codex-stops 0)
(let results
  (mocks/with ((codex-app-server/start mocks/codex-start)
               (codex-app-server/stop (function () (set check/codex-stops (+ check/codex-stops 1))))
               (codex-app-server/send mocks/codex-send)
               (codex-app-server/receive mocks/codex-receive))
    (list (codex-app-server/model-turn nil "first" "test")
          (codex-app-server/model-turn nil "second" "test")
          (try problem
            (mocks/with ((codex-app-server/receive (function (deadline) (error 'simulated))))
              (codex-app-server/model-turn nil "failure" "test"))
            problem 'unexpected-success)
          (codex-app-server/model-turn nil "after failure" "test")))
  (if (not (= results '("Fictional finding: benchmark improvement example."
                        "Fictional finding: benchmark improvement example."
                        simulated
                        "Fictional finding: benchmark improvement example.")))
      (error 'codex-lifecycle-result-failed)))
(if (not (= check/codex-stops 4)) (error 'codex-lifecycle-cleanup-failed))
(rbel/write-text (append "codex-lifecycle-passed" (list \lf)) rbel/stdout)
```
