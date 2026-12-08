# Codex observation continuity

Check that a Codex thread receives two CWR observations and retains context
between them. This contacts the configured Codex provider.

```rbel code=check
(load "codex.rbel.md")
(def observation-check/quiet (text) nil)
(set observation-check/instructions
  "CWR delivers your next action in a tool result. Follow that action and reply concisely.")
```

The first action asks Codex to remember a phrase. The next action asks for
that phrase using the same conversation key.

```rbel code=two-observations
(set observation-check/first
  (codex/turn "cwr-observation-live-check"
    "CWR action: Remember the private phrase turquoise badger. Reply only READY."
    nil nil nil observation-check/quiet observation-check/instructions nil t))
(set observation-check/second
  (codex/turn "cwr-observation-live-check"
    "CWR action: Reply with the private phrase from the earlier action, and nothing else."
    nil nil nil observation-check/quiet observation-check/instructions nil t))
```

The replies show whether Codex retained the phrase between the two actions.

```rbel code=verify-observations
(codex/shutdown)
(if (no (= observation-check/first "READY")) (err 'unexpected-first-reply))
(if (no (= observation-check/second "turquoise badger")) (err 'lost-private-context))
(pr "Codex retained the private phrase across two observations." (list \lf))
```
