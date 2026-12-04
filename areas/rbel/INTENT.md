# RBel intent

## Purpose

Give people, AI, and software a shared source for understanding why a program exists, running it, and checking its behavior. RBel (Readable Bel, pronounced “rebel”) brings explanations, Bel code, and executable examples together in one document. It lets readers follow Coworker Protocol’s rules into the code that carries them out.

## Current State

The language draft describes prose, string, code, and example blocks and the directives that control them. The CLI and interactive REPL run documents and expressions; a test harness checks executable examples. Some language examples and proposed features remain marked as pending, including string interpolation.

The workspace includes Paul Graham’s Bel guide and source, the RBel reader and execution rules, and host code that runs them. The draft and implementation still need to be checked against one another as features become executable.

The [implementation plan](implementation-plan.md) records language work. Its priorities are subordinate to the [Motherboard milestone](../../projects/motherboard/INTENT.md): only RBel changes needed for one real AI coworker to complete that case take priority. Unrelated language improvements are deferred.

## End State

A reader can understand a program’s purpose from its prose, run its active code, and check its examples against their stated results. The same definitions behave consistently when loaded from a document, evaluated through the CLI, or used interactively.

Coworkers can change how the implementation executes a program without changing what the program means. Explanations and runnable examples make those meanings available to people, AI, and software working from the same source.

## Constraints

- Apply the [coworkerprotocol.org intent](../../INTENT.md).
- Prefer the VM for performance optimizations. Plain `.bel` implementation files, including the bootstrap, may also change. Avoid changing `.rbel.md` files for performance where possible. Keep `areas/rbel/rbel.rbel.md` and `areas/rbel/bel.rbel.md` unchanged in performance work, and use their definitions and examples to verify behavior.
- Keep RBel grounded in Bel. Where RBel does not define behavior, use Bel; where neither defines it, exercise judgment and explain consequential choices.
- Keep prose as guidance about purpose and design. Use executable blocks for computation and string blocks when text must be available to code.
- Evaluate active code in document order. Run example blocks when checking examples, rather than during ordinary document execution. Do not evaluate blocks marked `pending`.
- Follow the [RBel style guide](./style-guide.rbel.md): introduce ideas before their code, define dependencies before use, and place runnable examples beside the rules they illustrate.
- Make host operations and the resources they can affect clear before asking someone to run a document. Use disposable resources in examples that exercise file effects.

## Tradeoffs

Prioritize the RBel execution and host operations needed for the Motherboard acceptance case. Use existing language behavior where it suffices.

Prefer a small language whose meaning readers can follow over additional syntax or implementation machinery. Optimize execution where it helps real programs while preserving the behavior established by the language and its examples.

Specify the results programs can depend on. Leave storage, evaluation techniques, and other implementation choices open when they preserve those results.

## Judgement Guidance

Use a concrete program to judge a proposed feature. Ask whether it helps a reader express an idea, understand its execution, or verify its result. Start with the ordinary case and vary one condition at a time to expose meaningful boundaries.

Keep language behavior in the shared definitions where practical. When a host must supply an operation, explain what it does and keep its meaning consistent with the document that uses it.

## Escalation Conditions

Raise proposed changes to Bel compatibility, the separation of prose and execution, or behavior that existing programs depend on with Randall. Explain the program or example affected and the decision needed. Resolve disagreements between the language’s explanation and intended executable behavior before treating either as settled.

## Verification Steps

- Run a document with dependent code blocks and confirm they evaluate in order with the expected bindings and results.
- Run it normally and in example-checking mode. Confirm ordinary execution skips examples, checking mode verifies their expectations, and both skip pending blocks.
- Check examples with matching results, mismatches, and expected errors; confirm the reported outcomes distinguish them.
- Evaluate the same definitions through document loading, CLI expressions, and the REPL and confirm consistent language behavior.
- Run the Bel language examples against the available evaluators and investigate differences before accepting an optimization.
- Use RBel definitions in a complete CWP example so readers can follow its explanation, execution, and recorded result together.

## Activation / Revalidation

Use this intent when changing RBel’s language rules, document reader, CLI, REPL, or execution implementation. Revisit it when a real program cannot express its purpose clearly, an implementation changes observable language behavior, or examples no longer support the explanations beside them.

## Appendix

- [Parent coworkerprotocol.org intent](../../INTENT.md)
- [RBel language draft](./rbel.rbel.md)
- [Bel guide and source](./bel.rbel.md)
- [Bel source completion intent](../../projects/bel-source-completion/INTENT.md)
- [Global assignment warnings intent](../../projects/rbel-global-assignment-warnings/INTENT.md)
- [Library naming intent](../../projects/rbel-library-naming/INTENT.md)
- [Implementation plan](./implementation-plan.md)
- [CLI behavior](./cli.rbel.md)
- [REPL](./repl.rbel.md)
- [Bel language checks](./tests.rbel.md)
- [Writing style](../../memos/policies/writing-style.md)
- [Coworker Protocol intent](../cwp/INTENT.md)
- [RBel performance project intent](../../projects/rbel-performance/INTENT.md)
