# RBel host boundary investigation

RBel runs its VM in Rust. A host can bind named callbacks so a program can
request services, such as HTTP, while the host controls their implementation.

## What we found

RBel's file operations dispatch into [Rust stream code](../../coworkers/rbel-bootstrap/streams.rs), which opens files and maintains stream state. The Wasm
command runs under Wasmtime; a file-open probe failed without a preopened
directory and succeeded when the host granted access. File streams are stateful
and need their own embedding design.

The Rust host and the Python Wasm bridge now support named callbacks. Tests
exercise successful calls, missing bindings, host errors, and document loading.
The bridge accepts complete documents and lets RBel interpret their directives.
The default Python host does not preopen a filesystem for nested document loads.

The ABI is experimental. Streaming, cancellation, and additional hosts need
further work. See the [Python integration](../../areas/rbel/python-integration/README.md)
for build instructions and current status.
