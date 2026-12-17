# Trace one live Codex exchange

This diagnostic records message stages without printing their contents. It
uses the regular adapter and substitutes an instrumented receive function so
that reading a line and decoding it are distinguishable.

```rbel code=probe
(namespace nil)
(require "codex.rbel.md")
(require "codex-model.rbel.md")
(define-function codex-probe/trace (stage)
  (rbel/write-text (append "CODEX_PROBE " stage (list \lf)) rbel/stderr))
(let real-send codex-app-server/send
  (dyn codex-app-server/send
       (function (message)
         (codex-probe/trace (append "send " (record/get message "method")))
         (real-send message)
         (codex-probe/trace "sent"))
    (dyn codex-app-server/receive
         (function (deadline)
           (codex-probe/trace "read-start")
           (let line (subprocess/read-line (second codex-app-server/server) deadline)
             (codex-probe/trace "read-done")
             (if (identical? line 'timeout) (error 'codex-app-server-timed-out)
                 (not line) (error 'codex-app-server-closed))
             (codex-probe/trace "decode-start")
             (let message (std/json/decode line)
               (codex-probe/trace "decode-done")
               message)))
      (do (codex-probe/trace "model-start")
          (let reply (codex-app-server/model-turn nil "Reply with exactly READY." "You are a helpful assistant. Do not use tools.")
            (codex-probe/trace "model-done")
            (rbel/write-text (append "Reply: " reply (list \lf)) rbel/stdout))))))
```
