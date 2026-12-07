# Live Codex game master

The shared hook keeps private notes for each adventure conversation. The Codex
adapter receives the prompt and the output schema. The hook retains the notes
and gives CWR only the player-facing reply.

```rbel code=codex-live-hook
(load "../../cwr/adapters/codex.rbel.md")

(if (no (get 'text-adventuring/private-gm-notes globe id))
    (set text-adventuring/private-gm-notes nil))

```

The game master asks Codex for a player reply and the complete updated notes.
Both fields are strings, so notes can carry Markdown and RBel examples as text.

```rbel code=gm-output-schema
(set text-adventuring/gm-output-schema
  '(object ("type" "object") ("additionalProperties" false)
     ("properties" (object ("reply" (object ("type" "string")))
                           ("notes" (object ("type" "string")))))
     ("required" (array "reply" "notes"))))

```

These instructions tell Codex how to update the private notes and what the
player should see.

```rbel string bind=text-adventuring/gm-notes-instructions
Continue this same adventure. Give brief player-facing commentary promptly when needed, without revealing private notes.
Return JSON with reply (player-facing narration) and notes (the complete updated private gm-notes.rbel.md document as a string).
Use Markdown prose and, when convenient, RBel data structures in fenced rbel code blocks. Summarize lasting consequences and retain important secrets.
Update or replace outdated notes. When nothing significant changed, return the existing notes unchanged.
Later events in the supplied conversation, including replies from person or software GMs, take precedence when they conflict.
Use those events directly without requiring another notes entry. Never include private notes in reply or commentary.
```

The game master looks up notes by conversation and tool declarations. After
checking the reply and notes, it saves the notes and returns the reply to CWR.

```rbel code=gm-live-turn
(def text-adventuring/codex-live-text (conversation-key prompt (o tools) (o callback) (o instructions))
  (withs (key (list conversation-key tools)
          notes (std/field text-adventuring/private-gm-notes key "")
          result (json/decode
                   (codex/turn conversation-key
                     (fn (thread fresh)
                       (append (if (string prompt) prompt (prompt thread fresh))
                         (list \lf) "Private gm-notes.rbel.md (brief summary of earlier play):" (list \lf)
                         notes))
                     tools callback text-adventuring/gm-output-schema codex/progress
                     (append instructions (list \lf) text-adventuring/gm-notes-instructions)))
          reply (std/field (cdr result) "reply")
          updated (std/field (cdr result) "notes"))
    (if (no (and (id 'object (car result)) (codex/text-p reply) (string updated)))
        (err 'invalid-game-master-output))
    (set text-adventuring/private-gm-notes
      (put key (list updated) text-adventuring/private-gm-notes))
    reply))
```
