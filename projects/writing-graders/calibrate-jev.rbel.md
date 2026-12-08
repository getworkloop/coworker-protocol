# Calibrate Jev on two writing samples

This sends the two sample passages to OpenRouter. See
[jev-grader.rbel.md](jev-grader.rbel.md) for requirements and data flow.

```rbel code=calibrate-jev
(load "jev-grader.rbel.md")
(load "writing-style-grader.rbel.md")
(load "adapter-cleanup-purpose.rbel.md")
(rbel/write-text (json/encode (writing/jev-call "A coworker picking up the Codex adapter cleanup needs to know its purpose." adapter-cleanup-purpose)) rbel/stdout)
(rbel/write-text "
" rbel/stdout)
(rbel/write-text (json/encode (writing/jev-call "A coworker picking up an adapter cleanup needs to know its purpose." writing/calibration-weak)) rbel/stdout)
(rbel/write-text "
" rbel/stdout)
```
