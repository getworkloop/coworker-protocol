# RBel in Python

The RBel VM runs inside a Python application through Wasmtime. The host binds general capabilities such as HTTP; the Coworker Runtime ([[CWR]]) owns model adapters, while the Coworker Protocol ([[CWP]]) defines cooperation contracts.

The Rust and Python hosts exercise complete-response OpenResponses and OpenRouter Decisions calls. The Python CWR interface is experimental: it does not yet implement CWP grants, invocation records, streaming, or cancellation. Async host capabilities and TypeScript hosting are planned; see the async host Intent below.

To build and test the Python Wasm bridge from the repository root:

```sh
sh areas/rbel/python-integration/build-wasm.sh
python3 -m venv /tmp/rbel-host-venv
/tmp/rbel-host-venv/bin/pip install -r areas/rbel/python-integration/requirements.txt
/tmp/rbel-host-venv/bin/python areas/rbel/python-integration/test_embedding.py
```

**Owner:** Unassigned; Randall is guiding the direction.

**Next action:** Extend the [continuation spike](../../../experiments/async-host/README.md) to the capability boundary and a real stateful stream, then assess migration scope.

The default Wasm artifact is `~/.cache/rbel/rbel-python-bridge.wasm`; set `RBEL_WASM` to override it for building and testing. The host reads complete named documents and RBel interprets their directives. The default Wasmtime host does not preopen a filesystem for nested document loads.

- [Adapters and capabilities](memos/adapters-and-capabilities.md)
- [Host-boundary investigation](../../../memos/investigations/rbel-host-boundary.md)
- [Strategic Intent](python-integration.strategic.intent.md)
- [Tactical Intent](python-integration.tactical.intent.md)
- [Async host tactical Intent](async-host.tactical.intent.md)
- [RBel Intent](../INTENT.md)
