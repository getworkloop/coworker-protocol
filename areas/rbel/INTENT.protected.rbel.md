# RBel intent

## Purpose

Give people, AI, and software a shared source for understanding why a program exists, running it, and checking its behavior. RBel (Readable Bel, pronounced “rebel”) brings explanations, Bel code, and executable examples together in one document. It lets readers follow Coworker Protocol’s rules into the code that carries them out.

## Desired outcome

A reader can understand a program’s purpose from its prose, run its active code, and check its examples against their stated results. The same definitions behave consistently when loaded from a document, evaluated through the CLI, or used interactively.

Coworkers can change how the implementation executes a program without changing what the program means. Explanations and runnable examples make those meanings available to people, AI, and software working from the same source.

The [RBel performance area](performance/INTENT.md) guides how RBel can discover more efficient ways to run unchanged programs and how AI coworkers can improve those choices over time.

## Context

The CLI and interactive REPL run RBel documents and expressions, and a test harness checks executable examples. The workspace contains the Bel source, RBel reader and execution rules, and host code.

The [Motherboard milestone](../../projects/motherboard/INTENT.md) needs the evaluator and host operations to run one AI coworker through CWR.

## Constraints

- Apply the [coworkerprotocol.org intent](../../INTENT.protected.rbel.md).
- Prefer the VM for performance optimizations. Plain `.bel` implementation files, including the bootstrap, may also change. Avoid changing `.rbel.md` files for performance where possible. Keep `areas/rbel/rbel.rbel.md` and `areas/rbel/bel.rbel.md` unchanged in performance work, and use their definitions and examples to verify behavior.
- Design RBel’s vocabulary for the person reading the program.
- Design RBel’s vocabulary independently. Keep the original Bel reference intact and expose its operations through `bel/*`. Running unmodified Bel programs is outside RBel’s goals.
- Keep prose as guidance about purpose and design. Use executable blocks for computation and string blocks when text must be available to code.
- Evaluate active code in document order. Run example blocks when checking examples, rather than during ordinary document execution. Do not evaluate blocks marked `pending`.
- Follow the [RBel style guide](./style-guide.rbel.md): introduce ideas before their code, define dependencies before use, and place runnable examples beside the rules they illustrate.
- Make host operations and the resources they can affect clear before asking someone to run a document. Use disposable resources in examples that exercise file effects.

## Values

**Strategic precision, tactical ambiguity.** Specify what a program can rely on. Leave implementations free to choose how to deliver it. When it’s unclear whether an observed behavior deserves a guarantee, name a program that needs it, explain what could go wrong if it varied, and choose the least restrictive rule that prevents that failure.

An execution trace shows what happened in one run. Use Bel’s definitions and RBel’s executable examples to identify what every run must preserve, including results, errors, object identity, mutation, redefinition and the required order of effects. Where the program, language and host allow several outcomes, any of them is valid.

For example, a worker must receive a commit receipt before sending a reply that includes it. An independent request may finish before or after that reply. The number of interpreter steps an expression takes is an implementation detail. Evaluators may choose different yield points while respecting atomic sections and the [host’s guarantees](../../coworkers/rbel-bootstrap/scheduling/README.md#contract) for cancellation, progress and resource limits.

**Clarity for the reader.** When several designs meet the same requirements, favor the one that makes it easiest to express the work, understand its execution and verify the result. Prioritize execution and host operations needed for the Motherboard acceptance case. Use existing language behavior where it suffices. Keep language behavior in shared definitions where practical and host I/O in adapters.

## Risk Tolerance

Experiment with representations, caches and scheduling on disposable workloads. If an optimization depends on an assumption that may no longer hold, fall back to ordinary evaluation before risking a stale result or a repeated effect.

## Escalation Conditions

Consult Randall before changing Bel compatibility, the separation of prose and execution, or a guarantee that existing programs depend on. Show the affected program or example and explain the decision needed.

If the language’s explanation and intended executable behavior disagree, resolve the disagreement before relying on either interpretation. Work that is independent of that decision can continue.

## Measures

- Run a document with dependent code blocks and confirm they evaluate in order with the expected bindings and results.
- Run it normally and in example-checking mode. Confirm ordinary execution skips examples, checking mode verifies their expectations, and both skip pending blocks.
- Check examples with matching results, mismatches, and expected errors; confirm the reported outcomes distinguish them.
- Evaluate the same definitions through document loading, CLI expressions, and the REPL and confirm consistent language behavior.
- Run the Bel language examples against the available evaluators and investigate differences before accepting an optimization.
- Vary the turn budget for scheduled work. Check that resuming a wait never repeats a committed effect and that a late reply cannot restart cancelled work. The checks should pass across evaluators with different step counts.
- Use RBel definitions in a complete CWP example so readers can follow its explanation, execution, and recorded result together.

## Activation

Use this intent when changing RBel’s language rules, document reader, CLI, REPL, or execution implementation.

## Revalidation

Revisit this intent when a real program cannot express its purpose clearly, an implementation changes behavior a program relies on, or examples leave a guarantee unclear.

## Deactivation

This intent applies across evaluator versions until it is replaced or retired.

## Appendix

- [Why RBel leaves interpreter step counts open](../../memos/posts/2027-01-01-strategic-precision-tactical-ambiguity.md)
- [Parent coworkerprotocol.org intent](../../INTENT.protected.rbel.md)
- [RBel language draft](./rbel.rbel.md)
- [Bel guide and source](./bel.rbel.md)
- [Bel source completion intent](../../projects/bel-source-completion/INTENT.md)
- [Global assignment warnings intent](../../projects/rbel-global-assignment-warnings/INTENT.md)
- [Library naming intent](../../projects/rbel-library-naming/INTENT.md)
- [Implementation plan](./implementation-plan.md)
- [CLI behavior](./cli.rbel.md)
- [REPL](./repl.rbel.md)
- [Bel language checks](./tests.rbel.md)
- [Exact integer interchange](./large-integers.rbel.md)
- [Writing style](../../memos/policies/writing-style.md)
- [Coworker Protocol intent](../cwp/INTENT.protected.rbel.md)
- [RBel performance project intent](../../projects/rbel-performance/INTENT.md)
