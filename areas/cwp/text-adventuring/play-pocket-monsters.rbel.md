# Play Pocket Monsters with Codex

Load this document from the RBel REPL to play the watchtower scene. The native
adapter starts one local Codex app server and retains its thread until you
exit the REPL. Have a signed-in Codex CLI on PATH. The demo uses that account
and sends the watchtower scene and player messages to Codex. It starts its
own in-memory conversation at the watchtower.

Build the native adapter from the repository root, then start RBel from the
adventure directory so the REPL can find the documents.

```sh
nix develop -c cargo build --locked --manifest-path coworkers/rbel-codex/Cargo.toml
export RBEL_CODEX_ADAPTER="$PWD/coworkers/rbel-codex/target/debug/rbel-codex"
RBEL_ROOT="$PWD"
cd areas/cwp/text-adventuring
nix develop "$RBEL_ROOT" -c "$RBEL_ROOT/coworkers/bin/rbel"
```

In the REPL, submit `(load "play-pocket-monsters.rbel.md")`, then
`(pocket-monster/scene)` to read the opening. Use
`(pocket-monster/move "I whisper hello toward the watchtower.")` to take a
turn. Submit another `pocket-monster/move` in the same session to continue.

```rbel code=connect-live-game-master
(load "rbel.rbel.md")

(def pocket-monster/codex-live-text (text)
  (rbel/codex-turn
    (append
      "You are @gm in Pocket Monsters, a lighthearted creature adventure. The player befriended a creature with a berry and followed the trail toward a ruined watchtower. Continue from the conversation so far. Describe what happens without choosing the player's actions. Reply with brief narration and a question. Do not use tools."
      (list \lf)
      text)))

(load "runtime-demo.rbel.md")
(load "instance-pocket-monster-fixture.rbel.md")

(set pocket-monster/instance (cwr/demo-instance pocket-monster/instance-fixture))
(set pocket-monster/@you/session
  (cwr/open-session pocket-monster/runtime pocket-monster/instance
                    pocket-monster/@you/ref pocket-monster/@you/rbel-integration-ref))
(set pocket-monster/live-conversation-create
  (cwr/invoke pocket-monster/@you/session pocket-monster/conversations-ref
    'create--conversation nil (list pocket-monster/@you/invocation-grant-ref)))
(set pocket-monster/live-conversation-outcome
  (std/field
    (cwr/read-resource pocket-monster/@you/session
      (cwr/await-outcome pocket-monster/@you/session pocket-monster/live-conversation-create)
      'latest (list pocket-monster/@you/read-grant-ref)) 'data))
(set pocket-monster/conversation-ref
  (std/field (std/field pocket-monster/live-conversation-outcome 'result) 'conversation_ref))
```

```rbel code=continue-live-adventure
(set pocket-monster/live-move-number 0)

(def pocket-monster/move (text)
  (if (and text (string text))
      (let number (set pocket-monster/live-move-number (+ pocket-monster/live-move-number 1))
        (with (session pocket-monster/@you/session
               conversation pocket-monster/conversation-ref
               read-grants (list pocket-monster/@you/read-grant-ref))
          (let receipt
               (cwr/send-message session conversation
                 (list (list 'send_id (append "live-move-" (prs number)))
                       (list 'text text))
                 (list pocket-monster/@you/invocation-grant-ref))
            (let message (std/field receipt 'message_ref)
              (let invocation
                   (cwr/request-invocation session pocket-monster/@gm/ref 'respond_to--message
                     (list (list 'request_id (append "live-response-" (prs number)))
                           (list 'source_message_ref message)
                           (list 'required_execution_integration_ref pocket-monster/@gm/codex-integration-ref))
                     (list pocket-monster/@you/request-response-grant-ref))
                (let outcome
                     (std/field (cwr/read-resource session (cwr/await-outcome session invocation)
                                                 'latest read-grants) 'data)
                  (if (= (std/field outcome 'status_code) 200)
                      (let reply-ref (std/field (std/field outcome 'result) 'reply_message_ref)
                        (std/field (std/field (cwr/read-resource session reply-ref 'latest read-grants)
                                              'data)
                                   'text))
                      (err 'game-master-turn-failed))))))))
      (err 'expected-player-move)))

(set pocket-monster/live-opening
  (pocket-monster/move "I follow the trail toward the ruined watchtower with my new companion. What do we notice?"))

(def pocket-monster/scene ()
  pocket-monster/live-opening)
```
