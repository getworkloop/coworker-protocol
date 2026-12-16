# RBel document checking intent

## Purpose

Make `rbel check <file>` evaluate a literate RBel document and verify its examples.

## Current State

The RBel draft describes code and example blocks, and the authority document provides two concrete examples. The repository launcher has a reader probe.

## End State

A coworker can check a literate document through the CLI, reproduce both expected results, and see a diagnostic and failing exit status for a mismatch.

## Constraints

Read the document, evaluate code blocks in order, and evaluate and compare examples against their expected results. Implement scanning and checking in Bel where practical.

## Tradeoffs

Prioritize a working end-to-end check of a small document over broad document coverage.

## Judgement Guidance

Start with a small example through the CLI as the Bel evaluator comes up. Use the authority example for the acceptance check.

## Escalation Conditions

Raise ambiguities that would materially change block interpretation or what constitutes a passing example.

## Verification Steps

Run `rbel check projects/cwp-launch/examples/document-edit/trace.rbel.md` from the repository root and confirm all eight examples pass. Change one expected result in a copy and confirm the command reports the mismatch and exits nonzero.

Verify that both runs report each example and its duration, then summarize the counts and total duration. Use the [RBel CLI policy](../../areas/rbel/cli.rbel.md#check-output) for the output criteria.

## Activation / Revalidation

Use this intent for `rbel check`. Revisit it if the block conventions or expected check behavior change.

## Appendix

- [Workspace intent](../../INTENT.protected.rbel.md)
- [Bel execution intent](../bel-execution/INTENT.md)
- [CWP document edit walkthrough intent](../../projects/cwp-launch/document-edit-walkthrough/INTENT.md)
- [RBel language draft](../../areas/rbel/rbel.rbel.md)
