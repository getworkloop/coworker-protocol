# JSON decoding benchmarks

This warm case exercises the public schema-free decoder on a synthetic app-server
notification. The Codex adapter currently uses the separate host `json/decode`
bridge; this case measures prospective use of `std/json/decode`, not the adapter's
current receive path. The notification contains no server or account data.
Input construction and library loading are outside the timer; the complete
decoded value is checked outside the timer. It belongs in the 1 ms bucket
because parsing a small message is a normal warm operation.

```rbel code
(require "stdlib/json/json.rbel.md")
```

```rbel id=json-decode-notification example
(std/json/decode "{\"method\":\"thread/started\",\"params\":{\"threadId\":\"fixture-thread\"}}")
=> (("method" "thread/started") ("params" (("threadId" "fixture-thread"))))
```
