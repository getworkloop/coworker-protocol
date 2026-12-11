# Hello Assistant defaults check

This check uses a local model substitute. It verifies that the selected defaults
support a conversation while CWR still requires the appropriate grants.

```rbel code=check
(load "hello-assistant.rbel.md")
(set hello/model-turn (fn (key prompt instructions) "hello back"))
(if (no (= (list (hello/say "first") (hello/say "second"))
           '("hello back" "hello back")))
    (err 'unexpected-replies))
(withs (thread (std/field (cwr/read-resource hello/session hello/conversation
                            'latest '(coworker-access)) 'data)
        refs (std/field thread 'message_refs)
        first-message (std/field (cwr/read-resource hello/session (car refs)
                                   'latest '(coworker-access)) 'data)
        first-reply (std/field (cwr/read-resource hello/session (cadr refs)
                                 'latest '(coworker-access)) 'data))
  (if (no (and (= 4 (len refs))
               (id 'you (std/field first-message 'author_ref))
               (id 'assistant (std/field first-reply 'author_ref))
               (= (car refs) (std/field first-reply 'reply_to_message_ref))
               (std/field first-reply 'fulfilled_invocation_ref)))
      (err 'incorrect-conversation-records)))
(let checkpoint (car (cwr/demo-state hello/graph))
  (if (safe (cwr/send-message hello/session hello/conversation
              '((send_id "unauthorized") (text "not sent")) nil))
      (err 'missing-grant-accepted))
  (if (no (= checkpoint (car (cwr/demo-state hello/graph))))
      (err 'unauthorized-send-changed-graph)))
(rbel/write-text (append "hello-assistant-defaults-passed" (list \lf)) rbel/stdout)
```
