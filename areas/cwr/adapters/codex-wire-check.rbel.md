# Codex wire format check

Check the JSON shapes used for app-server requests and responses without
starting Codex.

```rbel code=check
(require "codex-app-server.rbel.md")
(if (not (= (std/json/encode
               '(("id" "turn/start")
                 ("params" (("threadId" "abc")
                            ("input" ((("type" "text") ("text" "hello")
                                       ("text_elements" nil)))))))
               codex-app-server/message-schema)
           "{\"id\":\"turn/start\",\"params\":{\"threadId\":\"abc\",\"input\":[{\"type\":\"text\",\"text\":\"hello\",\"text_elements\":[]}]}}"))
    (error 'codex-request-json-mismatch))
(if (not (= (std/json/decode "{\"result\":{\"ok\":true,\"a\":[1,null,false]}}"
                           codex-app-server/response-schema)
           '(("result" (("ok" t) ("a" (1 nil nil)))))))
    (error 'codex-response-json-mismatch))
(rbel/write-text (append "codex-wire-passed" (list \lf)) rbel/stdout)
```
