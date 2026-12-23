# Live Roller tool call

**Pending** until live Codex turns are reworked.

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
3. The [instance calls `cwr/create--graph`](instance-pocket-monster.rbel.md)
   with the pack, setup, and registered adapters. CWR checks that the
   registration matches the declared mode. Selecting that integration for a
   response invokes the registered handler.

## Open the adventure

Load Pocket Monsters and CWR's tool adapter. The game opens its conversation
while the Codex app-server is still stopped.

```rbel code=roller-tool-description pending
(require "play-pocket-monsters.rbel.md")
(require "~@/areas/cwr/adapters/tools.rbel.md")
(require "~@/areas/cwr/adapters/codex-app-server.rbel.md")

(if codex/server (error 'roller-expected-stopped-app-server))

(set roller-demo/invocation nil)
(set roller-demo/call-id nil)
(set roller-demo/value nil)

```

## Run the requested roll

The callback accepts one distinct call per response. The trace shows the
response and tool invocation CWR recorded. On success the callback returns the
recorded die value as text for Codex.

```rbel code=request-roll pending
(define-function roller-demo/trace (event)
  (bel/pr "CWR tool call " (to-text event) (list \lf))
  (if (identical? 'resolved (first event)) (set roller-demo/invocation (last event))))

(define-function roller-demo/request (session parent name call-id input)
  (if (and roller-demo/call-id (not (= roller-demo/call-id call-id)))
      (list nil "Only one roll is available for this response.")
      (do
        (set roller-demo/call-id call-id)
        (let outcome (safe (cwr/run--model-tool session parent name call-id input
                             '(gm-roll-grant) '(roller-execute-grant) '(gm-read-grant)
                             roller-demo/trace))
          (if (and outcome (= 200 (record/get outcome 'status_code)))
              (do (set roller-demo/value (record/get (record/get outcome 'result) 'value))
                  (list t (to-text roller-demo/value)))
              (list nil "CWR rejected the roll."))))))

```

## Declare the tool for Codex

CWR resolves the action for the game master's session. The same field
declaration describes what Codex can send and validates what CWR admits.
The game master passes the declaration and the roll callback with the prompt.

```rbel code=codex-roller-turn pending
(define-function text-adventuring/codex-tool-turn (session parent source conversation)
  (with (tool (cwr/resolve--tool session)
          message (cwr/read--resource session source '(gm-read-grant))
          fields (record/get tool 'input)
          declaration (record/create "type" "function" "name" (record/get tool 'name)
                        "description" "Roll a die with an optional seed."
                        "inputSchema" (json-schema/integer-record-schema fields))
          tools (list (record/create "type" "namespace" "name" "cwp"
                        "description" "Coworker Protocol tools" "tools" (list declaration))))
    (codex-app-server/with-tool-schema (json-schema/integer-record-schema fields t)
      (function ()
        (text-adventuring/codex-live-text
          (to-text (list pocket-monster/runtime conversation))
          (append (record/get message 'text)
                  " Use Roller. Reply with exactly the returned die value as digits.")
          tools
          (function (name call-id arguments)
            (roller-demo/request session parent name call-id
              (json-schema/integer-record-input fields arguments))))))))
```

## Check the recorded reply

For each prompt, verify the input recorded by CWR and compare the reply with
the recorded die value. The first call omits the seed. The second supplies
seed 7 on a d20 and returns 8.

```rbel code=check-roller-reply pending
(define-function roller-demo/check (prompt expected-input)
  (set roller-demo/call-id nil)
  (set roller-demo/invocation nil)
  (set roller-demo/value nil)
  (let reply (pocket-monster/move prompt)
    (if (not roller-demo/invocation) (error 'missing-roller-invocation))
    (let session (cwr/open--session pocket-monster/graph 'gm 'gm-codex-integration)
      (let record
           (cwr/read--resource session roller-demo/invocation '(gm-read-grant))
        (if (and (= reply (to-text roller-demo/value))
                 (roller/roll-input-valid (record/get record 'input))
                 (all? expected-input (function ((key value)) (= value (record/get (record/get record 'input) key))))
                 (= (length expected-input) (length (record/get record 'input))))
            "Verified live Codex reply matches CWR's recorded Roller result"
            (error 'roller-reply-mismatch))))))
```

```rbel code=roll-d6-and-d20 pending
(roller-demo/check "Roll a d6 without a seed." '((sides 6)))
(let child (first codex/server)
  (bel/pr "Initialized Codex app-server." (list \lf))
  (roller-demo/check "Roll a d20 with seed 7." '((sides 20) (seed 7)))
  (if (not (identical? child (first codex/server))) (error 'roller-app-server-not-reused))
  (bel/pr "Reused Codex app-server." (list \lf))
  (codex/shutdown)
  (if (or codex/server (identical? 'running (subprocess/status child)))
      (error 'roller-app-server-still-running))
  "Verified Codex app-server shut down")
```
