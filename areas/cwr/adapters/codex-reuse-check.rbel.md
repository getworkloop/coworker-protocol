# Reusable Codex model lifecycle check

Sequential turns share initialization. A failed turn stops the server, and the
next turn initializes a fresh server. The mock does not start Codex.

```rbel code=check
(namespace nil)
(require "codex-app-server.rbel.md")
(require "codex-model.rbel.md")
(require "mocks/codex-app-server.rbel.md")
(require "~@/areas/rbel/mocks.rbel.md")
(set check/reuse-stops 0)
(mocks/with ((codex-app-server/start mocks/codex-start)
             (codex-app-server/stop (function () (set check/reuse-stops (+ check/reuse-stops 1))))
             (codex-app-server/send mocks/codex-send)
             (codex-app-server/receive mocks/codex-receive))
  (let replies
    (list (codex-app-server/reusing-model-turn nil "first" "test")
          (codex-app-server/reusing-model-turn nil "second" "test")
          (try problem
            (mocks/with ((codex-app-server/receive (function (deadline) (error 'simulated))))
              (codex-app-server/reusing-model-turn nil "failure" "test"))
            problem 'unexpected-success)
          (codex-app-server/reusing-model-turn nil "after failure" "test"))
    (if (not (= replies '("Fictional finding: benchmark improvement example."
                         "Fictional finding: benchmark improvement example."
                         simulated
                         "Fictional finding: benchmark improvement example.")))
        (error 'codex-reuse-results-failed)))
  (codex-app-server/stop-model))
(if (not (= check/reuse-stops 2)) (error 'codex-reuse-stop-failed))
(if (not (= (length (filter mocks/codex-requests
                       (function (request) (= (record/get request "method") "initialize")))) 2))
    (error 'codex-reuse-initialization-failed))
(rbel/write-text (append "codex-reuse-passed" (list \lf)) rbel/stdout)
```
