# Codex JSON transport check

A local scripted server checks the JSONL messages and returns a completion
before the turn-start response. This exercises the schema encoder, decoder,
and subprocess transport without contacting Codex.

Run this check in its own RBel process. A dynamic binding around the entire
turn slows down JSON decoding. Replace the launcher for one turn and restore
it even if the exchange fails.

```rbel code=check
(require "codex-model.rbel.md")
(define-function start-fixture ()
  (rbel/set-unsafe codex-app-server/server
    (subprocess/start nil nil 'inherit "python3" "areas/cwr/adapters/mocks/codex-json-server.py")))

(let original codex-app-server/start
  (rbel/set-unsafe codex-app-server/start start-fixture)
  (try result (codex-app-server/model-turn nil "prompt" "instructions")
    (do (rbel/set-unsafe codex-app-server/start original) (error result))
    (do (rbel/set-unsafe codex-app-server/start original)
        (if (not (= result "Fixture response")) (error 'wrong-transport-reply))
        (if codex-app-server/server (error 'transport-server-not-stopped)))))
(rbel/write-text (append "codex-json-transport-passed" (list \lf)) rbel/stdout)
```
