# coworkerprotocol.org intent

## Purpose

Make coworkerprotocol.org a place where people can understand, run, and build on Coworker Protocol (CWP). Bring the protocol, the RBel language, and working examples together so readers can follow an idea into executable behavior and verify its result.

The [Coworker Protocol intent](areas/cwp/INTENT.md) governs how coworkers cooperate. This intent guides the work that makes the protocol accessible and usable through this project.

## First Priority

Make [Text Adventuring](areas/cwp/text-adventuring/pack.rbel.md), the Dungeons & Dragons–style example, the first CWP milestone and introduction for new readers. Introduce a game master backed by a person first, then software, then AI, preserving the @gm's coworker identity and action contract.

Define the reusable game machinery in the [pack](areas/cwp/text-adventuring/pack.rbel.md), create an adventure in the [graph assembly walkthrough](areas/cwp/text-adventuring/instance.rbel.md), and run the turns in the [invocation example](areas/cwp/text-adventuring/invocation-example.rbel.md). The software-backed @gm asks Roller for a repeatable dice roll and uses the outcome in its reply. Readers can inspect completed messages, invocations, and outcomes without replaying the work.

The first adventure is **Pocket Monsters**, a Pokémon-like setting for creature collecting and exploration. Its starting prompt establishes the adventure, and the runtime holds its graph and game state in memory. Stopping the runtime loses that state. Saving and reopening adventures is a later milestone. Future adventures can supply other starting prompts while reusing the Text Adventuring coworkers and action contracts.

## Current State

- The CWP draft explains the cooperation model, introduces resource addressing, and outlines the core protocol definitions. Several of those definitions are still stubs.
- The RBel draft describes the literate language conventions and includes an executable document scanner with verification examples. The workspace also contains the Bel guide and source it builds on.
- The [Roller lifecycle](areas/cwp/text-adventuring/invocation-roller.rbel.md) runs one software action through the [shared in-memory runtime](areas/cwr/runtime.rbel.md), recording admission, required integration selection, a result, and a denied attempt. The adventure uses the same dispatcher for dice work; full policy evaluation remains unimplemented. The [person-backed lifecycle](areas/cwp/text-adventuring/invocation-person.rbel.md) demonstrates pending admission, executor-bound receipt, and result submission. Software execution uses the same completion boundary through an explicit local runner; no background scheduler or persistence is implemented.
- The [Pocket Monsters walkthrough](areas/cwp/text-adventuring/invocation-pocket-monster.rbel.md) runs the person-backed opening and the software-backed berry turn against an [in-memory demo runtime](areas/cwp/text-adventuring/runtime-demo.rbel.md). The software invocation requires a specific integration and @gm’s reply links to Roller’s stored outcome. The [live REPL demo](areas/cwp/text-adventuring/play-pocket-monsters.rbel.md) starts a fresh watchtower conversation and keeps one Codex thread across moves. Pack assembly combines included pack values and validates the declarations, scenario setup, and installed adapters before creating a graph. Text Adventuring includes the reusable Roller pack.
- [Dungeon Crawler](areas/cwp/text-adventuring/invocation-dungeon-crawler.rbel.md) is a second runnable adventure using the same pack and runtime, with a separate crypt setup, person-backed opening, and software door check. Its continuation helper keeps narration in the same conversation; no live AI is used.
- The [Pocket Monsters saved-graph file](areas/cwp/text-adventuring/instances/pocket-monsters.rbel.md) is a title-only placeholder for the later persistence milestone. Saved-state format and persistent create/open operations remain deferred.

## End State

A new reader can learn what Coworker Protocol enables, play through a working example, and follow its results back to the rules that produced them. Someone building a host or integration can find the protocol definitions and runnable examples needed to understand the behavior they must support.

RBel keeps explanations, executable definitions, and checks together so people, AI, and software can work from the same source.

## Constraints

- Treat people, AI, and deterministic software as peers in the protocol. Each coworker’s authority comes from the applicable grants and their scope.
- Make strategic intent explicit. Leave implementation choices open wherever coworkers can exercise judgment within the agreed boundaries.
- Keep RBel grounded in Bel. Follow the [RBel style guide](areas/rbel/style-guide.rbel.md): introduce each idea before its code, define dependencies before executable uses, and place runnable examples beside the rules they illustrate.
- Randall edits the walkthrough prose; the assistant handles code blocks and structure. Flag disagreements between prose and code for Randall to resolve.

## Tradeoffs

- Prefer clear purpose and observable outcomes when choosing how much detail to specify. Add procedural precision where an action is hard to reverse or its effects can spread beyond its scope.
- When implementation convenience and protocol clarity pull in different directions, keep the meaning of the protocol clear and leave room for different implementations to satisfy it.

## Judgement Guidance

Give coworkers latitude to run reversible experiments within their authority. Require stronger evidence and explicit authorization for changes that are hard to reverse, widen authority, or affect other coworkers’ ability to rely on the protocol.

## Escalation Conditions

Escalate when authority is unclear, when an action would exceed its granted scope, or when a proposed change would alter a shared protocol guarantee. State the decision needed and who or what would be affected.

## Verification Steps

- Create the runtime and assemble Pocket Monsters with its starting prompt and game state in memory. Verify that stopping the runtime discards that state.
- Run the person-backed @gm turn first, then the software-backed turn using Roller, then the AI-backed turn through the same @gm action contract. Verify message authorship, addressing, and conversation membership.
- Verify that the software-backed @gm uses Roller’s repeatable result in its reply. Define the seed and expected result alongside the executable example.
- Inspect the completed turn without replaying it. Follow the reply to the player’s message and roll outcome, then follow the outcome to its invocation and the invocation back to the player’s message.
- In the later persistence milestone, save the graph records as RBel and reopen the graph with the same identity and recorded state. Reopening and inspection must not resend messages or rerun completed actions.
- In the later document-edit walkthrough, trace the granted edit and verify that the runtime denies an edit outside the grant’s scope. [Launch notes](projects/cwp-launch/notes.md)

## Activation / Revalidation

Use this intent to guide work in this workspace. Revisit it when the cooperation model, authority model, or role of RBel changes, or when a walkthrough reveals a gap between intended and observed behavior.

## Appendix

- [Coworker Protocol intent](areas/cwp/INTENT.md)
- [Text Adventuring intent](areas/cwp/text-adventuring/INTENT.md)
- [Coworker Protocol draft](areas/cwp/cwp.rbel.md)
- [RBel intent](areas/rbel/INTENT.md)
- [RBel language draft](areas/rbel/rbel.rbel.md)
- [Bel guide and source](areas/rbel/bel.rbel.md)
