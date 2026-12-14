# Inspect preferences
```rbel code=check
(load "host.rbel.md")
(rbel/write-text (prs (record/get abracadabra/proposer 'integration_preferences)) rbel/stdout)
```
