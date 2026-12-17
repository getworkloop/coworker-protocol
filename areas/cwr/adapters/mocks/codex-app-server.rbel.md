# Scripted Codex app server

This fake responds to requests with decoded messages. Its reply is fictional;
it does not run Codex or review a benchmark. Completion deliberately arrives
before the response to `turn/start`.

```rbel code=mock-codex
(namespace mocks)
(set codex-queue nil)
(set codex-requests nil)
(define-function codex-start () 'mock-server)
(define-function codex-stop () nil)
(define-function codex-send (message)
  (set codex-requests (prepend codex-requests message))
  (bel/with (method (record/get message "method") id (record/get message "id"))
    (if (= method "initialize")
          (set codex-queue (list (list (list "id" id) '("result" (("ready" t))))))
        (= method "thread/start")
          (set codex-queue (list (list (list "id" id) '("result" (("thread" (("id" "mock-thread"))))))))
        (= method "turn/start")
          (with (params (record/get message "params")
                  thread (record/get params "threadId"))
            (set codex-queue
              (list
                (list '("method" "item/completed")
                      (list "params" (list (list "threadId" thread) '("turnId" "mock-turn")
                        '("item" (("type" "agentMessage") ("text" "Fictional finding: benchmark improvement example."))))))
                (list '("method" "turn/completed")
                      (list "params" (list (list "threadId" thread)
                        '("turn" (("id" "mock-turn") ("status" "completed"))))))
                (list (list "id" id) '("result" (("turn" (("id" "mock-turn")))))))))
        (= method "initialized") nil
        (error 'unexpected-codex-request))))
(define-function codex-receive (deadline)
  (if (not codex-queue) (error 'mock-codex-queue-empty))
  (let message (first codex-queue)
    (set codex-queue (rest codex-queue))
    message))
(export codex-requests)
(export codex-start)
(export codex-stop)
(export codex-send)
(export codex-receive)
```
