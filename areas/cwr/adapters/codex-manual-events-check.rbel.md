# Hand-written app-server events

Feed events directly to the adapter without starting Codex or decoding JSON.
A hosted turn accepts only a final answer. An older text thread also accepts
a message with no phase.

```rbel code=check
(namespace nil)
(require "codex-app-server.rbel.md")
(require "codex-model.rbel.md")
(set manual/start '(("id" "turn/start") ("result" (("turn" (("id" "u1")))))))
(define-function manual/answer (turn text phase)
  (record/create "method" "item/completed"
    "params" (record/create "threadId" "t1" "turnId" turn
      "item" (record/create "type" "agentMessage" "text" text "phase" phase))))
(define-function manual/finish (turn status)
  (record/create "method" "turn/completed"
    "params" (record/create "threadId" "t1" "turn" (record/create "id" turn "status" status))))
(define-function manual/read (events hosted)
  (dyn codex-app-server/receive
    (function (deadline)
      (unless events (error 'manual-events-exhausted))
      (let event (first events)
        (set events (rest events))
        event))
    (if hosted (codex-app-server/await-chat "t1" nil nil)
        (codex-app-server/await-text "t1" "turn/start"))))
```

## Start before completion

Only the latest final answer from the active turn counts. A failed turn on
the same thread must not stop this one.

```rbel code=hosted
(let events (list manual/start
                  (manual/answer "u1" "First" "final_answer")
                  (manual/finish "other" "failed")
                  (manual/answer "u1" "Ready" "final_answer")
                  (manual/answer "other" "Unrelated" "final_answer")
                  '(("method" "turn/completed")
                    ("params" (("threadId" "t2") ("turn" (("id" "u1") ("status" "failed"))))))
                  (manual/answer "u1" "Thinking" "commentary")
                  (manual/answer "u1" "Unmarked" nil)
                  (manual/finish "u1" "completed"))
  (unless (= (manual/read events t) "Ready") (error 'wrong-hosted-reply)))
```

A hosted turn with only an unmarked message has no publishable answer.

```rbel code=missing
(let events (list manual/start (manual/answer "u1" "Unmarked" nil)
                  (manual/finish "u1" "completed"))
  (unless (identical? (try problem (manual/read events t) problem nil)
                      'codex-missing-assistant-message)
    (error 'expected-missing-answer)))
```

## Answer before start

A matching answer can change after the ID arrives. A failed completion
must still reject the answer.

```rbel code=mixed
(let events (list (manual/answer "u1" "First" nil) manual/start
                  (manual/answer "u1" "Ready" nil) (manual/finish "u1" "completed"))
  (unless (= (manual/read events nil) "Ready") (error 'stale-answer)))
(let events (list (manual/answer "u1" "Ready" nil) manual/start (manual/finish "u1" "failed"))
  (unless (identical? (try problem (manual/read events nil) problem nil) 'codex-turn-failed)
    (error 'expected-turn-failure)))
```

## Completion before start

The most recent answer and completion belong to another turn. Find the
latest matching answer even when the turn ID arrives last.

```rbel code=early
(let events (list (manual/answer "u1" "First" nil)
                  (manual/answer "u1" "Ready" nil)
                  (manual/finish "u1" "completed")
                  (manual/answer "other" "Unrelated" nil)
                  (manual/finish "other" "failed")
                  manual/start)
  (let result (manual/read events nil)
    (unless (= result "Ready") (error 'manual-unexpected-reply))
    (rbel/write-text (append "manual-ordering-passed: " result (list \lf)) rbel/stdout)))
```
