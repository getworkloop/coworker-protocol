# Text Adventuring intent

## Purpose

Show how a person, software, and AI can each run the same adventure through Coworker Protocol (CWP). Give new readers a game they can play and a way to follow a player’s request through another coworker’s action to its result.

## Current State

Further Text Adventuring work, including its runtime, graph, pack, and invocation subprojects, is deferred behind the [Motherboard milestone](../../../projects/motherboard/INTENT.md). Existing examples remain available for reuse and focused checks needed by that milestone.

The [Pocket Monsters walkthrough](./invocation-pocket-monster.rbel.md) runs the person-backed opening and the software-backed berry turn in RBel. The [demo runtime](./runtime-demo.rbel.md) keeps the adventure in memory. Readers can follow @gm’s berry reply to the player’s message and Roller’s stored outcome. The [live watchtower demo](./play-pocket-monsters.rbel.md) starts a fresh conversation and keeps one Codex thread open across moves in the RBel REPL.

[Dungeon Crawler](./invocation-dungeon-crawler.rbel.md) also assembles the same
pack with its own crypt setup and game-master bindings. Its person-backed
opening, deterministic software door check, and person-backed continuation
exercise the shared conversation and dice contracts without a provider.

## End State

Readers play Pocket Monsters, a creature-collecting and exploration adventure. They act as the coworker named @you. The coworker named @gm describes the world and decides what happens after the player acts; Roller is a software coworker that supplies repeatable dice rolls.

From the RBel REPL, readers create a runtime, the software that connects CWP to its host, and assemble a graph, one adventure with its own resources and game state. They send an unaddressed message as @you. @gm discovers it through its inbox and chooses to start a response. A person backs the @gm first, then software that asks Roller for a dice roll, then AI. The @gm keeps the same identity and action contract—the required inputs and results of the action—through all three turns.

Readers can inspect who sent each message, which request started the work, and what result the coworker produced. Reading those records does not repeat the turn. After running the transcript, readers can send their own next message and continue the same adventure with the AI-backed @gm.

## Constraints

- Apply the [Coworker Protocol intent](../INTENT.md) and keep Text Adventuring small enough to introduce CWP to a new reader.
- Keep the @gm’s identity and action contract stable when selecting a person, software, or AI execution integration for an invocation.
- Put reusable game definitions in the pack. Let the runtime execute requests, the graph hold one adventure’s resources and state, and the invocation example show the turns.
- Keep the first runtime in memory: stopping it loses the adventure’s state. Saving and reopening Pocket Monsters remains later work.
- Follow the [RBel style guide](../../rbel/style-guide.rbel.md). Randall edits walkthrough prose; the assistant handles code blocks and structure. Resolve disagreements between prose and executable behavior with Randall.

## Tradeoffs

Prefer a short adventure in which readers can follow a complete turn over more game features. Add an interface or infrastructure only when it helps readers play the adventure or understand how coworkers cooperate.

## Judgement Guidance

Choose designs that let readers follow a player’s request through the @gm’s action to its result. Use the same names in prose, code, and recorded results so readers can recognize each coworker and action. Introduce a concept when the adventure first needs it, with a runnable example that shows what it does.

## Escalation Conditions

Ask Randall before changing what the adventure teaches, the @gm’s shared action contract, or the boundary between the first in-memory adventure and later saved-state work. Use CWP graph for the adventure’s resources and state, and runtime for the software operating on it. Raise proposed changes to that distinction with Randall.

## Verification Steps

- Create the runtime, assemble Pocket Monsters, open @you’s session, send an unaddressed message, inspect @gm’s inbox, start a voluntary response, read its context, submit a reply, and inspect completion through the REPL functions introduced in the walkthrough.
- Complete a turn with a person backing the @gm, then software, then AI. Confirm that each uses the same @gm identity and action contract.
- Confirm that the software @gm asks Roller for a roll and uses the expected result for the example’s defined seed in its reply.
- Inspect the messages to confirm their authors, recipients, and conversation membership. Follow the @gm’s reply to the player’s message and the roll result, then follow the result to the invocation that requested the work.
- Read the completed records again and confirm that no additional messages, invocations, or dice rolls occur.

## Activation / Revalidation

Use this intent for Text Adventuring work when it supports the Motherboard milestone or when adventure development resumes afterward. Revisit it when a reader cannot follow a complete turn, a turn reveals a missing CWP behavior, or the adventure needs capabilities beyond this milestone.

## Appendix

- [Parent Coworker Protocol intent](../INTENT.md)
- [Runtime intent](./runtime-intent.md)
- [Graph intent](./instance-intent.md)
- [Pack intent](./pack-intent.md)
- [Invocation intent](./invocation-intent.md)
- [Deferred decisions](./scratchpad.rbel.md)
- [RBel style guide](../../rbel/style-guide.rbel.md)
