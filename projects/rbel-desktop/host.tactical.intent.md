# Run the existing Codex adapter through Wasm

## Purpose

For [milestone 2](INTENT.md), let the [persistent evaluator](rbel.tactical.intent.md) run two sequential Codex turns using the unchanged RBel adapter.

## Current State

Native process launch requires Unix. Asynchronous capability calls alone do not supply RBel stream handles. The [host catalog](hello-assistant-host.md) describes all eight operations, their return values and failure cases.

## End State

The TypeScript host supplies the process and pipe operations used by the adapter. Reads can wait without blocking the host event loop. RBel retains control of JSON messages, deadlines, thread selection, response matching and recovery. The exact bridge remains open.

## Verification

Exercise the catalog's scripted pipe checks before a live turn. Include partial lines, timeout, EOF and cleanup while a read is pending. Confirm the host can service another event during a wait.

With a signed-in local Codex installation, run the [two-message check](INTENT.md) through `hello/say`. Verify one initialization, two fresh Codex threads and history supplied by CWR. Force a failure and confirm the next call initializes a new server. Call `hello/stop` and check that no process or open pipe remains.
