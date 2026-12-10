# Codex JSON transport check

A local scripted server checks the JSONL messages and returns a completion
before the turn-start response. This exercises the schema encoder, decoder,
and subprocess transport without contacting Codex.

```rbel code=check
(load "codex-model.rbel.md")
(dyn codex-app-server/start
  (fn ()
    (set codex-app-server/server
      (subprocess/start nil nil 'inherit "python3" "areas/cwr/adapters/mocks/codex-json-server.py")))
  (let result (codex-app-server/model-turn nil "prompt" "instructions")
    (if (no (= result "Fixture response")) (err 'wrong-transport-reply))
    (if codex-app-server/server (err 'transport-server-not-stopped))
    (rbel/write-text (append "codex-json-transport-passed" (list \lf)) rbel/stdout)))
```
