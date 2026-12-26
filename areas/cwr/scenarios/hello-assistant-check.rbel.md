# Hello Assistant defaults check

This check uses a local model substitute. It verifies that the selected defaults
support a conversation while CWR still requires the appropriate grants.

```rbel code=check
(namespace nil)
(require "hello-assistant.rbel.md")
(unless (and (hello/time-input '((timezone "Asia/Tokyo")))
             (hello/time-output nil '((time "09:15 JST")))
             (not (hello/time-input '((timezone nil))))
             (not (hello/time-output nil '((time nil))))
             (not (hello/time-input '(("timezone" "Asia/Tokyo"))))
             (not (hello/time-output nil '(("time" "09:15 JST")))))
  (error 'unexpected-clock-fields))
(set hello/model-turn (function (k p i perform) (perform "test" "cwr_reply" (list (list "text" "hello back")))))
(if (not (= (list (hello/say "first") (hello/say "second"))
           '("hello back" "hello back")))
    (error 'unexpected-replies))
(with (thread (cwr/read--resource hello/session hello/conversation '(coworker-access))
        refs (record/get thread 'message_refs)
        first-message (cwr/read--resource hello/session (first refs) '(coworker-access))
        first-reply (cwr/read--resource hello/session (second refs) '(coworker-access)))
  (if (not (and (= 4 (length refs))
               (identical? 'you (record/get first-message 'author_ref))
               (identical? 'assistant (record/get first-reply 'author_ref))
               (= (first refs) (record/get first-reply 'reply_to_message_ref))
               (record/get first-reply 'fulfilled_invocation_ref)))
      (error 'incorrect-conversation-records)))
(let checkpoint (first (cwr/get--graph-state hello/graph))
  (if (safe (cwr/send--message hello/session hello/conversation
              '((send_id "unauthorized") (text "not sent")) nil))
      (error 'missing-grant-accepted))
  (if (not (= checkpoint (first (cwr/get--graph-state hello/graph))))
      (error 'unauthorized-send-changed-graph)))
(rbel/write-text (append "hello-assistant-defaults-passed" (list \lf)) rbel/stdout)
```
