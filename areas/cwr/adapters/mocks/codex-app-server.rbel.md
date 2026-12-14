# Scripted Codex app server

This fake responds to requests with decoded messages. Its reply is fictional;
it does not run Codex or review a benchmark. Completion deliberately arrives
before the response to `turn/start`.

```rbel code=mock-codex
(namespace nil)
(set mocks/codex-queue nil)
(set mocks/codex-requests nil)
(def mocks/codex-start () 'mock-server)
(def mocks/codex-stop () nil)
(def mocks/codex-send (message)
  (set mocks/codex-requests (cons message mocks/codex-requests))
  (with (method (record/get message "method") id (record/get message "id"))
    (if (= method "initialize")
          (set mocks/codex-queue (list (list (list "id" id) '("result" (("ready" t))))))
        (= method "thread/start")
          (set mocks/codex-queue (list (list (list "id" id) '("result" (("thread" (("id" "mock-thread"))))))))
        (= method "turn/start")
          (withs (params (record/get message "params")
                  thread (record/get params "threadId"))
            (set mocks/codex-queue
              (list
                (list '("method" "item/completed")
                      (list "params" (list (list "threadId" thread) '("turnId" "mock-turn")
                        '("item" (("type" "agentMessage") ("text" "Fictional finding: benchmark improvement example."))))))
                (list '("method" "turn/completed")
                      (list "params" (list (list "threadId" thread)
                        '("turn" (("id" "mock-turn") ("status" "completed"))))))
                (list (list "id" id) '("result" (("turn" (("id" "mock-turn")))))))))
        (= method "initialized") nil
        (err 'unexpected-codex-request))))
(def mocks/codex-receive (deadline)
  (if (no mocks/codex-queue) (err 'mock-codex-queue-empty))
  (let message (car mocks/codex-queue)
    (set mocks/codex-queue (cdr mocks/codex-queue))
    message))
```
