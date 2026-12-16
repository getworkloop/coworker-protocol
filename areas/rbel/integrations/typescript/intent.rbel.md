# Keep RBel state available to TypeScript

A TypeScript application should be able to load a program, call it again
later and continue with the state the program created. For example,
[Hello Assistant](../../../cwr/scenarios/hello-assistant.rbel.md) opens a
conversation when it loads. The next call should find that conversation
without running setup again.

The application chooses which documents to supply and when to close the
evaluator. RBel resolves imports and controls namespaces and exports.
Applications can share compiled Wasm while keeping each workspace’s
bindings private. User text must survive the round trip as data, including
quotes, newlines and Unicode.

The [session tests](test.ts) read the conversation twice, check that examples
stay inert and verify that a second evaluator cannot see private bindings.
A missing import should identify the path the host needs to supply.
