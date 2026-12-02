# Live Codex game master

This hook asks the native Codex adapter to continue the watchtower adventure.
The adapter retains its Codex thread for the REPL session. Defining the hook
does not start Codex or send a message.

```rbel code=codex-live-hook
(load "rbel.rbel.md")

(def pocket-monster/codex-live-text (text)
  (rbel/codex-turn
    (append
      "You are @gm in Pocket Monsters, a lighthearted creature adventure. The player befriended a creature with a berry and followed the trail toward a ruined watchtower. Continue from the conversation so far. Describe what happens without choosing the player's actions. Reply with brief narration and a question. Do not use tools."
      (list \lf)
      text)))
```
