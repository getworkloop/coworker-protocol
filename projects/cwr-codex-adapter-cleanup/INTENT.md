# RBel Codex adapter cleanup intent

## Purpose

Make RBel the entry point for running a Codex coworker. Move adapter orchestration and shared tool-call behavior from Rust into Bel so coworkers can read, change, and verify it alongside the CWR rules it implements.

## Current State

The live Roller walkthrough exercises a tool declared in Bel, advertised to Codex by the Rust adapter, and dispatched through CWR. PR #101 verified both seeded and unseeded rolls and checked that tool calls stay associated with the active response. Rust still participates in schema projection, argument decoding, and routing calls to CWR. The live walkthrough gives us a working path for identifying which of those decisions can move into Bel.

The live hook already runs inside RBel. It calls a native primitive that delegates to a Rust adapter, which starts and drives the Codex app-server. RBel has subprocess operations that provide a starting point for moving lifecycle control into Bel.

## End State

Starting the adapter loads an RBel entry point. Bel decides when to start and stop Codex and how to drive a coworker turn. Codex runs as a child service. The RBel Codex adapter owns app-server initialization and the request and event exchange in Bel. The Pocket Monsters coworker owns its prompts and private GM notes in Bel.

RBel owns tool declarations and shared tool-call behavior, including how CWR resolves declared actions, validates inputs, and associates calls and results with the active response. Rust handles Codex transport, host I/O, and the translation needed at that boundary. Each migrated behavior has a single implementation in Bel, and the Rust implementation it replaces is removed.

Once the RBel Codex adapter drives the live workflow, remove the Rust executable (`coworkers/rbel-codex/src/main.rs`) and its evaluator bridge (`coworkers/rbel-bootstrap/codex_adapter.rs`). Remove `coworkers/rbel-bootstrap/adapter_frame.rs` once a reference check confirms it has no remaining callers. Remove the Codex-specific registration, dispatch, and adapter state from the shared evaluator while keeping generic process and stream support.

## Constraints

- Remove the native `rbel/codex-turn` primitive and migrate its callers to the RBel Codex adapter. Use provider-independent host operations for process and stream access.
- Keep tool declarations and shared runtime behavior in RBel. Keep Codex transport and host I/O at the adapter boundary.
- Preserve action contracts, session ownership, response attribution, and thread and turn isolation. Preserve text-only responses.

## Judgement Guidance

Start with the live Roller path. Use the existing subprocess operations to start the app-server, exchange messages over pipes, and clean up the child. If that exposes a reusable gap, extend the process library or add a small standard library such as `std/exec`. Keep process and stream operations reusable across providers. Let the RBel Codex adapter define app-server initialization, request IDs, and event handling. Add only the host operations the walkthrough needs. Follow schema projection, argument conversion, and routing to find decisions about CWR behavior that Rust still makes. Move those decisions into Bel and remove the superseded Rust code once callers use the Bel path. Keep Codex wire handling, including matching incoming events to the correct Codex thread and turn, at the adapter boundary.

## Escalation Conditions

Raise changes to shared action contracts, session authority, or attribution guarantees with Randall. Identify the workflow that would be affected.

## Verification Steps

- Verify that the retired Rust files and their build and runtime references are gone. Confirm that the evaluator no longer registers `rbel/codex-turn` and that the live walkthrough runs through the RBel Codex adapter.
- Start the adapter through RBel. Verify that loading the entry point leaves Codex stopped, the first coworker turn starts the app-server, and subsequent turns reuse the same healthy process. Verify that shutting down the adapter releases the child process.
- Verify that the process library can start, communicate with, and stop a test child. Exercise app-server initialization and a turn through the RBel Codex adapter.
- Trace a call through the adapter and runtime to verify that Bel makes the migrated decisions and the old Rust implementations are gone.
- Run the live Roller walkthrough with a seeded and an unseeded roll. Check that Codex receives the results CWR recorded for the active response.
- Run the existing adapter and runtime checks for text-only responses, duplicate delivery, undeclared tools, completed parent invocations, and cross-turn isolation.

## Activation / Revalidation

This intent is inactive. Revalidate it with Randall when the cleanup is needed for the Motherboard acceptance case or when the workspace priority changes.

## Appendix

- [Parent Coworker Runtime intent](../../areas/cwr/INTENT.protected.rbel.md)
- [RBel subprocess operations](../../areas/rbel/subprocess.rbel.md)
- [RBel intent](../../areas/rbel/INTENT.protected.rbel.md)
- [Live Roller walkthrough](https://github.com/getworkloop/coworker-protocol/blob/385d7f9b198bf98bf99c8a034e32f8b14167fcaa/areas/cwp/text-adventuring/live-roller-tool.rbel.md)
- [PR #101](https://github.com/getworkloop/coworker-protocol/pull/101)
