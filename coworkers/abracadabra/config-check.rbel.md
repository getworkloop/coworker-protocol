# Codex configuration probe
```rbel code=probe
(load "host.rbel.md")
(rbel/write-text (codex-app-server/turn "config-probe" "Reply hello" nil nil nil codex-app-server/progress "Reply briefly" '((model "gpt-6.1-terra") (reasoning-effort low))) rbel/stdout)
(codex-app-server/shutdown)
```
