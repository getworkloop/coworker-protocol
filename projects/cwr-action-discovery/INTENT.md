# Discover and call a software coworker from Desktop

## Purpose

A person asks “What time is it in Tokyo?” in Hello Assistant. The assistant
finds a clock coworker, requests the time and publishes the answer in the
same conversation. Adding a coworker should require no UI or model-specific
knowledge of that coworker.

## Desired outcome

CWR offers the caller an authorized address and contract. A caller who knows
the address can skip discovery. Both paths validate the current binding,
grants and input before running software. The caller receives the recorded
outcome and chooses what to publish. The provider translates generic calls.

## Context

The clock gives Hello Assistant a small action with an answer that a
reviewer can check independently of the model.

## Constraints

Use the existing session and parent invocation. Keep the clock outside the
conversation and give it only the host access it needs.

## Values

Favor a complete, traceable request over broader discovery. Start with one
declared software action per integration and synchronous execution. Keep
asynchronous delegation and durable recovery for later.

## Risk Tolerance

Try different discovery paths with a fixed clock. Each path must check the
current grant before running the action.

## Escalation Conditions

Raise any need to change the frontend contract or expand access to
unrelated actions with the contract or grant owner.

## Measures

Use a fixed clock to check discovery, direct calls, rejection, repeated call
IDs and reply links. In an isolated Desktop workspace, send the Tokyo question
through the composer. Compare the displayed reply with the clock outcome.
Confirm discovery precedes invocation and only the explicit reply is published.

## Activation

Use this intent for the first software action in Hello Assistant.

## Revalidation

Recheck when discovery, grants or provider calls change.

## Deactivation

The example is complete when the fixed clock and Desktop checks pass.

## Appendix

[Hello Assistant](../../areas/cwr/scenarios/hello-assistant.rbel.md)
