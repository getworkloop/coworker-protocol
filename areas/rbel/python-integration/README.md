# RBel in Python

**Architecture direction:** RBel embedding exposes general host services such as I/O, HTTP, and process access. CWR embedding owns model-facing operations and provider integrations, including OpenResponses and OpenRouter Decisions. CWR adapters may use RBel host I/O. The current prototype binds `openrouter.decisions` directly as an RBel capability; that is an implementation to move into CWR, not the intended language-level contract. The current-state descriptions below describe the prototype; earlier plans that place model operations in the RBel host are superseded.

Formalize RBel as an embeddable runtime: retain the VM while host applications supply services through named capabilities. The standalone CLI may continue to use Rust host services. The first milestone proves Rust and then Python with the active-voice reviewer; JavaScript is the next planned host.

**Status:** The Rust host and Python Wasm host execute named capabilities. Non-streaming OpenResponses and OpenRouter Decisions have been exercised live, and the reviewer has saved and reopened a live RBel assessment. Streaming and JavaScript hosting remain future work. The reviewer uses RBel assessment logic with Python-provided model transport.
**Owner:** Unassigned; Randall is guiding the direction.
**Dependencies:** RBel and its Wasm build, a Python Wasm host, and host-provided model access. The RBel Jev experiment uses the host-provided Decisions capability.
**Next action:** Review the experimental host ABI and assessment accuracy, then plan streaming and the JavaScript host.

- [Adapters and capabilities](memos/adapters-and-capabilities.md)
- [Host-boundary investigation](../../../memos/investigations/rbel-host-boundary.md)
- [Strategic Intent](python-integration.strategic.intent.md)
- [Tactical Intent](python-integration.tactical.intent.md)
- [RBel Intent](../INTENT.md)
- [Writing graders](../../../projects/writing-graders/README.md)
