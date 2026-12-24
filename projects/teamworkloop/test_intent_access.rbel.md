# Only members may edit intent

Run `deno run -A projects/teamworkloop/io.ts test_intent_access` from
the repository root. A rejected edit must leave the conversation empty.

```rbel code
(namespace nil)
(require "~@/projects/teamworkloop/fixtures.rbel.md")
(let store (store/open (append root "/catalog.sqlite") nil)
  (each actor '("assistant" "outsider")
    (each request '(("read") ("save" (0 "Context" "replacement")))
      (assert-equal (store/query store "conversation-intent" actor "attempt" request 1 0)
                    '("conversation-intent-error" "attempt" "unavailable"))))
  (assert-equal (store/query store "conversation-intent" "dan" "check" '("read") 1 0)
                '("conversation-intent" "check" 1 0 "" empty-list))
  (stop store))
(say "Verified intent access and unchanged revision")
```
