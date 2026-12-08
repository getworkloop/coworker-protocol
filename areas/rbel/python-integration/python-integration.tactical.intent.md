# RBel in Python: tactical Intent

**Architecture direction:** RBel embedding exposes general host services such as I/O, HTTP, and process access. CWR embedding owns model-facing operations and provider integrations, including OpenResponses and OpenRouter Decisions. CWR adapters may use RBel host I/O. The current prototype binds `openrouter.decisions` directly as an RBel capability; that is an implementation to move into CWR, not the intended language-level contract. The current-state descriptions below describe the prototype; earlier plans that place model operations in the RBel host are superseded.

## Purpose

Establish the RBel host boundary in Rust, then demonstrate it from Python by connecting the active-voice reviewer to RBel assessment logic.

## End State

Python can invoke multiple RBel programs and receive results. The reviewer uses that integration for RBel assessment, with Python supplying model access. Original results and corrections persist separately.

## Parent intents

- [RBel in Python strategic Intent](python-integration.strategic.intent.md).
- [Active-voice review](../../../projects/writing-graders/active-voice-review.tactical.intent.md).

## Current State and prerequisites

The Rust host and Python Wasm bridge now bind named capabilities. Live and simulated tests exercised Luna via the RBel OpenResponses adapter, Jev via openrouter.decisions, and review correction persistence. The ABI is experimental; streaming and JavaScript hosting remain future work. See the [host-boundary investigation](../../../memos/investigations/rbel-host-boundary.md) for the earlier baseline.

## Boundaries and judgment

After establishing the Rust boundary, investigate Wasm with Python hosting the runtime and supplying model access. If needed capabilities do not yet work in Wasm, use a native subprocess fallback. Support different RBel programs without building an exhaustive host API. Keep Python's local UI and review persistence; move assessment decisions and prompts into RBel. Choose the host API and data exchange during implementation.

## VM and host boundary

Keep the RBel runtime and VM. Separate execution from host-provided external services; the standalone CLI can retain Rust services while embedded hosts provide their own. Investigate the existing Rust I/O bridges and Wasm build before choosing whether and how to reuse them.

## Host bindings

Programs request named capabilities and Python binds their implementations. Missing requested bindings fail clearly. The first calls return complete responses; investigate streaming as a follow-up for broader usefulness, with cost and design still to be measured. Keep the RBel-facing contract consistent across Wasm and the native fallback, and usable by future hosts such as JavaScript. Rust and Python are the first milestone; JavaScript is the next planned host. Re-evaluate the RBel host boundary so host languages can supply services such as HTTP.

## Order of work

First define and exercise a Rust host capability boundary with test callbacks, host-provided HTTP and openrouter.decisions. Implement a non-streaming RBel OpenResponses adapter and exercise it against a compatible endpoint, then verify a separate real OpenRouter/Jev decisions call. Replace the RBel experiment's curl subprocess with the Rust host implementation. Next expose the same RBel-facing behavior to Python through Wasm and connect the reviewer, using a native subprocess fallback if needed. JavaScript follows the Rust and Python milestone.

## Verification

- In Rust, test bound callbacks, missing binding and host errors, an OpenResponses request via host HTTP, and a separate real openrouter.decisions/Jev request without the RBel curl subprocess.
- Run two distinct RBel programs from Python with bound host functions; verify results, missing binding errors, and failure handling.
- Exercise Luna and Jev through the host capability on a real repository document. Verify source-matched clauses and the stated denominator.
- Correct a classification and reopen the review with both original and correction intact.
- Identify the runtime path used and explain any Wasm limitation or fallback.

## Revalidation

Recheck when the runtime boundary, host capabilities, or assessment behavior changes.
