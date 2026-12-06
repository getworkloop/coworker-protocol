# Live Roller tool call

Build and select the native adapter as in [Play Pocket Monsters with Codex](play-pocket-monsters.rbel.md),
then run this document from the repository root.

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/live-roller-tool.rbel.md
```

The example exposes Roller through the adapter's opt-in tool turn. The Bel
callback receives the logical tool name, provider call ID, and JSON arguments.
This check fixes the roll inputs at six sides and seed three, and compares the
reply with the outcome recorded by CWR.

```rbel code=live-roller-tool
(load "play-pocket-monsters.rbel.md")

(set roller-demo/tools
  "[{\"type\":\"namespace\",\"name\":\"cwp\",\"description\":\"Coworker Protocol actions\",\"tools\":[{\"type\":\"function\",\"name\":\"roller--roll--die\",\"description\":\"Roll a die using Roller\",\"inputSchema\":{\"type\":\"object\",\"properties\":{\"sides\":{\"type\":\"integer\",\"enum\":[6]},\"seed\":{\"type\":\"integer\",\"enum\":[3]}},\"required\":[\"sides\",\"seed\"],\"additionalProperties\":false}}]}]")
(set roller-demo/invocation nil)
(set roller-demo/value nil)
(set roller-demo/call-id nil)

(def text-adventuring/codex-tool-turn (session parent source conversation)
  (withs (message (std/field (cwr/read-resource session source 'latest '(gm-read-grant)) 'data)
          executor (cwr/open-session pocket-monster/runtime pocket-monster/graph
                     'roller/coworker 'roller/coworker/integration/software))
    (rbel/codex-turn
      (list (prs (list pocket-monster/runtime conversation))
            (append (std/field message 'text)
                    " Call Roller with sides 6 and seed 3. Reply with exactly the returned die value as digits.")
            roller-demo/tools
            (fn (name call-id arguments)
              (if (no (and (= name "cwp.roller--roll--die")
                           (= arguments "{\"seed\":3,\"sides\":6}")))
                  (err 'unexpected-roller-tool-call))
              (if (and roller-demo/call-id (no (= roller-demo/call-id call-id)))
                  (err 'multiple-roller-calls))
              (set roller-demo/call-id call-id)
              (let invocation
                   (cwr/request-invocation session 'roller/coworker 'roll--die
                     (list (list 'request_id (prs (list parent call-id)))
                           (list 'parent_invocation_ref parent)
                           '(input ((sides 6) (seed 3)))
                           '(required_execution_integration_ref roller/coworker/integration/software))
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
