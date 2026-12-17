# Shared adventure play session

Open a conversation and take successive moves through the shared AI @gm.
Both adventures use these functions. Each conversation keeps its own counter
and Codex thread. Loading the functions performs no game turns.

```rbel code=shared-play-session
(namespace text-adventuring)
(require "runtime-demo.rbel.md")

(define-function open-play (graph)
  (with (session (cwr/open--session graph 'you 'you-rbel-session)
          creation (cwr/invoke--action session (cwr/get--graph-resource-ref graph 'conversations)
                              'create--conversation nil '(you-invocation-grant))
          outcome (cwr/read--resource session (cwr/await--outcome session creation) '(you-read-grant)))
    (list session (record/get (record/get outcome 'result) 'conversation_ref) (list 0))))

(define-function move (play text)
  (if (not (and text (string? text))) (error 'expected-player-move))
  (bel/pr "I am working through what happens next." (list \lf))
  (let (session conversation counter) play
    (let number (bel/xar counter (+ 1 (first counter)))
      (with (post (cwr/send--message session conversation
                     (list (list 'send_id (append "play-move-" (to-text (first counter)))) (list 'text text))
                     '(you-invocation-grant))
              invocation (cwr/request--invocation session 'gm 'respond_to--message
                           (list (list 'request_id (append "play-response-" (to-text (first counter))))
                                 (list 'source_message_ref (record/get post 'message_ref))
                                 '(required_execution_integration_ref gm-codex-integration))
                           '(you-request-response-grant))
              outcome (cwr/read--resource session (cwr/await--outcome session invocation) '(you-read-grant)))
        (if (= 200 (record/get outcome 'status_code))
            (record/get
              (cwr/read--resource session
                            (record/get (record/get outcome 'result) 'reply_message_ref) '(you-read-grant)) 'text)
            (error 'game-master-turn-failed))))))
(export open-play)
(export move)
```
