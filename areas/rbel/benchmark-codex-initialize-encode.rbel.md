# Codex initialization JSON encoding

This warm case encodes the initialization request used by the Codex adapter.
The schema and request are prepared before timing; the benchmark checks the
complete JSON output. The 1 ms target matches the other small JSON cases.

```rbel code
(load "stdlib/json/json.rbel.md")
(set bench/codex-init-schema
  '(("type" "object")
    ("properties"
      (("id" (("type" "string")))
       ("method" (("type" "string")))
       ("params" (("type" "object")
         ("properties"
           (("clientInfo" (("type" "object")
             ("properties" (("name" (("type" "string")))
                            ("version" (("type" "string")))))))
            ("threadId" (("type" "string")))
            ("turnId" (("type" "string")))
            ("input" (("type" "array")
              ("items" (("type" "object")
                ("properties" (("type" (("type" "string")))
                               ("text" (("type" "string")))
                               ("text_elements" (("type" "array")))))))))))))))))
(set bench/codex-init-request
  '(("id" "initialize") ("method" "initialize")
    ("params" (("clientInfo" (("name" "rbel") ("version" "0.1.0")))))))
```

```rbel id=codex-initialize-encode example
(std/json/encode bench/codex-init-request bench/codex-init-schema)
=> "{\"id\":\"initialize\",\"method\":\"initialize\",\"params\":{\"clientInfo\":{\"name\":\"rbel\",\"version\":\"0.1.0\"}}}"
```
