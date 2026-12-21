# Built-in Coworker Runtime

The native and browser hosts bind `~cwr` to this document. A pack can
run local software actions without knowing where the host keeps CWR.
The runtime loads the protocol if the pack hasn't already loaded it.

```rbel code=runtime
(require "runtime.rbel.md")
(require "discovery.rbel.md")
(require "adapters/software.rbel.md")
```
