# Embed RBel in TypeScript

## Purpose

For [milestone 1](INTENT.md), let a TypeScript caller load a real RBel program once and work with its state across calls. Build the reusable library in `areas/rbel/integrations/typescript/`.

## Current State

The [browser host](../../site/tools/runtime.ts) supplies a named source map. The [Wasm bridge](../../coworkers/rbel-bootstrap/wasm_host.rs) has several evaluation paths with different lifetimes. Supplying only the top-level scenario to the Python host failed on a nested import.

## End State

The caller can create and dispose of an evaluator, supply named sources, invoke RBel with data and receive results or errors. RBel resolves aliases, relative paths, namespaces and exports. Keep CWR-specific names in the test fixture.

## Verification

1. Load [Hello Assistant](../../areas/cwr/scenarios/hello-assistant.rbel.md) unchanged. Inspect the graph, session and conversation without launching Codex. Confirm example blocks did not execute.
2. Read the same conversation on a later call. Round-trip quotes, Unicode and newlines as data. Confirm a second evaluator cannot see the first one's private bindings.
3. Omit a nested source and check that the error identifies the missing document. Restore it and repeat the load in a fresh evaluator.
