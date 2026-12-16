# Codex proposal probe

**Pending** until live Codex turns are reworked.

```rbel code=probe pending
(require "host.rbel.md")
(set abracadabra/session-id "apple-probe")
(set probe/conversation (abracadabra/open nil "codex-probe"))
(rbel/write-text "FIRST_BEGIN
" rbel/stdout)
(rbel/write-text (abracadabra/propose probe/conversation "00:00:03 me: Please change the demo heading to Abracadabra Live.") rbel/stdout)
(rbel/write-text "
SECOND_BEGIN
" rbel/stdout)
(rbel/write-text (abracadabra/propose probe/conversation "00:00:08 me: Also make that heading blue.") rbel/stdout)
(rbel/write-text "
DONE
" rbel/stdout)
(codex/shutdown)
```
