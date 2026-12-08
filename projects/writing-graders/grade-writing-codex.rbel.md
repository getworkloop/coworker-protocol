# Codex grading provider

Deliver the CWR action as an injected synthetic tool result. The subsequent
turn has no user input. Each invocation uses a fresh ephemeral thread.

```rbel code=writing-codex
(load "../../areas/cwr/adapters/codex.rbel.md")
(load "grade-writing.rbel.md")

(set writing/grade-schema
  '(object ("type" "object") ("additionalProperties" false)
     ("required" (array "score" "confidence" "reason"))
     ("properties" (object
       ("score" (object ("type" "integer") ("enum" (array -3 -2 -1 0 1 2 3))))
       ("confidence" (object ("type" "number") ("minimum" 0) ("maximum" 1)))
       ("reason" (object ("type" "string") ("minLength" 1)))))))

(def writing/model-grade (invocation text)
  (if codex/in-callback (err 'codex-turn-already-running))
  (codex/ensure-server)
  (set codex/healthy nil)
  (withs (thread (codex/start-thread '(array) writing/voice-rubric)
          call-id "call_cwr_writing_action"
          payload (json/encode (list 'object (list "invocation_ref" (prs invocation)) (list "action" "grade--writing")
                                     (list "input" (list 'object (list "text" text)))))
          ignored (codex/call "thread/inject_items"
            (list 'object (list "threadId" thread)
              (list "items" (list 'array
                (list 'object '("type" "custom_tool_call") '("id" "ctc_cwr_writing_action")
                      '("status" "completed") (list "call_id" call-id) '("name" "exec")
                      '("input" "const r = await tools.cwr__observe_thread({});\ntext(r);\n"))
                (list 'object '("type" "custom_tool_call_output") '("id" "ctco_cwr_writing_action")
                      (list "call_id" call-id)
                      (list "output" (list 'array (list 'object '("type" "input_text")
                                                       (list "text" payload)))))))))
          request (codex/request "turn/start"
                    (list 'object (list "threadId" thread) '("input" (array))
                          (list "outputSchema" writing/grade-schema)))
          reply (codex/receive-turn thread request '(array) nil codex/progress t)
          result (json/decode reply)
          grade (list (list 'score (codex/field result "score"))
                      (list 'confidence (codex/field result "confidence"))
                      (list 'reason (codex/field result "reason"))))
    (set codex/healthy t)
    (if (no (writing/grade-valid grade)) (err 'invalid-writing-grade))
    grade))
```
