# Shared person/AI game master

The same @gm adapter serves both adventures. It reads the graph's scenario,
game state, and conversation. Prepared runs use the scenario's prepared reply.
Live runs pass a conversation key and context to the native hook, which retains
one Codex thread per conversation and private `gm-notes.rbel.md` notes.
The notes briefly summarize major changes that matter to future scenes and
important secrets. They can mix prose with RBel data structures. Routine actions
and rolls need no entry; unchanged notes are returned as-is. Later conversation
events advance the state and take precedence over outdated notes. The host
supplies and replaces the document after each completed turn; it does not
evaluate the notes. Defining the adapter starts no provider.

```rbel code=gm-codex-respond
(def text-adventuring/gm-prompt (session conversation grants)
  (let (actor graph) (cwr/demo-session session)
    (withs (scenario (text-adventuring/scenario session grants)
            state (std/field (cwr/read-resource session (cwr/graph-resource-ref graph 'game-state)
                                              'latest grants) 'data)
            thread (std/field (cwr/read-resource session conversation 'latest grants) 'data)
            history (map (fn (ref)
                           (std/field (cwr/read-resource session ref 'latest grants) 'data))
                         (std/field thread 'message_refs)))
      (append "You are @gm. Run this adventure using its scenario and conversation. Describe consequences without choosing the player's actions. Reply with brief narration and a question. The opening game state below is scenario setup only; private GM notes supplied by the host summarize major changes from earlier play. Later conversation events take precedence over outdated notes. Do not use tools."
              (list \lf) "Scenario: " (std/field scenario 'text)
              (list \lf) "Opening game state: " (prs state)
              (list \lf) "Conversation: " (prs history)))))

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
