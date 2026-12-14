# Shared adventure play session

Open a conversation and take successive moves through the shared AI @gm.
Both adventures use these functions. Each conversation keeps its own counter
and Codex thread. Loading the functions performs no game turns.

```rbel code=shared-play-session
(namespace nil)
(load "runtime-demo.rbel.md")

(def text-adventuring/open-play (graph)
  (withs (session (cwr/open--session (record/get (car graph) 'runtime_ref) graph 'you 'you-rbel-session)
          creation (cwr/invoke--action session (cwr/get--graph-resource-ref graph 'conversations)
                              'create--conversation nil '(you-invocation-grant))
          outcome (record/get (cwr/read--resource session (cwr/await--outcome session creation)
                                              'latest '(you-read-grant)) 'data))
    (list session (record/get (record/get outcome 'result) 'conversation_ref) (list 0))))

(def text-adventuring/move (play text)
  (if (no (and text (string text))) (err 'expected-player-move))
  (pr "I am working through what happens next." (list \lf))
  (let (session conversation counter) play
    (let number (xar counter (+ 1 (car counter)))
      (withs (post (cwr/send--message session conversation
                     (list (list 'send_id (append "play-move-" (prs (car counter)))) (list 'text text))
                     '(you-invocation-grant))
              invocation (cwr/request--invocation session 'gm 'respond_to--message
                           (list (list 'request_id (append "play-response-" (prs (car counter))))
                                 (list 'source_message_ref (record/get post 'message_ref))
                                 '(required_execution_integration_ref gm-codex-integration))
                           '(you-request-response-grant))
              outcome (record/get (cwr/read--resource session (cwr/await--outcome session invocation)
                                                  'latest '(you-read-grant)) 'data))
        (if (= 200 (record/get outcome 'status_code))
            (record/get
              (record/get (cwr/read--resource session
                            (record/get (record/get outcome 'result) 'reply_message_ref)
                            'latest '(you-read-grant)) 'data) 'text)
            (err 'game-master-turn-failed))))))
```
