# Unsupported server requests

The fake app-server requests approvals before and after the turn acknowledgement,
and an unknown request during the turn. The client must reject each request and
finish the turn without hanging.

```rbel code=approval-check
(load "../../../areas/cwr/adapters/codex.rbel.md")
(if (no (= "DONE" (codex-app-server/turn "approval-fixture" "hello" nil nil nil (fn (text) nil))))
    (err 'unexpected-approval-fixture-reply))
(codex-app-server/shutdown)
(pr "Verified unsupported server requests do not hang" (list \lf))
```
