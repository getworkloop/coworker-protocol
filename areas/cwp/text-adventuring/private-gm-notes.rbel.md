# Private GM notes

**Pending** until live Codex turns are reworked.

The game master keeps private notes in memory for each conversation and tool
configuration. Codex receives the previous notes and returns updated notes
alongside its reply. CWR receives only the player-facing reply.

```rbel code=codex-live-hook pending
(if (not (get 'text-adventuring/private-gm-notes globe identical?))
    (set text-adventuring/private-gm-notes nil))

```

The game master asks Codex for a player reply and the complete updated notes.
Both fields are strings, so notes can carry Markdown and RBel examples as text.

```rbel code=gm-output-schema pending
(set text-adventuring/gm-output-schema
  '(object ("type" "object") ("additionalProperties" false)
     ("properties" (object ("reply" (object ("type" "string")))
                           ("notes" (object ("type" "string")))))
     ("required" (array "reply" "notes"))))

```

These instructions tell Codex how to update the private notes and what the
player should see.

```rbel string bind=text-adventuring/gm-notes-instructions pending
Return JSON with two strings, reply and notes. Use reply for the player-facing narration and notes for the complete updated private notes. Keep private notes out of the reply and any live commentary. Give brief player-facing commentary promptly when needed.

Keep the notes short. Record secrets and lasting consequences you will need in later turns. Use Markdown prose and, when useful, RBel data structures in fenced code blocks. Return the existing notes unchanged when nothing material changes.

Follow newer conversation events when they conflict with older notes, including replies from a person or software game master.
```

The game master looks up notes by conversation and tool declarations. After
checking the reply and notes, it saves the notes and returns the reply to CWR.

```rbel code=gm-live-turn pending
(def text-adventuring/codex-live-text (conversation-key prompt (o tools) (o callback) (o instructions))
  (withs (key (list conversation-key tools)
          notes (record/get text-adventuring/private-gm-notes key "")
          result (json/decode
                   (codex/turn conversation-key
                     (fn (thread fresh)
                       (append (if (string? prompt) prompt (prompt thread fresh))
                         (list \lf) "Private GM notes from earlier turns:" (list \lf)
                         notes))
                     tools callback text-adventuring/gm-output-schema codex/progress
                     (append instructions (list \lf) text-adventuring/gm-notes-instructions))
                   (list (json/schema/types/object)
                         (json/schema/properties
                           (json/schema/property "reply" (json/schema/types/string))
                           (json/schema/property "notes" (json/schema/types/string)))
                         (json/schema/required "reply" "notes")))
          reply (record/get result "reply")
          updated (record/get result "notes"))
    (if (not (codex/text-p reply))
        (err 'invalid-game-master-output))
    (set text-adventuring/private-gm-notes
      (put key (list updated) text-adventuring/private-gm-notes))
    reply))
```
