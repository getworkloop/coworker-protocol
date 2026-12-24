# RBel in Python

The RBel VM runs inside a Python application through Wasmtime. The host binds general capabilities such as HTTP; the Coworker Runtime ([[CWR]]) owns model adapters, while the Coworker Protocol ([[CWP]]) defines cooperation contracts.

The Rust and Python hosts exercise complete-response OpenResponses and OpenRouter Decisions calls. The Python CWR interface is experimental: it does not yet implement CWP grants, invocation records, streaming, or cancellation. The [TypeScript host](../integrations/typescript/README.md) supports asynchronous capabilities through JSPI.

To build and test the Python Wasm bridge from the repository root:

```sh
sh areas/rbel/python-integration/build-wasm.sh
python3 -m venv /tmp/rbel-host-venv
/tmp/rbel-host-venv/bin/pip install -r areas/rbel/python-integration/requirements.txt
/tmp/rbel-host-venv/bin/python areas/rbel/python-integration/test_embedding.py
```

Rebuild the Wasm module when updating the Python CWR adapter.
`CwrRuntime.run` and `run_adapter` accept string arguments only.
Use `responses` and `decisions` for structured provider inputs.
The host loads the documents and passes each argument as a separate UTF-8
field. Only the receiver is code. For example, this call returns `"café!"`.

```python
host.eval_documents_texts([], "(fn (a b c) (append a b c))", "café", "", "!")
```

The experimental Python adapter takes `CwrRuntime(wasm, post_json)`.
The callback receives the endpoint and the encoded request body as two
strings and returns the complete JSON response as text. Pass the body
directly to the HTTP client as UTF-8. The previous callback accepted a
dictionary. Update custom transports when updating the adapter.
`responses` and `decisions` still return decoded Python values.

**Owner:** Unassigned; Randall is guiding the direction.

The [async example](../../../experiments/async-host/README.md) exercises HTTP in Node and a local Worker. The Python callback still completes synchronously.

The default Wasm artifact is `~/.cache/rbel/rbel-python-bridge.wasm`; set `RBEL_WASM` to override it for building and testing. The host reads complete named documents and RBel interprets their directives. The default Wasmtime host does not preopen a filesystem for nested document loads.

Use `host.eval_text("(fn (text) text)", document)` to pass a Python string or
UTF-8 bytes as an argument. The reader parses the receiver expression. It
receives the text as a Bel string value, with empty text represented by `nil`.
All evaluation methods return text directly through the UTF-8 bridge.
Single text capability arguments and text replies use the same format.
The host opts in separately for calls and results. Older modules and
non-text evaluation results keep their JSON encoding.

Create `RbelHost(wasm, capabilities, reuse_evaluator=True)` to keep a private
evaluator for repeated `eval` and `eval_text` calls in one host instance.
Bindings and mutations carry over between those calls. Each
`eval_documents` call starts a fresh evaluator for its supplied documents.
`eval_documents_text` passes one raw text argument and `eval_documents_texts`
passes zero or more strings. With reuse enabled, either method installs
the new evaluator after a successful call for subsequent
`eval` and `eval_text` calls. If loading a replacement fails, the previous
evaluator keeps its state. The [embedding test](test_embedding.py) exercises
both cases with a counter.

Run `python areas/rbel/python-integration/benchmark_text_delivery.py` with the
same `RBEL_WASM` setting to compare both input paths and evaluator lifetimes
on the checked 8,187-byte review fixture. The timing includes input and
result transfer across the boundary. Wasmtime initialization,
input preparation, and exact result checks take place outside the timer.


- [Adapters and capabilities](memos/adapters-and-capabilities.md)
- [Host-boundary investigation](../../../memos/investigations/rbel-host-boundary.md)
- [Strategic Intent](python-integration.strategic.intent.md)
- [Tactical Intent](python-integration.tactical.intent.md)
- [Async host tactical Intent](async-host.tactical.intent.md)
- [RBel Intent](../INTENT.protected.rbel.md)
