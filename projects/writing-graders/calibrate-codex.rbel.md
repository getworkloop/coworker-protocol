# Calibrate the writing grader with Codex

Run from the repository root with `nix develop --command
./coworkers/bin/rbel projects/writing-graders/calibrate-codex.rbel.md`.
This starts a local Codex app-server and sends the two public sample passages
and rubric to the configured Codex provider using `gpt-6.1-sol`. It creates a
fresh model thread for each sample. It does not edit repository files. The
first sample has an existing human +1 grade; the second has a provisional -1
label. Inspect the quotations and reasons as well as the grades.

```rbel code=calibrate
(load "../../areas/cwr/adapters/codex.rbel.md")
(load "writing-style-grader.rbel.md")
(load "adapter-cleanup-purpose.rbel.md")

(def writing/codex-model (key prompt instructions)
  (codex/turn key prompt nil nil nil codex/progress instructions
    '((model "gpt-6.1-sol") (reasoning-effort low))))

(rbel/write-text "Existing human label: +1
" rbel/stdout)
(rbel/write-text (writing/grade-purpose writing/codex-model "purpose-positive-1"
  "A coworker picking up the Codex adapter cleanup needs to know its purpose."
  adapter-cleanup-purpose) rbel/stdout)
(rbel/write-text "
Provisional label: -1
" rbel/stdout)
(rbel/write-text (writing/calibration-grade writing/codex-model "purpose-weak-1") rbel/stdout)
(rbel/write-text "
" rbel/stdout)
(codex/shutdown)
```
