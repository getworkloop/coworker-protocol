# Inspect preferences
```rbel code=check
(require "host.rbel.md")
(rbel/write-text (to-text (record/get abracadabra/proposer 'integration_preferences)) rbel/stdout)
```
