# Verify Codex integration settings

The disconnect fixture's app-server checks the actual thread/start requests:
the first leaves settings unset, and the second supplies explicit overrides.

```rbel code=settings-check
(load "../../../areas/cwr/adapters/codex.rbel.md")
(if (no (codex-app-server/output-fits-p '(object ("x" "short")) 1))
    (err 'small-structured-output-rejected))
(if (codex-app-server/output-fits-p
      '(object ("x" "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")) 1)
    (err 'encoded-output-limit-not-enforced))
(codex-app-server/ensure-server)
(codex-app-server/start-thread '(array) nil)
(codex-app-server/start-thread '(array) nil
  '((config (object ("web_search" "live") ("features.shell_tool" false)))
    (approval-policy "never") (sandbox "read-only")
    (environments (array)) (runtime-workspace-roots (array))))
(codex-app-server/inject-delivery "fixture-thread" "other_tool" "{\"value\":1}" "payload")
(codex-app-server/inject-delivery "fixture-thread" "structured_tool" "{}"
  '(object ("items" (array (object ("text" "hello"))))))
(codex-app-server/shutdown)
(pr "Verified default and explicit Codex settings" (list \lf))
```
