# Ask Guide about Echo

Guide uses Apple’s on-device language model. It can answer directly or ask
Docs for the [Echo manual](../echo/README.md) before answering. Docs reads
one fixed file. The question and model output cannot select a path or command.

## Try it

On a Mac with Apple Intelligence enabled and the model downloaded, build the
helper from the repository root using the system Swift compiler (tested on
macOS 27.2.1 with Swift 6.4.2). Then run the project in the development shell.

```sh
export RBEL_MODEL="$(mktemp -d)/guide"
swiftc -parse-as-library projects/guide/model.swift -o "$RBEL_MODEL"
direnv exec . coworkers/bin/rbel run projects/guide
```

```lisp
(ask 'guide "What is the capital of France?")
(ask 'guide "How do I run the Echo demo in one terminal?")
(map (history) first)
```

In a fresh log expect `(console guide console docs guide)`. Each question
starts a new model session. History includes the full manual when Docs
replies. Use a new RBEL_LOG path to start over. Only run trusted projects
and executables. The log contains plaintext.

For separate processes, run the same launcher with the roles `console`,
`docs` and `guide` in three terminals sharing the same log. Only the Guide
process needs RBEL_MODEL. Run the live three-process test with
`direnv exec . python3 -B projects/guide/test.py`. Unset RBEL_MODEL to
run it with a deterministic fixture instead.

## Model and recovery

The host starts the absolute executable in RBEL_MODEL for each call. It
passes a JSON array on stdin containing the question and optionally the
manual. The executable returns `["answer", text]` or, on the first call
only, `["docs"]`. RBel handles delegation and commits the reply.
A failed helper stops the worker. Restart with the same log to resume.

A retry can repeat model inference and change the routing decision.
The runtime deduplicates the child request by parent invocation. Reading
the manual is safe to repeat. For a future tool that writes externally,
persist the chosen action and its arguments before dispatch, reuse a
stable key per invocation and action with the receiving service, and save
the receipt. If the service cannot deduplicate or confirm an uncertain
result, pause for reconciliation before retrying.
