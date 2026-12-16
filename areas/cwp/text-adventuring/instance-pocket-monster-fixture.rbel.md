# Pocket Monsters compatibility entry point

The adventure now assembles the executable [pack](./pack.rbel.md),
[scenario setup](./instance-pocket-monster.rbel.md), and
[local adapter bindings](./runtime-bindings.rbel.md). This older filename loads
that graph setup; it no longer supplies or copies a preassembled fixture.

```rbel code=load-pocket-monster-graph
(require "instance-pocket-monster.rbel.md")
```
