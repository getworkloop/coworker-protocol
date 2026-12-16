# Live Codex exchange through CWR

Pending while the Abracadabra prototype setup is disabled.

Run this manually to exercise a real Codex app server. The review concerns an
existing benchmark; if Codex cannot locate it, it should say so.

```rbel pending=live
(require "~@/coworkers/abracadabra/proposal-prototype.rbel.md")
(require "codex-model.rbel.md")
(set abracadabra/trace t)
(set abracadabra/prompt
  "You are a CWR coworker. Answer the request in the conversation. Be specific about evidence and do not invent findings. You may inspect local files. Do not modify files.")
(def codex-live/trace (stage)
  (rbel/write-text (append "CODEX_LIVE " stage (list \lf)) rbel/stderr))
(with (real-send codex-app-server/send real-receive codex-app-server/receive)
  (dyn codex-app-server/send
       (fn (message)
         (codex-live/trace (append "send " (to-text (record/get message "method"))))
         (real-send message)
         (codex-live/trace "sent"))
    (dyn codex-app-server/receive
         (fn (deadline)
           (codex-live/trace "receive-start")
           (let message (real-receive deadline)
             (codex-live/trace (append "received " (to-text (record/get message "method"))))
             message))
      (let conversation (abracadabra/open codex-app-server/model-turn)
        (let reply (abracadabra/propose conversation
            "Find the existing The New Stack benchmark, review it, and report useful findings and one concrete improvement. If you cannot find it, say so rather than guessing.")
          (rbel/write-text (append "CWR reply: " reply (list \lf)) rbel/stdout))))))
```
