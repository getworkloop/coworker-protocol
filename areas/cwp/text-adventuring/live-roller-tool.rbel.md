# Live Roller tool call

Ask a live Codex-backed `@gm` to roll dice through CWR. You’ll see how the
pack supplies the tool and how the walkthrough checks each reply against
Roller’s recorded result.

Build and select the native adapter as in [Play Pocket Monsters with Codex](play-pocket-monsters.rbel.md),
then run this document from the repository root.

```sh
nix develop -c ./coworkers/bin/rbel areas/cwp/text-adventuring/live-roller-tool.rbel.md
```

## Resolve the declared tool

Load Pocket Monsters to assemble the graph and open a conversation. The
`@gm` session resolves the tool selected for its Codex binding. The adapter
uses the tool name and field rules to register it with Codex.

```rbel code=resolve-roller-tool
(load "play-pocket-monsters.rbel.md")

(def roller-demo/tool-description (tool)
  (cons (std/field tool 'name)
    (apply append (json-schema/integer-record-properties (std/field tool 'input)))))
```

## Run a requested roll

The adapter supplies the tool name, call ID, and a Bel argument record. The
walkthrough accepts one distinct call per response. CWR requests the roll
under `@gm`’s grant and links it to the response invocation. Roller’s executor
runs the action, and the callback returns the recorded die value to Codex.

```rbel code=run-roller-call
(set roller-demo/invocation nil)
(set roller-demo/value nil)
(set roller-demo/call-id nil)

(def roller-demo/call (session parent tool executor called-name call-id arguments)
  (if (no (= called-name (append "cwp." (std/field tool 'name))))
      (err 'unexpected-roller-tool-call))
  (if (and roller-demo/call-id (no (= roller-demo/call-id call-id)))
      (err 'multiple-roller-calls))
  (set roller-demo/call-id call-id)
  (let invocation
       (cwr/request-tool session parent called-name call-id arguments '(gm-roll-grant))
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
```

## Give Codex the tool for a turn

The turn passes the incoming message to Codex along with the tool description
and the callback. Codex decides when to ask Roller for a result.

```rbel code=codex-turn-with-roller
(def text-adventuring/codex-tool-turn (session parent source conversation)
  (withs (tool (cwr/resolve-tool session)
          message (std/field (cwr/read-resource session source 'latest '(gm-read-grant)) 'data)
          executor (cwr/open-session pocket-monster/runtime pocket-monster/graph
                     (std/field tool 'target) (std/field tool 'integration)))
    (rbel/codex-turn
      (list (prs (list pocket-monster/runtime conversation))
            (append (std/field message 'text)
                    " Use Roller. Reply with exactly the returned die value as digits.")
            (roller-demo/tool-description tool)
            (fn (called-name call-id arguments)
              (roller-demo/call session parent tool executor called-name call-id arguments))
            globe))))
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
(roller-demo/check "Roll a d20 with seed 7." '((sides 20) (seed 7)))
```
