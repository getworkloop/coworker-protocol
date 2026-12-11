# Codex conversation response

Each call starts and initializes an app server, then starts a fresh Codex thread.
The caller supplies the conversation history in the prompt. The adapter collects
completed assistant messages until the matching turn completes; notifications
can arrive before the turn-start response. It stops the server after success or
failure. Calls must be sequential because the app-server connection is shared;
server requests are not handled yet.

`codex-app-server/reusing-model-turn` instead keeps the initialized server for
sequential calls, while still starting a fresh thread per turn. Stop it with
`codex-app-server/stop-model` when finished. A failed turn stops the server;
the next call starts and initializes another one.

```rbel code=codex-model
(load "codex-app-server.rbel.md")
(def codex-app-server/await-text (thread-id request-id)
  (with (turn-id nil completions nil messages nil completed nil
         deadline (rbel/deadline 300))
    (while (no completed)
      (let message (codex-app-server/receive deadline)
        (with (method (std/field message "method")
               id (std/field message "id")
               params (std/field message "params"))
          (if (and method id) (err 'codex-server-request-unhandled)
              (and id (= id request-id))
                (do (set turn-id (std/field (std/field (std/field message "result") "turn") "id"))
                    (if (no turn-id) (err 'codex-turn-start-failed)))
              (and (= (std/field params "threadId") thread-id)
                   (= method "item/completed"))
                (set messages (cons (list (std/field params "turnId")
                                          (std/field params "item")) messages))
              (and (= (std/field params "threadId") thread-id)
                   (= method "turn/completed"))
                (set completions (cons (std/field params "turn") completions)))))
      (if turn-id
          (set completed (car (some (fn (turn) (= (std/field turn "id") turn-id)) completions)))))
    (if (no (= (std/field completed "status") "completed")) (err 'codex-turn-failed))
    (let entry (car (some (fn (entry)
                       (let item (cadr entry)
                         (and (= (car entry) turn-id)
                              (= (std/field item "type") "agentMessage")
                              (no (= (std/field item "phase") "commentary"))
                              (std/field item "text")))) messages))
      (if (no entry) (err 'codex-missing-assistant-message))
      (std/field (cadr entry) "text"))))

(def codex-app-server/model-turn (key prompt instructions)
  (eif result
    (do (codex-app-server/start)
        (codex-app-server/initialize)
        (withs (thread (codex-app-server/start-thread)
                thread-id (std/field (std/field thread "thread") "id"))
          (if (no thread-id) (err 'codex-missing-thread-id))
          (codex-app-server/await-text thread-id
            (codex-app-server/start-turn thread-id (append instructions (list \lf) prompt)))))
    (do (safe (codex-app-server/stop)) (err result))
    (do (codex-app-server/stop) result)))

(if (no (get 'codex-app-server/initialized-model-server globe id))
    (set codex-app-server/initialized-model-server nil))

(def codex-app-server/stop-model ()
  (set codex-app-server/initialized-model-server nil)
  (codex-app-server/stop))

(def codex-app-server/reusing-model-turn (key prompt instructions)
  (eif result
    (let server (codex-app-server/start)
      (if (no (id server codex-app-server/initialized-model-server))
          (do (codex-app-server/initialize)
              (set codex-app-server/initialized-model-server server)))
      (withs (thread (codex-app-server/start-thread)
              thread-id (std/field (std/field thread "thread") "id"))
        (if (no thread-id) (err 'codex-missing-thread-id))
        (codex-app-server/await-text thread-id
          (codex-app-server/start-turn thread-id (append instructions (list \lf) prompt)))))
    (do (safe (codex-app-server/stop-model)) (err result))
    result))
```
