# The Coworker Protocol intent

## Purpose

Let people, AI, and deterministic software work together as coworkers. Give each coworker a common way to understand why work matters, receive and delegate authority, act within that authority, and verify what happened.

## Current State

The CWP draft explains the cooperation model and introduces resources and references. Many core definitions remain incomplete. The [Pocket Monsters walkthrough](text-adventuring/invocation-pocket-monster.rbel.md) runs a person-backed opening and a software-backed turn. Readers can inspect the selected integration, reply, and Roller’s outcome. The [live watchtower demo](text-adventuring/play-pocket-monsters.rbel.md) lets readers take successive turns with Codex-backed @gm in the RBel REPL.

## End State

A coworker can receive a request, understand its purpose and the limits of its authority, choose how to carry it out, and return a result another coworker can inspect. The record connects that result to the participant, request, and authority under which the work happened.

People, AI, and software can perform the same action through a shared contract that defines its required inputs and results. Changing how a coworker performs an action preserves its identity and the meaning of that contract. Different hosts can implement the protocol while preserving these meanings.

## Constraints

- Treat people, AI, and deterministic software as peers. A coworker’s authority comes from applicable grants and their scope, rather than the kind of coworker it is.
- Make the purpose of work and the boundaries of authority explicit. Leave room for coworkers to choose and adapt their approach within those boundaries.
- Distinguish a request from permission to carry it out. Check authority before work produces effects outside its permitted scope.
- Keep requests, actions, results, and their relationships identifiable so coworkers can verify completed work without repeating it.
- Explain protocol rules alongside executable RBel definitions and examples. Use consistent names so readers can follow the same participant, request, grant, and result through each example.

## Tradeoffs

Prefer clear purpose and observable outcomes over prescribing every step. Specify behavior more precisely when an action is hard to reverse or its effects can spread beyond its scope.

Keep the meaning of the protocol clear when an implementation would be easier with a different rule. Give hosts freedom to choose storage, interfaces, and execution mechanisms where those choices preserve the behavior coworkers depend on.

## Judgement Guidance

Use concrete work to judge a proposed rule. Ask whether a coworker can understand the request, determine its authority, act, and show what happened. Use the [Motherboard milestone](../../projects/motherboard/INTENT.md) to reveal the missing behavior needed now. Defer broader protocol completion and expansion of Text Adventuring and document-edit examples until that milestone passes.

Choose the smallest set of shared rules that supports those interactions. Add a rule when it resolves a demonstrated ambiguity or enables work the existing rules cannot express.

## Escalation Conditions

Raise proposed changes to coworker identity, the meaning of authority, or guarantees that other coworkers or hosts depend on with Randall. Identify the affected behavior and the decision needed. Seek authority from whoever can grant it when a requested action exceeds the current grant.

## Verification Steps

- First verify the Motherboard acceptance case: one real AI coworker executes through RBel CWR, requests saved Gmail search and read results, and replies in the same Motherboard conversation. The remaining examples support later protocol verification.

- Run the same @gm response action with a person, software, and AI, preserving the @gm’s identity and required inputs and results.
- Follow a completed response to its source message, invocation, result, and applicable authority. Inspect the records again without repeating the action.
- In the document-edit example, perform an edit within a grant and reject an edit outside its scope before dispatching it to the editor.
- Check that each executable example produces the result described beside its protocol rule. Resolve differences between the rule and observed behavior before relying on the rule.

## Activation / Revalidation

Use this intent when defining CWP resources, actions, authority, and the behavior hosts must preserve. Revisit it when an example exposes an ambiguity or when coworkers cannot cooperate through the existing rules.

## Appendix

- [Parent coworkerprotocol.org intent](../../INTENT.md)
- [Coworker Protocol draft](./cwp.rbel.md)
- [Text Adventuring intent](./text-adventuring/INTENT.md)
- [Document-edit walkthrough intent](../../projects/cwp-launch/document-edit-walkthrough/INTENT.md)
- [Writing style](../../memos/policies/writing-style.md)
- [RBel style guide](../rbel/style-guide.rbel.md)
