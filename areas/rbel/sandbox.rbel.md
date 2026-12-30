# Run a program in a fresh sandbox

**Trusted programs only.** The TypeScript host can limit evaluator steps,
Wasm linear memory and elapsed time. JavaScript allocations and work in
host callbacks remain outside the child memory cap. Callback effects can persist.

Use symbols for registered names, grants and reply tags. Text identifiers
also work for external names. The host chooses the allowed combinations.
The final argument limits the UTF-8 bytes in the returned text or encoded
datum.

```rbel code=description
(namespace sandbox)
(define-function new (input grants . output-limit)
  (append (list input grants) output-limit))
(export new)
```

Use `with-data` to supply one value directly to a program whose host allows
it. Encode at description time so later changes to the original list stay
local. The child receives a copy. The codec supports proper lists, symbols,
text and exact integers. RBel represents empty text and the empty list as
`nil`. Keep descriptions immutable by convention.

```rbel code=data
(define-function with-data (value grants max-bytes)
  (list nil grants max-bytes (rbel/capability 'write-datum value)))
(export with-data)
```

The capability bridge transports text fields. Convert protocol names at the
boundary and leave returned text alone. Only a tagged datum goes through
the data reader. The reader never evaluates the returned value.

```rbel code=reply
(define-function name-text (value)
  (if (symbol? value) (symbol-to-text value) value))

(define-function decode-reply (reply input)
  (let tag (text-to-symbol (first reply))
    (let value (second reply)
      (if (= tag 'ok) (list 'ok value)
          (= tag 'datum) (list 'ok (rbel/capability 'read-datum value))
          (= tag 'missing-input) (list tag input)
          (list tag (text-to-symbol value))))))
```

## Evaluate a runtime form

For controlled experiments the host can separately enable `sandbox/eval`.
Use two arguments to `sandbox/new` for this mode. Supply a list of limits
and an empty grant list. Omitted limits inherit the host ceilings.
A request can lower a ceiling. Unknown, repeated or excessive limits
are rejected. `memory-mb` counts MiB of Wasm linear memory.

```lisp
(let box (sandbox/new '((memory-mb 64) (timeout-ms 1000)) nil)
  (sandbox/eval box '(map '(1 2 3) (fn (x) (* x x)))))
```

This returns `(ok (1 4 9))`. The parent passes a single form through
the datum codec. Only the fresh child evaluates it. A text value stays
text. The child gets no registered documents, callbacks or child launcher.
The reply is already inspected. Use `eval-with` for a one-argument
function and a copied value that must remain data.

```rbel code=evaluate
(define-function eval (box form)
  (if (second box) '(denied grant)
      (= (rbel/capability 'has-capability "sandbox/eval") "missing") '(denied grant)
      (and (= (length box) 2) (list? (first box)))
      (let request (append (list (rbel/capability 'write-datum form))
                           (map (first box) (fn (entry) (rbel/capability 'write-datum entry))))
        (decode-reply (rbel/capability 'sandbox/eval request) nil))
      '(denied request)))
(export eval)

(define-function eval-with (box receiver input)
  (eval box (list receiver (list 'quote input))))
(export eval-with)
```

## Run a registered program

Keep the description and program alongside the reply. A blank input field
on the wire identifies a direct datum. The host checks the program's input
budget before launching a child.

```rbel code=run
(define-function run (description program)
  (let input (first description)
    (let header (list (name-text program) (if input (name-text input) "")
                       (to-text (third description)))
      (let grants (map (second description) name-text)
        (let request (append header (if input grants
                                        (append (list (third (rest description))) grants)))
          (list description program
                (decode-reply (rbel/capability 'sandbox/run request) input)))))))
(export run)
```

Inspecting a saved result launches no child. For an identity receiver,
`(sandbox/inspect (sandbox/run (sandbox/with-data '(score 42) nil 64) 'echo))`
returns `(ok (score 42))`. Compare the first field with `(= tag 'ok)`.

```rbel code=inspect
(define-function inspect (result)
  (third result))
(export inspect)
```

A host that sets `maxSteps` gives each fresh child a single budget for
loading and evaluation. Inspecting an exhausted run returns
`(limit steps)`. Earlier callback effects persist. A new run gets a
fresh budget if the host still allows another launch. A host can also set a deadline
or a Wasm memory ceiling. Their replies are `(limit time)` and
`(limit memory)`.

The [conversation preview](sandbox-preview.rbel.md) shows a parent
delegating one title lookup and reviewing two proposed changes. A host
can cap grant invocations per child with `maxCalls`. Exceeding it returns
`(limit calls)`. Proposals are ordinary data and confer no authority.

See the [TypeScript host](integrations/typescript/README.md#sandboxes)
for registration and limits. Use only trusted programs.

## Acceptance criteria for untrusted programs

The [host tests](integrations/typescript/sandbox_test.ts) exercise these
criteria with trusted fixtures. All seven need evidence on each
supported host before we accept untrusted programs.

| Guarantee | What must happen | Current evidence |
| --- | --- | --- |
| Independent evaluator state | Changes to child globals leave the parent and the next child unchanged. | Tested with two fresh children. |
| Explicit grants | Only callbacks requested by the parent and allowed by the host for that program are available. | Tested registration, omission, denial, a scoped lookup and per-launch call limits. |
| No implicit parent authority | A child gets no parent callbacks, launcher, sources or other ambient access by default. | Tested a parent callback and the launcher. Broader checks remain open. |
| Execution deadline | The host can terminate a run during loading, evaluation or a pending callback and accept the next run. | Tested in Deno workers. Blocking host callbacks can delay the timer. |
| Memory bound | Cap per-run memory during loading, evaluation and transfer. Report exhaustion without terminating the parent. | Partial. The optional child build caps linear memory. JavaScript allocations, worker overhead and host copies remain outside it. |
| Deterministic instruction budget | With fixed code, inputs, host replies and runtime version, repeated runs exhaust the same budget at the same point. | Tested at consecutive evaluator step limits with fixed asynchronous replies. Optimized operations can do variable work within a step. |
| Mutable references and effects | No live mutable references cross by default. Only explicitly authorized effects can persist. Test success, failure and cancellation. | Partial. Tested copied data, cancellation and local approval. Callbacks can share state or ignore cancellation. Saved descriptions can alias mutable lists. |
