# Live Roller tool call

Ask a live Codex-backed `@gm` to roll dice through CWR. You’ll see how the
pack supplies the tool and how the walkthrough checks each reply against
Roller’s recorded result.

Run this document from the repository root with a signed-in Codex CLI on PATH.

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/live-roller-tool.rbel.md
```

## Wire an execution adapter

Pocket Monsters connects its game master to Codex through a pack declaration,
a host registration, and graph setup.

1. The [pack declares the GM's Codex integration](pack.rbel.md)
   with the name `gm-codex-integration`, the adapter name `gm-codex`, and the
   mode `response`.
2. The [host registers the matching adapter](runtime-bindings.rbel.md)
   as `(gm-codex response handler)`. Its handler receives the session,
   invocation, source message, and conversation.
3. The [instance calls `cwr/create-graph`](instance-pocket-monster.rbel.md)
   with the pack, setup, and registered adapters. CWR checks that the
   registration matches the declared mode. Selecting that integration for a
   response invokes the registered handler.

## Open the adventure

Load Pocket Monsters and CWR's tool adapter. The game opens its conversation
while the Codex app-server is still stopped.

```rbel code=roller-tool-description
(load "play-pocket-monsters.rbel.md")
(load "../../cwr/adapters/tools.rbel.md")

(if codex-app-server/server (err 'roller-expected-stopped-app-server))

(set roller-demo/invocation nil)
(set roller-demo/call-id nil)
(set roller-demo/value nil)

```

## Run the requested roll

The callback accepts one distinct call per response. The trace shows the
response and tool invocation CWR recorded. On success the callback returns the
recorded die value as text for Codex.

```rbel code=request-roll
(def roller-demo/trace (event)
  (pr "CWR tool call " (prs event) (list \lf))
  (if (id 'resolved (car event)) (set roller-demo/invocation (last event))))

(def roller-demo/request (session parent name call-id arguments)
  (if (and roller-demo/call-id (no (= roller-demo/call-id call-id)))
      (list nil "Only one roll is available for this response.")
      (do
        (set roller-demo/call-id call-id)
        (let outcome (safe (cwr/model/tool/run session parent name call-id arguments
                             '(gm-roll-grant) '(roller-execute-grant) '(gm-read-grant)
                             roller-demo/trace))
          (if (and outcome (= 200 (std/field outcome 'status_code)))
              (do (set roller-demo/value (std/field (std/field outcome 'result) 'value))
                  (list t (prs roller-demo/value)))
              (list nil "CWR rejected the roll."))))))

```

## Declare the tool for Codex

CWR resolves the action for the game master's session. The same field
declaration describes what Codex can send and validates what CWR admits.
The game master passes the declaration and the roll callback with the prompt.

```rbel code=codex-roller-turn
(def text-adventuring/codex-tool-turn (session parent source conversation)
  (withs (tool (cwr/resolve-tool session)
          message (std/field (cwr/read-resource session source 'latest '(gm-read-grant)) 'data)
          schema (json-schema/integer-record-schema (std/field tool 'input))
          declaration (list 'object '("type" "function")
                        (list "name" (std/field tool 'name))
                        '("description" "Roll a die with an optional seed.")
                        (list "inputSchema" schema))
          tools (list 'array
                  (list 'object '("type" "namespace") '("name" "cwp")
                    '("description" "Coworker Protocol tools")
                    (list "tools" (list 'array declaration)))))
    (text-adventuring/codex-live-text
      (prs (list pocket-monster/runtime conversation))
      (append (std/field message 'text)
              " Use Roller. Reply with exactly the returned die value as digits.")
      tools
      (fn (name call-id arguments)
        (roller-demo/request session parent name call-id arguments)))))
```

## Check the recorded reply

For each prompt, verify the input recorded by CWR and compare the reply with
the recorded die value. The first call omits the seed. The second supplies
seed 7 on a d20 and returns 8.

```rbel code=check-roller-reply
(def roller-demo/check (prompt expected-input)
  (set roller-demo/call-id nil)
  (set roller-demo/invocation nil)
  (set roller-demo/value nil)
  (let reply (pocket-monster/move prompt)
    (if (no roller-demo/invocation) (err 'missing-roller-invocation))
    (let session (cwr/open-session pocket-monster/runtime pocket-monster/graph 'gm 'gm-codex-integration)
      (let record
           (std/field (cwr/read-resource session roller-demo/invocation 'latest '(gm-read-grant)) 'data)
        (if (and (= reply (prs roller-demo/value))
                 (roller/roll-input-valid (std/field record 'input))
                 (all (fn ((key value)) (= value (std/field (std/field record 'input) key))) expected-input)
                 (= (len expected-input) (len (std/field record 'input))))
            "Verified live Codex reply matches CWR's recorded Roller result"
            (err 'roller-reply-mismatch))))))
```

```rbel code=roll-d6-and-d20
(roller-demo/check "Roll a d6 without a seed." '((sides 6)))
(let child (car codex-app-server/server)
  (pr "Initialized Codex app-server." (list \lf))
  (roller-demo/check "Roll a d20 with seed 7." '((sides 20) (seed 7)))
  (if (no (id child (car codex-app-server/server))) (err 'roller-app-server-not-reused))
  (pr "Reused Codex app-server." (list \lf))
  (codex-app-server/shutdown)
  (if (or codex-app-server/server (id 'running (subprocess/status child)))
      (err 'roller-app-server-still-running))
  "Verified Codex app-server shut down")
```
