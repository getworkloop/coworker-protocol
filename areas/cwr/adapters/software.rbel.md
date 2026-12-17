# Software adapter

`cwr/adapters/software/run--action` runs the handler selected for a coworker's action.
Packs supply their handlers; the host registers this adapter once and can use
it for multiple coworkers and actions. A handler receives the executor session,
invocation ref, and validated action input, then returns the action result.

CWR receives the invocation under the executor's grants before calling the
adapter. It validates and records the returned result through `cwr/submit--result`.

```rbel code=software-adapter
(namespace cwr)
(define-function adapters/software/run--action (handler session invocation input)
  (handler session invocation input))
(export adapters/software/run--action)
```
