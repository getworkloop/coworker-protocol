# Task acceptance

Run every expectation in [Task](task-entity.rbel.md) in document order.
The first read opens a graph and executes the writes once.

```rbel example=task-entity
(bel/load "task-entity.rbel.md")
=> nil
```
