# Text Adventuring invocation intent

## Purpose

Show complete adventure turns through the same @gm action contract, then leave readers able to continue playing. Make the requests, replies, and results easy to follow and verify.

## Current State

The [Pocket Monsters walkthrough](./invocation-pocket-monster.rbel.md) loads the shared runtime and an assembled graph. It runs the person-backed opening and the software-backed berry turn, then reads @gm’s reply and Roller’s outcome at the recorded checkpoint. The walkthrough also shows a prepared watchtower reply. The [live REPL demo](./play-pocket-monsters.rbel.md) starts its own watchtower conversation and lets readers continue it with Codex-backed @gm. The [Dungeon Crawler walkthrough](./invocation-dungeon-crawler.rbel.md) runs a person-backed crypt opening and a software door check, then allows person-backed continuation in the same conversation.

## End State

Readers can paste and run the transcript against the already-created runtime and scenario graph. They start with “Let’s play,” complete person, software, and AI @gm turns, and inspect the resulting messages and outcomes. The transcript ends with “Your turn” and expressions for sending their own next message and requesting an AI-backed response, with the scenario and preceding turns intact.

## Constraints

- Inherit the [Text Adventuring root intent](./INTENT.md).
- Use the assembled graph and ordinary runtime host functions; select @you as current viewer without redefining ownership.
- Store a source message before requesting `respond_to--message`. Keep posting and invocation distinct even if the host combines them.
- Use one REPL for the first iteration, showing @you’s and the person-backed @gm’s interactions. Multiple REPL sessions through `bind` remain a possible extension if scope becomes a problem.
- Use the @gm’s default person execution integration for the opening invocation. Require the software and AI integrations on their respective demonstration invocations. An explicit selection is otherwise a preference. The @gm keeps its identity and action contract; delivery and execution integrations may differ.
- @you posts an unaddressed message to the prepared conversation. Plain send returns the message ref, posting invocation ref, and committed checkpoint.
- The person @gm reads its inbox and source message, then chooses to start a linked response invocation. Starting the response may acknowledge the matching inbox item atomically; acknowledgement alone remains available and is not a public read receipt.
- @gm explicitly reads the scenario and game-state resources before submitting a reply-only opening proposal. The runtime commits the @gm-authored reply and final outcome together. Game-state edits, dice work, and evidence links first appear in the software turn.
- @you read the shared conversation for the reply and inspect the invocation separately for its completion.
- The software @gm requests one fixed dice roll from Roller and chooses between two prepared replies based on the result. Define the seed and expected result beside the example.
- The AI @gm receives the scenario and conversation so far, then decides whether to use Roller within its authority.
- Preserve authorship, addressing, conversation membership, reply links, invocation links, and outcomes. Inspection must not resend messages or rerun completed work.

## Tradeoffs

Prefer a short, complete chain of observable actions over exhaustive API coverage. Show waiting only where it helps explain a delayed response.

## Judgement Guidance

Sketch the complete REPL interaction before implementing its functions. Use the runtime’s recorded results to explain behavior; keep execution mechanics in the runtime and reusable action definitions in the pack.

## Escalation Conditions

Raise gaps in the host interface, action contracts, or traceability that prevent a complete turn. Resolve walkthrough prose changes with Randall.

## Verification Steps

- Run the person, software, and AI turns in order using the same @gm action contract.
- Start with an unaddressed “Let’s play,” inspect @gm’s inbox without consuming the item, start a voluntary response, read context, submit the reply, and inspect its final outcome. Verify the opening leaves game-state resources unchanged.
- Verify the opening invocation resolves to the default person integration, while subsequent demonstration invocations honor the required software and AI integrations.
- Verify the software @gm requests Roller’s action and chooses the prepared reply corresponding to the expected result.
- Follow the @gm reply to the player’s source message and roll outcome, then the outcome to its invocation and that invocation to its source message.
- Inspect completed records repeatedly and verify no extra messages, invocations, or effects are created.
- Follow the full transcript and then send a new player message using the “Your turn” expressions. Verify the AI @gm can continue from the established scenario and preceding turns.

## Activation / Revalidation

Applies to the end-to-end turn walkthrough. Revalidate when a worked turn reveals a missing runtime operation or protocol relationship.

## Appendix

- [Parent Text Adventuring intent](./INTENT.md)
- [Pocket Monsters transcript](./invocation-pocket-monster.rbel.md)
- [Dungeon Crawler transcript](./invocation-dungeon-crawler.rbel.md)
- [Runtime intent](./runtime-intent.md)
- [Graph intent](./instance-intent.md)
- [Pack intent](./pack-intent.md)
