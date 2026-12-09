# Verify Codex integration settings

The disconnect fixture's app-server checks the actual thread/start requests:
the first leaves settings unset, and the second supplies explicit overrides.

```rbel code=settings-check
(load "../../../areas/cwr/adapters/codex.rbel.md")
(codex/ensure-server)
(codex/start-thread '(array) nil)
(codex/start-thread '(array) nil
  '((config (object ("web_search" "live") ("features.shell_tool" false)))
    (approval-policy "never") (sandbox "read-only")
    (environments (array)) (runtime-workspace-roots (array))))
(codex/shutdown)
(pr "Verified default and explicit Codex settings" (list \lf))
```
