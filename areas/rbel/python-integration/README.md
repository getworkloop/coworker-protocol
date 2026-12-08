# RBel in Python

**Architecture direction:** RBel embedding exposes general host services such as I/O, HTTP, and process access. The Coworker Runtime ([[CWR]]) embedding owns model-facing operations and provider integrations, including OpenResponses and OpenRouter Decisions. CWR adapters may use RBel host I/O. The CWR OpenRouter Decisions adapter now uses the RBel HTTP capability. The CWR model-operation contract and Coworker Protocol ([[CWP]]) authorization integration remain experimental.

Formalize RBel as an embeddable runtime: retain the VM while host applications supply services through named capabilities. The standalone CLI may continue to use Rust host services. The first milestone proves Rust and then Python with the active-voice reviewer; JavaScript is the next planned host.

**Status:** The Rust host and Python Wasm host execute named capabilities. Non-streaming OpenResponses and OpenRouter Decisions have been exercised live, and the reviewer has saved and reopened a live RBel assessment. Streaming and JavaScript hosting remain future work. The reviewer now embeds CWR; its two model adapters use Python-provided HTTP.
The Wasm bridge accepts complete named documents and uses the RBel document loader before evaluating an expression. Python reads the supplied files; the default Wasmtime host does not preopen a filesystem for nested document loads. Rebuild the bridge after changing the ABI.

**Owner:** Unassigned; Randall is guiding the direction.
**Dependencies:** RBel and its Wasm build, a Python Wasm host, and host-provided model access. The Jev experiment uses the CWR Decisions adapter over host-provided HTTP.
**Next action:** Validate the experimental CWR Python interface and develop the CWP model-operation contract; streaming and JavaScript hosting remain future work.

- [Adapters and capabilities](memos/adapters-and-capabilities.md)
- [Host-boundary investigation](../../../memos/investigations/rbel-host-boundary.md)
- [Strategic Intent](python-integration.strategic.intent.md)
- [Tactical Intent](python-integration.tactical.intent.md)
- [RBel Intent](../INTENT.md)
- [Writing graders](../../../projects/writing-graders/README.md)
