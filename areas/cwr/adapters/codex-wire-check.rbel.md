# Codex wire format check

Check the JSON shapes used for app-server requests and responses without
starting Codex.

```rbel code=check
(require "codex-model.rbel.md")
(if (not (= (json/encode
               '(("id" "turn/start")
                 ("params" (("threadId" "abc")
                            ("input" ((("type" "text") ("text" "hello")
                                       ("text_elements" nil)))))))
               codex-app-server/message-schema)
           "{\"id\":\"turn/start\",\"params\":{\"threadId\":\"abc\",\"input\":[{\"type\":\"text\",\"text\":\"hello\",\"text_elements\":[]}]}}"))
    (error 'codex-request-json-mismatch))
(if (not (= (json/decode "{\"result\":{\"ok\":true,\"a\":[1,null,false]}}"
                           codex-app-server/response-schema)
           '(("result" (("ok" t) ("a" (1 nil nil)))))))
    (error 'codex-response-json-mismatch))
(unless (= (codex-app-server/encode--operation "turn/start"
             (record/create "threadId" "abc" "input" nil))
           "{\"id\":\"turn/start\",\"method\":\"turn/start\",\"params\":{\"threadId\":\"abc\",\"input\":[]}}")
  (error 'codex-empty-input-mismatch))
(rbel/write-text (append "codex-wire-passed" (list \lf)) rbel/stdout)
```
