# Abracadabra proposal worker

One worker owns one in-memory graph. The host sends its conversation identity
first, then one conversation message per line. The worker returns each proposal
between marker lines. Closing stdin ends the worker.

```rbel code=serve
(load "host.rbel.md")
(set abracadabra/session-id (rbel/read-line rbel/stdin))
(if (no abracadabra/session-id) (err 'missing-conversation-identity))
(set cwr/trace-enabled (= (rbel/read-line rbel/stdin) (append "trace" (list \lf))))
(set abracadabra/session (abracadabra/open))
(rbel/write-text "CWR_READY
" rbel/stdout)
(while (set abracadabra/input (rbel/read-line rbel/stdin))
  (let result (abracadabra/propose abracadabra/session abracadabra/input)
    (rbel/write-text "CWR_BEGIN
" rbel/stdout)
    (rbel/write-text result rbel/stdout)
    (rbel/write-text "
CWR_END
" rbel/stdout)))
(codex-app-server/shutdown)
```
