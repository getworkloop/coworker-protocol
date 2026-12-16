# Codex configuration probe

**Pending** until live Codex turns are reworked.

```rbel code=probe pending
(require "host.rbel.md")
(rbel/write-text (codex/turn "config-probe" "Reply hello" nil nil nil codex/progress "Reply briefly" '((model "gpt-6.1-terra") (reasoning-effort low))) rbel/stdout)
(codex/shutdown)
```
