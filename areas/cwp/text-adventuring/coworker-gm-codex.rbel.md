# Shared person/AI game master

Both adventures use the same game master to answer a player’s message.
CWR submits the reply under `@gm` in the original conversation. Loading
this document defines the responder without starting a provider.

## Build the text-only prompt

The text-only hook gets the scenario, opening game state, and conversation
history. The live game master supplies private `gm-notes.rbel.md` for each
conversation. Those notes summarize major changes and
important secrets. They can include prose and RBel data. The game master replaces
the notes after a completed turn without evaluating them. Recent conversation
events take precedence over outdated notes.

```rbel string bind=text-adventuring/gm-text-instructions
You are @gm. Run this adventure using its scenario and conversation. Describe consequences without choosing the player's actions.
Reply with brief narration and a question.

The opening game state below is scenario setup only; private GM notes supplied by the game master summarize major changes from earlier play.
Later conversation events take precedence over outdated notes. Do not use tools.
```

```rbel code=gm-prompt
(def text-adventuring/gm-prompt (session conversation grants)
  (let (actor graph) (cwr/demo-session session)
    (withs (scenario (text-adventuring/scenario session grants)
            state (std/field (cwr/read-resource session (cwr/graph-resource-ref graph 'game-state)
                                              'latest grants) 'data)
            thread (std/field (cwr/read-resource session conversation 'latest grants) 'data)
            history (map (fn (ref)
                           (std/field (cwr/read-resource session ref 'latest grants) 'data))
                         (std/field thread 'message_refs)))
      (append text-adventuring/gm-text-instructions
              "Scenario: " (std/field scenario 'text)
              (list \lf) "Opening game state: " (prs state)
              (list \lf) "Conversation: " (prs history)))))
```

## Choose a response path

The responder first uses the installed tool-enabled hook. That hook gets
the invocation and source message directly, as shown in the
[live Roller walkthrough](live-roller-tool.rbel.md). If only the text-only
hook is installed, the responder passes it the prompt above and a
conversation key. If neither hook is installed, it uses the scenario’s
prepared reply. Each path must return nonempty text before CWR submits it.

```rbel code=gm-codex-respond
(def text-adventuring/gm-codex-respond (session invocation source conversation read-grant reply-grant)
  (with (live (cdr (get 'text-adventuring/codex-live-text globe id))
         tool-turn (cdr (get 'text-adventuring/codex-tool-turn globe id)))
    (let text (if tool-turn
                  (tool-turn session invocation source conversation)
                  live
                  (let (actor graph) (cwr/demo-session session)
                    (live (prs (list (std/field (car graph) 'runtime_ref) conversation))
                          (text-adventuring/gm-prompt session conversation (list read-grant))))
                  (std/field (text-adventuring/scenario session (list read-grant)) 'prepared_reply))
      (if (and text (string text))
          (text-adventuring/submit-reply session invocation conversation text nil (list reply-grant))
          (err 'missing-codex-reply)))))
```

## Try the prepared reply offline

In a fresh evaluator, load the Pocket Monsters graph and the shared play
functions. These loads leave both Codex hooks unset. A player’s first move
then gets the prepared reply from the scenario.

```rbel example=prepared-gm-reply
(do
  (load "instance-pocket-monster.rbel.md")
  (load "play-session.rbel.md")
  (= (text-adventuring/move (text-adventuring/open-play pocket-monster/graph)
                            "Let’s play.")
     text-adventuring/pocket-monsters/prepared))
=> t
```
