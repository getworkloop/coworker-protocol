# RBel Hello World intent

## Purpose

Get RBel running as a programming language. Demonstrate that one literate source can explain a program, execute it, and verify its behavior.

## Current State

The RBel language draft describes the document format. The first checkpoint is to verify that the repository launcher writes the expected greeting to stdout. Document scanning comes after that checkpoint.

## End State

A coworker can run one small `.rbel.md` file containing prose, executable Bel, and a verification example. Running the file produces the expected greeting. Checking it separately verifies the example and reports a clear failure when the expected result is deliberately changed.

## Constraints

Use the same source file for execution and verification. Example blocks run during checks. Follow the block conventions in the RBel language draft.

Use Rust for host I/O and the minimum machinery needed to load and start Bel. Implement as much of RBel in Bel as possible, including document scanning, example checking, and REPL behavior.

## Tradeoffs

Prioritize a repeatable workflow over broad language coverage or runtime performance.

## Judgement Guidance

Choose the simplest implementation that demonstrates the workflow and preserves the intended Bel behavior for the example.

When deciding where a behavior belongs, ask whether it can run once the initial Bel code is loaded. If it can, prefer Bel. Keep host operations behind the same interface for the native and Wasm builds.

## Escalation Conditions

Raise any ambiguity in the language draft that would materially change how coworkers write, run, or check RBel documents.

## Verification Steps

1. Run the document with `rbel hello.rbel.md` and confirm it produces the expected greeting.
2. Run `rbel check hello.rbel.md` and confirm the example passes.
3. Change the expected result in a copy and confirm the check fails with a diagnostic that identifies the mismatch.
4. Run `rbel` with no arguments and confirm the REPL evaluates an expression and prints its result.
5. Repeat the same checks with the runtime built for Wasm and confirm equivalent results.

## Activation / Revalidation

Use this intent for the first runnable RBel milestone. Revisit it if the proposed verification requires changing the language conventions.

## Appendix

- [Workspace intent](../../INTENT.protected.rbel.md)
- [RBel language draft](../../areas/rbel/rbel.rbel.md)
- [Bel guide and source](../../areas/rbel/bel.rbel.md)
