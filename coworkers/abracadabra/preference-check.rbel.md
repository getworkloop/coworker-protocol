# Inspect preferences

Inspect the proposer’s `integration_preferences` before checking
[which integration handles a request](routing-check.rbel.md).
Printing the declared preferences requires no model turn.

```rbel code=check
(require "host.rbel.md")
(rbel/write-text (to-text (record/get abracadabra/proposer 'integration_preferences)) rbel/stdout)
```
