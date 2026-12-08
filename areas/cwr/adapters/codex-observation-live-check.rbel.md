# Continue a Codex thread

A Codex thread can receive a new CWR observation and use context from an
earlier turn. These examples contact the configured Codex provider.

```sh
nix develop -c ./coworkers/bin/rbel --check areas/cwr/adapters/codex-observation-live-check.rbel.md
```

Load the adapter and set the standing instructions for the conversation.

```rbel example=setup
  (load "codex.rbel.md")
  (def observation-check/quiet (text) nil)
  (set observation-check/instructions
    "CWR delivers your next action in a tool result. Follow that action and reply concisely.")
```

The first request asks Codex to remember a phrase without putting it in its
reply.

```rbel example=first-observation
(codex/turn "cwr-observation-live-check"
  "CWR action: Remember the private phrase turquoise badger. Reply only READY."
  nil nil nil observation-check/quiet observation-check/instructions nil t)
=> "READY"
```

The next request uses the same conversation key and asks for the phrase.

```rbel example=second-observation
(codex/turn "cwr-observation-live-check"
  "CWR action: Reply with the private phrase from the earlier action, and nothing else."
  nil nil nil observation-check/quiet observation-check/instructions nil t)
=> "turquoise badger"
```

Stop the Codex process after the two turns.

```rbel example=shutdown
(codex/shutdown)
```
