# JSON decoding benchmarks

This warm case exercises the public schema-free decoder used for app-server
messages. The notification is synthetic and contains no server or account data.
Input construction and library loading are outside the timer; each result is
checked in full. It belongs in the 1 ms bucket because parsing a small message
is a normal warm operation.

```rbel code
(load "stdlib/json/json.rbel.md")
```

```rbel id=json-decode-notification example
(std/json/decode "{\"method\":\"thread/started\",\"params\":{\"threadId\":\"fixture-thread\"}}")
=> (("method" "thread/started") ("params" (("threadId" "fixture-thread"))))
```
