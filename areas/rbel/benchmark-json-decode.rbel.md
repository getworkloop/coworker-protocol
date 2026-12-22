# JSON decoding benchmarks

This warm case measures the host codec on a synthetic app-server
notification without a schema. The notification contains no account data.
Check the entire decoded record outside the timer.

```rbel id=json-decode-notification example
(json/decode "{\"method\":\"thread/started\",\"params\":{\"threadId\":\"fixture-thread\"}}")
=> (("method" "thread/started") ("params" (("threadId" "fixture-thread"))))
```
