# Apple proposal probe

The first message asks for a new heading. The second asks to make
“that heading” blue. Compare the proposals after `FIRST_BEGIN` and
`SECOND_BEGIN` to see whether the Apple model connects the two requests.
Both messages go to the same conversation.

```rbel code=probe
(namespace nil)
(require "host.rbel.md")
(set abracadabra/session-id "apple-probe")
(set probe/conversation (abracadabra/open nil "apple-probe" 'proposer-apple))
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
(apple/shutdown)
```
