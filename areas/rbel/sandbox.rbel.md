# Run a program in a fresh sandbox

**Trusted programs only.** The TypeScript host can limit evaluator steps,
Wasm linear memory and elapsed time. JavaScript allocations and work in
host callbacks remain outside the child memory cap. Callback effects can persist.

Describe a run with a named input, a list of requested capability names,
and a maximum number of UTF-8 bytes to return. The host decides which
combinations it allows and how many children it will launch.

```rbel code=description
(namespace sandbox)
(define-function new (input grants max-bytes)
  (list input grants max-bytes))
(export new)
```

Keep the description and program alongside the reply so the parent can
compare runs after the children close. Use ordinary immutable-by-convention
lists here. Mutating a shared pair can also change a saved description.

```rbel code=run
(define-function run (description program)
  (let request (append (list program (first description)
                             (to-text (third description)))
                       (second description))
    (list description program (rbel/capability "sandbox/run" request))))
(export run)
```

Inspecting a run returns a status and a text value or reason, without
launching another child. For example, a parent could evaluate
`(sandbox/inspect (sandbox/run (sandbox/new "sample" nil 64) "echo"))`
and receive `("ok" "hello")`.

```rbel code=inspect
(define-function inspect (result)
  (third result))
(export inspect)
```

A host that sets `maxSteps` gives each fresh child a single budget for
loading and evaluation. Inspecting an exhausted run returns
`("limit" "steps")`. Earlier callback effects persist. A new run gets a
fresh budget if the host still allows another launch. A host can also set a deadline
or a Wasm memory ceiling. Their replies are `("limit" "time")` and
`("limit" "memory")`.

See the [TypeScript host](integrations/typescript/README.md#sandboxes)
for registration and limits. Use only trusted programs.

## Acceptance criteria for untrusted programs

The [host tests](integrations/typescript/sandbox_test.ts) exercise these
criteria with trusted fixtures. All seven need evidence on each
supported host before we accept untrusted programs.

| Guarantee | What must happen | Current evidence |
| --- | --- | --- |
| Independent evaluator state | Changes to child globals leave the parent and the next child unchanged. | Tested with two fresh children. |
| Explicit grants | Only callbacks requested by the parent and allowed by the host for that program are available. | Tested registration, omission and denial. |
| No implicit parent authority | A child gets no parent callbacks, launcher, sources or other ambient access by default. | Tested a parent callback and the launcher. Broader checks remain open. |
| Execution deadline | The host can terminate a run during loading, evaluation or a pending callback and accept the next run. | Tested in Deno workers. Blocking host callbacks can delay the timer. |
| Memory bound | Cap per-run memory during loading, evaluation and transfer. Report exhaustion without terminating the parent. | Partial. The optional child build caps linear memory. JavaScript allocations, worker overhead and host copies remain outside it. |
| Deterministic instruction budget | With fixed code, inputs, host replies and runtime version, repeated runs exhaust the same budget at the same point. | Tested at consecutive evaluator step limits with fixed asynchronous replies. Optimized operations can do variable work within a step. |
| Mutable references and effects | No live mutable references cross by default. Only explicitly authorized effects can persist. Test success, failure and cancellation. | Open. Inputs are copied text. Callbacks can share state and saved descriptions can alias mutable lists. |
