# RBel document checking intent

## Purpose

Make `rbel check <file>` evaluate a literate RBel document and verify its examples.

## Scope

Read the document, evaluate code blocks in order, and evaluate and compare the examples against their expected results. Implement scanning and checking in Bel where practical. Start with a small example through the CLI as the [Bel evaluator](../bel-execution/INTENT.md) comes up. [RBel language draft](../../areas/rbel/rbel.md)

## Verification

Run `rbel check projects/cwp-launch/examples/document-edit/authority.rbel.md` from the repository root and confirm both examples pass. Change one expected result in a copy and confirm the command reports the mismatch and exits nonzero.
