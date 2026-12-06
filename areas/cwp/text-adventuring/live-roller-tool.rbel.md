# Live Roller tool call

Build and select the native adapter as in [Play Pocket Monsters with Codex](play-pocket-monsters.rbel.md),
then run this document from the repository root.

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/live-roller-tool.rbel.md
```

The example exposes Roller through the adapter's opt-in tool turn. The Bel
callback receives the logical tool name, provider call ID, and JSON arguments.
The example projects Roller's integer fields to JSON Schema. The model requests a six-sided roll without a seed. The check compares its
reply with the outcome recorded by CWR.

```rbel code=live-roller-tool
(load "play-pocket-monsters.rbel.md")

(def roller-demo/json-list (items)
  (if (cdr items) (append (car items) "," (roller-demo/json-list (cdr items)))
      (car items)))

(def roller-demo/json-name (name)
  (append "\"" name "\""))

(def roller-demo/input-schema (fields)
  (let properties
       (map (fn ((name . rules))
              (append (roller-demo/json-name (nom name)) ": {\"type\":\"integer\",\"minimum\":"
                      (prs (std/field rules 'minimum)) "}"))
            fields)
    (let required (keep (fn ((name . rules)) (get 'required rules)) fields)
      (append "{\"type\":\"object\",\"additionalProperties\":false,\"properties\":{"
              (roller-demo/json-list properties)
              "},\"required\":["
              (roller-demo/json-list (map (fn (field) (roller-demo/json-name (nom (car field)))) required))
              "]}"))))

(set roller-demo/tool text-adventuring/gm-codex-tool)
(set roller-demo/name (std/field roller-demo/tool 'name))
(set roller-demo/target (std/field roller-demo/tool 'target))
(set roller-demo/action (std/field roller-demo/tool 'action))
(set roller-demo/integration (std/field roller-demo/tool 'integration))
(set roller-demo/tools
  (append "[{\"type\":\"namespace\",\"name\":\"cwp\",\"description\":\"Coworker Protocol actions\",\"tools\":["
          "{\"type\":\"function\",\"name\":" (roller-demo/json-name roller-demo/name)
          ",\"description\":\"Roll a die using Roller\",\"inputSchema\":"
          (roller-demo/input-schema
            (std/field (cwr/action-contract pocket-monster/graph roller-demo/target roller-demo/action)
                       'input))
          "}]}]"))
(set roller-demo/invocation nil)
(set roller-demo/value nil)
(set roller-demo/call-id nil)

(def text-adventuring/codex-tool-turn (session parent source conversation)
  (withs (message (std/field (cwr/read-resource session source 'latest '(gm-read-grant)) 'data)
          executor (cwr/open-session pocket-monster/runtime pocket-monster/graph
                     roller-demo/target roller-demo/integration))
    (rbel/codex-turn
      (list (prs (list pocket-monster/runtime conversation))
            (append (std/field message 'text)
                    " Call Roller with sides 6. Reply with exactly the returned die value as digits.")
            roller-demo/tools
            (fn (name call-id arguments)
              (if (no (and (= name (append "cwp." roller-demo/name))
                           (= arguments "{\"sides\":6}")))
                  (err 'unexpected-roller-tool-call))
              (if (and roller-demo/call-id (no (= roller-demo/call-id call-id)))
                  (err 'multiple-roller-calls))
              (set roller-demo/call-id call-id)
              (let invocation
                   (cwr/request-invocation session roller-demo/target roller-demo/action
                     (list (list 'request_id (prs (list parent call-id)))
                           (list 'parent_invocation_ref parent)
                           '(input ((sides 6)))
                           (list 'required_execution_integration_ref roller-demo/integration))
                     '(gm-roll-grant))
                (let record
                     (std/field (cwr/read-resource session invocation 'latest '(gm-read-grant)) 'data)
                  (if (no (and (id 'gm (std/field record 'caller_ref))
                               (= parent (std/field record 'parent_invocation_ref))))
                      (err 'roller-invocation-context-mismatch)))
                (set roller-demo/invocation invocation)
                (cwr/run-invocation executor invocation '(roller-execute-grant))
                (let outcome
                     (std/field (cwr/read-resource session (cwr/await-outcome session invocation)
                                   'latest '(gm-read-grant)) 'data)
                  (if (no (= 200 (std/field outcome 'status_code))) (err 'roller-failed))
                  (set roller-demo/value (std/field (std/field outcome 'result) 'value))
                  (prs roller-demo/value))))
            globe))))

(set roller-demo/reply (pocket-monster/move "Roll a d6 and tell me the result."))
(if (and roller-demo/invocation roller-demo/value
         (= roller-demo/reply (prs roller-demo/value)))
    "Verified live Codex reply matches CWR's recorded Roller result"
    (err 'roller-reply-mismatch))
```
