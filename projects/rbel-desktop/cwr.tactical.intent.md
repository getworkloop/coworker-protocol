# Expose CWR conversations to TypeScript

## Purpose

For [milestone 3](INTENT.md), let an application use CWR without writing RBel expressions or depending on GraphQL. Build the library in `areas/cwr/integrations/typescript/` on the [RBel integration](rbel.tactical.intent.md).

## End State

A caller can load a pack, open or create a conversation, read messages, send text and observe replies asynchronously. Use the conversation and person already created by Hello Assistant. Preserve CWR references, authorship, reply links and errors. Keep authorization and dispatch in the [runtime](../../areas/cwr/runtime.rbel.md).

The exact TypeScript method names and event delivery mechanism remain open. A final text result alone cannot establish who replied to which message.

## Verification

Subscribe before sending. Run the [two turns](host.tactical.intent.md) through the typed API. Compare the observed records to a fresh read of the same conversation. Each reply must appear once, point to its own source message and carry the assistant identity. End the subscription and dispose of the runtime. Check that an unauthorized operation is rejected by CWR.
