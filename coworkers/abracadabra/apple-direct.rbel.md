# Ask the Apple model for a greeting

Use this short turn to check the Apple adapter before trying a full
conversation. The adapter asks for a greeting and then shuts down.
The wording of the greeting can vary.

```rbel code=test
(require "host.rbel.md")
(apple/turn "test" "Say hello" "Reply briefly")
(apple/shutdown)
```
