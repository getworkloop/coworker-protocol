# Talk to Hello Assistant in Workloop Desktop

## Purpose

Let people try a working RBel assistant without having to use the REPL.

## Desired outcome

A person should be able to open a workspace and continue a conversation
with the same [Hello Assistant](../../areas/cwr/scenarios/hello-assistant.rbel.md)
they can run in the RBel REPL. The pack should work unchanged in both places.

## Context

[TypeScript](../../areas/rbel/integrations/typescript/intent.rbel.md) keeps
the program running while the workspace is open.

## Constraints

CWR decides who can act and records who replied to whom. Desktop presents
those records through its existing conversation view.

## Values

When presentation choices compete, favor the one that makes it easiest to
see who replied to which message, even when replies arrive out of order.

## Risk Tolerance

Use disposable workspaces to test restarts and shutdown. A leaked process
or a reply visible in a different workspace makes the integration unsafe
to use with private conversations.

## Escalation Conditions

Follow the [CWR escalation conditions](../../areas/cwr/INTENT.protected.rbel.md#escalation-conditions)
if Desktop would need to change who can act or what a recorded reply means.

## Measures

Ask the assistant to remember “kestrel”, then ask which word it remembers.
Both replies should appear once, linked to the right messages. A separate
workspace should have its own conversation. Closing the workspace should
release the evaluator and stop its Codex process.

## Activation

Use this intent when connecting a Desktop workspace to Hello Assistant.

## Revalidation

Recheck when the pack, evaluator lifetime or Desktop conversation view changes.

## Deactivation

The integration is complete when conversation, isolation and shutdown checks pass.

## Appendix

[CWR intent](../../areas/cwr/INTENT.protected.rbel.md)
