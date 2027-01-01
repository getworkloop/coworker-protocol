# Text Adventuring intent

## Purpose

Show how a person, software, and AI can each run the same adventure through Coworker Protocol (CWP). Give new readers a game they can play and a way to follow a player’s request through another coworker’s action to its result.

## Desired outcome

Readers play Pocket Monsters, a creature-collecting and exploration adventure. They act as the coworker named @you. The coworker named @gm describes the world and decides what happens after the player acts; Roller is a software coworker that supplies repeatable dice rolls.

From the RBel REPL, readers create a runtime, the software that connects CWP to its host, and assemble a graph, one adventure with its own resources and game state. They send an unaddressed message as @you. @gm discovers it through its inbox and chooses to start a response. A person backs the @gm first, then software that asks Roller for a dice roll, then AI. The @gm keeps the same identity and action contract—the required inputs and results of the action—through all three turns.

Readers can inspect who sent each message, which request started the work, and what result the coworker produced. Reading those records does not repeat the turn. After running the transcript, readers can send their own next message and continue the same adventure with the AI-backed @gm.

## Context

The Motherboard milestone can reuse the existing implementation under the active workspace intent.

## Constraints

- Apply the [Coworker Protocol intent](../INTENT.protected.rbel.md) and keep Text Adventuring small enough to introduce CWP to a new reader.
- Keep the @gm’s identity and action contract stable when selecting a person, software, or AI execution integration for an invocation.
- Put reusable game definitions in the pack. Let the runtime execute requests, the graph hold one adventure’s resources and state, and the invocation example show the turns.
- Keep the first runtime in memory: stopping it loses the adventure’s state. Saving and reopening Pocket Monsters remains later work.
- Follow the [RBel style guide](../../rbel/style-guide.rbel.md). Randall edits walkthrough prose; the assistant handles code blocks and structure. Resolve disagreements between prose and executable behavior with Randall.

## Values

Prefer a short adventure in which readers can follow a complete turn over more game features. Add an interface or infrastructure only when it helps readers play the adventure or understand how coworkers cooperate.

Choose designs that let readers follow a player’s request through the @gm’s action to its result. Use the same names in prose, code, and recorded results so readers can recognize each coworker and action. Introduce a concept when the adventure first needs it, with a runnable example that shows what it does.

## Risk Tolerance

Try different turns on a disposable graph. Protect the shared action contract and the attribution of each result when changing who plays a role.

## Escalation Conditions

Ask Randall before changing what the adventure teaches, the @gm’s shared action contract, or the boundary between the first in-memory adventure and later saved-state work. Use CWP graph for the adventure’s resources and state, and runtime for the software operating on it. Raise proposed changes to that distinction with Randall.

## Measures

- Create the runtime, assemble Pocket Monsters, open @you’s session, send an unaddressed message, inspect @gm’s inbox, start a voluntary response, read its context, submit a reply, and inspect completion through the REPL functions introduced in the walkthrough.
- Complete a turn with a person backing the @gm, then software, then AI. Confirm that each uses the same @gm identity and action contract.
- Confirm that the software @gm asks Roller for a roll and uses the expected result for the example’s defined seed in its reply.
- Inspect the messages to confirm their authors, recipients, and conversation membership. Follow the @gm’s reply to the player’s message and the roll result, then follow the result to the invocation that requested the work.
- Read the completed records again and confirm that no additional messages, invocations, or dice rolls occur.

## Activation

This intent guides work on the adventure when the project is active.

## Revalidation

Revalidate with Randall before resuming this project.

## Deactivation

Keep the project paused until Randall revalidates it. Reusing its code for Motherboard leaves the project paused.

## Appendix

- [Parent Coworker Protocol intent](../INTENT.protected.rbel.md)
- [Runtime intent](./runtime-intent.md)
- [Graph intent](./instance-intent.md)
- [Pack intent](./pack-intent.md)
- [Invocation intent](./invocation-intent.md)
- [Deferred decisions](./scratchpad.rbel.md)
- [RBel style guide](../../rbel/style-guide.rbel.md)
