# Root pack and coworker model

Status: agreed design sketch. These RBEL Markdown files describe the target authoring model; the current RBEL and CWR loaders do not evaluate them as written. They are examples for contract and implementation work, not an installable pack or a runtime configuration.

The [workspace](workspace.rbel.md) is a pack opened as the root. It has the same definition shape as a child pack, and uses typed inputs for ordinary values, secrets, and connections. An instance maps inputs into a child pack or coworker. Definition files remain stateless; configured input values, secret references, connection bindings, installed instances, and conversations belong in `cwpdb`. Removing a declaration stops access to its saved state; deletion is a separate operation.

The [assistant](assistant.rbel.md) returns one coworker value. Named prose blocks supply its prompt, a named code block assembles its role, and the final unnamed code block supplies the coworker value. The role shares its prompt across Codex and Claude adapters. The coworker declares typed model and effort inputs with defaults, and has Codex and Claude integrations. The model values are provisional.

The proposed file rules are:

- A static `import` binds the imported file's complete value at file scope. Imports may appear anywhere; placing them at the top is a readability convention. Paths resolve relative to the importing file.
- `rbel prose=name` binds its text as a string. `rbel code=name` binds its evaluated value. Repeating a name produces a list of those values in document order.
- Unnamed blocks evaluate in document order; the last unnamed value is the file result. An `example` block is illustrative and does not affect that result.
- The same typed input mechanism applies to packs and coworkers. The containing pack or host supplies an input, subject to its authority rules.

The adapter files in this example refer to CWR's registered Codex and Claude adapters. The integration files compose those references into importable values. The `adapter-ref`, `integration`, `pack`, `coworker`, and Markdown block forms here specify desired authoring behavior, not a supported release contract.

Still to define: evaluation order and forward references for named blocks; validation and error behavior for imports and typed inputs; who may update instance inputs; how a user selects an integration and changes a model during an existing conversation; and how saved choices behave when a definition changes. The current Claude adapter does not accept a reasoning effort parameter. The research child in the workspace's `example` block is illustrative and has no corresponding file in this directory.
