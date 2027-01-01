# Use CWR conversations from TypeScript

## Purpose

An application needs to know who replied and which message prompted the
reply. Returning the assistant’s final text alone loses both facts.

## Desired outcome

The [TypeScript API](mod.ts) lets callers load a pack, open or create a
conversation, read history, send text and observe replies.

## Context

A receipt tells the caller that CWR recorded the post. The reply can
arrive later.

## Constraints

The [runtime](../../runtime.rbel.md) checks grants and dispatches work.

## Values

When replies overlap, use the recorded author and reply link to match a
reply to its request. Arrival order can change.

## Risk Tolerance

A caller can wait for a reply after receiving a receipt. Resending an
accepted post while waiting risks asking the coworker to do the work twice.

## Escalation Conditions

Follow the [CWR escalation conditions](../../INTENT.protected.rbel.md#escalation-conditions)
before changing what a receipt guarantees or who may read a conversation.

## Measures

Subscribe before sending two messages to [Hello Assistant](../../scenarios/hello-assistant.rbel.md).
Compare the stream with a fresh history read. Each reply should appear once
with its author and a link to the message that prompted it. The [tests](test.ts)
also check that CWR rejects unauthorized operations.

## Activation

Use this intent for TypeScript access to CWR conversations.

## Revalidation

Recheck when delivery, history or access rules change.

## Deactivation

Retire it when this API is replaced or withdrawn.

## Appendix

[CWR intent](../../INTENT.protected.rbel.md)
