# Discover and call a software coworker from Desktop

## Purpose

A person asks “What time is it in Tokyo?” in Hello Assistant. The assistant
finds a clock coworker, requests the time and publishes the answer in the
same conversation. Adding a coworker should require no UI or model-specific
knowledge of that coworker.

## Current state

[Hello Assistant](../../areas/cwr/scenarios/hello-assistant.rbel.md) now
uses the [TypeScript host clock](../../areas/cwr/integrations/typescript/clock.ts).
In the December 15 Desktop check, Codex listed actions and called
`@clock--get--time` with `Asia/Tokyo`. CWR recorded the child result at
09:59:08 GMT+9 on December 16. The conversation showed one assistant reply
with 9:59 AM JST after a page reload. This implements the synchronous part of the
[working context memo](../../areas/cwr/memos/desktop-working-context-and-actions.md).

## End state

CWR offers the caller an authorized address and contract. A caller who knows
the address can skip discovery. Both paths validate the current binding,
grants and input before running software. The caller receives the recorded
outcome and chooses what to publish. The provider translates generic calls.

## Constraints and judgment

Use the existing session and parent invocation. Keep the clock outside the
conversation and give it only the host access it needs. Start with one
declared software action per integration and synchronous execution. Keep
asynchronous delegation and durable recovery for later. Raise any need to
change the frontend contract or expand access to unrelated actions.

## Verification

Use a fixed clock to check discovery, direct calls, rejection, repeated call
IDs and reply links. In an isolated Desktop workspace, send the Tokyo question
through the composer. Compare the displayed reply with the clock outcome.
Confirm discovery precedes invocation and only the explicit reply is published.
