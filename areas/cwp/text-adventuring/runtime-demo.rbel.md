# Adventure runtime entry point

The adventure uses the shared [in-memory Coworker Runtime](../../cwr/runtime.rbel.md).
Loading this document defines its operations without creating a graph or
starting a turn. The adventure fixture supplies its resources, grants, and
execution bindings.

```rbel code=load-shared-runtime
(require "~@/areas/cwr/runtime.rbel.md")
```
