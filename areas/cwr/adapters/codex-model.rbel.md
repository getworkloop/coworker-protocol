# Codex conversation response

An optional fourth argument selects the model for this thread. Omit it
to use the app server default. Each call starts and initializes an app server, then starts a fresh Codex thread.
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
(namespace nil)
(load "codex-app-server.rbel.md")
(set codex-app-server/on-delta nil)
(def codex-app-server/await-text (thread-id request-id)
  (with (turn-id nil completions nil messages nil completed nil
         deadline (rbel/deadline 300))
    (while (no completed)
      (let message (codex-app-server/receive deadline)
        (with (method (record/get message "method")
               id (record/get message "id")
               params (record/get message "params"))
          (if (and method id) (err 'codex-server-request-unhandled)
              (and id (= id request-id))
                (do (set turn-id (record/get (record/get (record/get message "result") "turn") "id"))
                    (if (no turn-id) (err 'codex-turn-start-failed)))
              (and codex-app-server/on-delta turn-id
                   (= method "item/agentMessage/delta")
                   (= (record/get params "threadId") thread-id)
                   (= (record/get params "turnId") turn-id)
                   (record/get params "delta"))
                (codex-app-server/on-delta (record/get params "delta"))
              (and (= (record/get params "threadId") thread-id)
                   (= method "item/completed"))
                (set messages (cons (list (record/get params "turnId")
                                          (record/get params "item")) messages))
              (and (= (record/get params "threadId") thread-id)
                   (= method "turn/completed"))
                (set completions (cons (record/get params "turn") completions)))))
      (if turn-id
          (set completed (car (some (fn (turn) (= (record/get turn "id") turn-id)) completions)))))
    (if (no (= (record/get completed "status") "completed")) (err 'codex-turn-failed))
    (let entry (car (some (fn (entry)
                       (let item (cadr entry)
                         (and (= (car entry) turn-id)
                              (= (record/get item "type") "agentMessage")
                              (no (= (record/get item "phase") "commentary"))
                              (record/get item "text")))) messages))
      (if (no entry) (err 'codex-missing-assistant-message))
      (record/get (cadr entry) "text"))))

(def codex-app-server/model-turn (key prompt instructions (o model))
  (eif result
    (do (codex-app-server/start)
        (codex-app-server/initialize)
        (withs (thread (codex-app-server/start-thread model)
                thread-id (record/get (record/get thread "thread") "id"))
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

(def codex-app-server/reusing-model-turn (key prompt instructions (o model))
  (eif result
    (let server (codex-app-server/start)
      (if (no (id server codex-app-server/initialized-model-server))
          (do (codex-app-server/initialize)
              (set codex-app-server/initialized-model-server server)))
      (withs (thread (codex-app-server/start-thread model)
              thread-id (record/get (record/get thread "thread") "id"))
        (if (no thread-id) (err 'codex-missing-thread-id))
        (codex-app-server/await-text thread-id
          (codex-app-server/start-turn thread-id (append instructions (list \lf) prompt)))))
    (do (safe (codex-app-server/stop-model)) (err result))
    result))
```
