# Talk to Hello Assistant in Workloop Desktop

A person should be able to open a workspace and continue a conversation
with the same [Hello Assistant](../../areas/cwr/scenarios/hello-assistant.rbel.md)
they can run in the RBel REPL. The pack should work unchanged in both places.

[TypeScript](../../areas/rbel/integrations/typescript/intent.rbel.md) keeps
the program running while the workspace is open. CWR decides who can act
and records who replied to whom. Desktop presents those records through
its existing conversation view.

Ask the assistant to remember “kestrel”, then ask which word it remembers.
Both replies should appear once, linked to the right messages. A separate
workspace should have its own conversation. Closing the workspace should
release the evaluator and stop its Codex process.
