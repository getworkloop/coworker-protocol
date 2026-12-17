# Hand-written app-server events

The completed message and turn arrive before the turn-start response. The
adapter should still return the matching assistant text. This checks event
handling without starting Codex or decoding JSON.
```rbel code=check
(namespace nil)
(require "codex-app-server.rbel.md")
(require "codex-model.rbel.md")
(set manual/events
  '((("method" "item/completed")
     ("params" (("threadId" "t1") ("turnId" "u1")
                ("item" (("type" "agentMessage") ("text" "Ready"))))))
    (("method" "turn/completed")
     ("params" (("threadId" "t1") ("turn" (("id" "u1") ("status" "completed"))))))
    (("id" "turn/start") ("result" (("turn" (("id" "u1"))))))))
(dyn codex-app-server/receive
  (function (deadline)
    (if (not manual/events) (error 'manual-events-exhausted))
    (let event (first manual/events)
      (set manual/events (rest manual/events))
      event))
  (let result (codex-app-server/await-text "t1" "turn/start")
    (if (not (= result "Ready")) (error 'manual-unexpected-reply))
    (rbel/write-text (append "manual-ordering-passed: " result (list \lf)) rbel/stdout)))
```
