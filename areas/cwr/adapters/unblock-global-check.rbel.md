# Simulated Codex exchange through CWR

Pending while the Abracadabra prototype setup is disabled.

Run this check in a dedicated RBel process: it replaces the app-server functions
for the lifetime of that process. It runs the real in-memory CWR conversation
and response adapter with a fake decoded app-server boundary. The fake neither
starts Codex nor exercises JSON decoding or transport.

```rbel pending=check
(load "../../../coworkers/abracadabra/proposal-prototype.rbel.md")
(load "codex-model.rbel.md")
(load "mocks/codex-app-server.rbel.md")
(set codex-app-server/start mocks/codex-start)
(set codex-app-server/stop mocks/codex-stop)
(set codex-app-server/send mocks/codex-send)
(set codex-app-server/receive mocks/codex-receive)
(let responses
  (let conversation (abracadabra/open codex-app-server/model-turn)
    (list (abracadabra/propose conversation "Please review The New Stack benchmark.")
          (abracadabra/propose conversation "Explain the proposed improvement.")))
  (if (no (= responses '("Fictional finding: benchmark improvement example."
                          "Fictional finding: benchmark improvement example.")))
      (err 'wrong-codex-replies)))
(if (no (= (map (fn (request) (record/get request "method"))
                (rev mocks/codex-requests))
           '("initialize" "initialized" "thread/start" "turn/start"
             "initialize" "initialized" "thread/start" "turn/start")))
    (err 'wrong-codex-requests))
(def check/contains (text part)
  (if (begins text part) t
      text (check/contains (cdr text) part)
      nil))
(withs (request (car mocks/codex-requests)
        params (record/get request "params")
        input (car (record/get params "input"))
        text (record/get input "text"))
  (if (no (and (= (record/get params "threadId") "mock-thread")
               (check/contains text "Please review The New Stack benchmark.")
               (check/contains text "Fictional finding: benchmark improvement example.")
               (check/contains text "Explain the proposed improvement.")))
      (err 'missing-cwr-message)))
(rbel/write-text (append "codex-cwr-exchange-passed" (list \lf)) rbel/stdout)
```
