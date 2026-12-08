# RBel host boundary investigation

December 8, 2026. Investigation only; no embedding API has been implemented.

## Findings

- The VM evaluator dispatches primitives in [base.rs](../../../coworkers/rbel-bootstrap/base.rs). Its ops primitive calls Streams.open; [streams.rs](../../../coworkers/rbel-bootstrap/streams.rs) uses Rust File::open and File::create and maintains stream handles and bit state.
- The evaluator's rbel-host-call is an internal execution form. Its name alone does not establish a Python callback registry. Primitive bindings are installed by bootstrap_core and the evaluator is not exposed as a documented embedding API.
- The documented wasm32-wasip1 build completed locally. Wasmtime CLI ran --eval t nil successfully. A test of ops on a temporary file failed without a preopened directory and succeeded when Wasmtime was given --dir /tmp. Existing file I/O therefore works through Rust/WASI and host-granted filesystem access.
- The current artifact is a WASI command with CLI and stdin entry points, not a demonstrated callable evaluator or generic imported callback interface. Native child processes and the existing curl-based Jev transport are unavailable on WASI.
- Wasmtime CLI and the Rust Wasm target were available; Python's wasmtime package was not installed. Python embedding and callbacks were not tested. No streaming or callback overhead measurements were made.

## Next experiment

Keep the VM and investigate an explicit host capability dispatcher at the existing primitive boundary. Prove one named complete-response callback from an RBel program through Wasm to a Python function and back, including a missing-binding error and host error. Verify a second capability or program. Compare the same RBel-facing behavior with a native host path before moving the Luna and Jev assessment into RBel. File streams have stateful semantics, so do not assume a single JSON callback can replace them without further design. Streaming is a follow-up.
