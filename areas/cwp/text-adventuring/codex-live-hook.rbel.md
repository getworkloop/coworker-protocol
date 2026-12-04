# Live Codex game master

The shared hook accepts a conversation key and a prompt assembled from that
graph's scenario, state, and messages. The native adapter keeps one Codex thread
per key. Defining this hook starts no provider.

```rbel code=codex-live-hook
(def text-adventuring/codex-live-text (conversation-key prompt)
  (rbel/codex-turn (list conversation-key prompt)))
```
