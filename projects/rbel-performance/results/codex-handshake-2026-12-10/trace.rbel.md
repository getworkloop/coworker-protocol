# Trace the live Codex initialization

Choose a new trace path for each run. The trace excludes message contents.

```rbel code
(load "../../../../areas/cwr/adapters/codex-app-server.rbel.md")
(std/trace/start "/tmp/rbel-codex-handshake-new.tsv")
(eif failure
  (do (codex-app-server/start)
      (codex-app-server/initialize)
      'handshake-complete)
  (do (safe (codex-app-server/stop)) (std/trace/stop) (err failure))
  (do (codex-app-server/stop) (std/trace/stop) failure))
```
