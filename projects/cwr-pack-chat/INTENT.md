# Standalone CWR pack chat intent

## Purpose

Make a CWP pack usable end to end in standalone CWR. Start with Randall chatting with the Chief of Staff from the terminal.

## Current State

This project and its load-pack, conversation-turn, connect-adapters, and verify-end-to-end subprojects are deferred behind the [Motherboard milestone](../motherboard/INTENT.md). Reuse their work only where it enables that milestone.

`rbel MAIN.rbel.md` returns the TeamWorkspace pack table. The conversation runtime and adapter contracts still need to be defined.

## End State

Randall opens TeamWorkspace’s `MAIN.rbel.md` in `cwr`, exchanges two messages with the Chief of Staff, and can inspect the resulting conversation. The second reply uses context from the first turn. Both replies show the Chief of Staff as author and link to the corresponding incoming message.

## Constraints

Write CWR’s conversation behavior in RBel. The terminal adapter supplies input and displays replies. The coworker adapter runs the agent. CWR owns attribution and reply links. Workloop integration, file actions, and subpack delegation are deferred.

## Judgement Guidance

Prioritize a usable two-turn conversation over more commands or general adapter infrastructure.

Open the real TeamWorkspace pack. Use a deterministic adapter for repeatable checks and a real agent for the terminal acceptance run.

## Escalation Conditions

Raise decisions that change the host’s authority, who can author messages, or what counts as an end-to-end run.

## Verification Steps

Follow the [end-to-end verification intent](verify-end-to-end/INTENT.md).

## Activation / Revalidation

This intent is inactive. Its subproject intents are inactive. Revalidate with Randall before resuming this project. Existing implementation may be reused for the Motherboard milestone under the active workspace intent.

## Appendix

- [Workspace intent](../../INTENT.md)
- [Pack implementation notes](../../memos/teamworkspace-pack-implementation.md)

### Subprojects

1. [Load the pack](load-pack/INTENT.md)
2. [Run a conversation turn](conversation-turn/INTENT.md)
3. [Connect the adapters](connect-adapters/INTENT.md)
4. [Verify end to end](verify-end-to-end/INTENT.md)
