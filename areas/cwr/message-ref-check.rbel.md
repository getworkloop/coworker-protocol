# Read the same reply in two hosts

The [test host](../../projects/teamworkloop/test_message_ref.ts) runs
this document twice. Each host receives the same two reads. The first
uses a binding, the second follows the returned canonical reference.

```rbel code
(namespace nil)
(require "~@/areas/cwr/message-ref.rbel.md")
(let reply (read--message-ref '~randall/messages/42)
  (unless (= (read--message-ref (second (get "ref" (rest reply)))) reply)
    (error 'different-message)))
```

An unsupported scheme can appear in message text. Even when assembled
at runtime, using it as a reference must fail before writing to the host.

```rbel code
(when (safe (read--message-ref "cwp-https://example.org/messages/42"))
  (error 'accepted-transport))
(map '("cwp-https" "https" "file")
  (function (scheme)
    (when (safe (read--message-ref (append scheme "://example.org/messages/42")))
      (error 'accepted-transport))))
```
