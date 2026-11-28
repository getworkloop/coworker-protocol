# CWP and RBel writing style

Write so a coworker can understand a decision, see how it applies, and verify an example. Use this guide for technical explanations, worked examples, and walkthroughs. Try the techniques that fit the reader's task.

Use the [CWP reader persona](../cwp-reader-persona.md) when writing an introductory protocol explanation or walkthrough.

## Active voice and sentence order

Use active voice when the reader needs to know who acts. Put the subject first, then the verb and its object when the verb takes one. “The runtime checks the grant” names the actor, the action, and what the action applies to. Keep conditions close to the action they govern.

Use the same words in prose, code, and traces when they refer to the same thing. In a CWP walkthrough, keep the request, grant, invocation, and outcome identifiable as the reader follows the action.

## Inverted pyramid

Try the inverted pyramid when readers may skim or need an answer quickly. Start with the rule, decision, or result they came for. Follow with the context needed to use it, then give supporting detail and references.

An edit-scope explanation could start with “An edit is in scope when its editor, operation, and resolved target match the grant.” The meeting-room example can then show why that rule matters and how to check it.

## Three-act structure

Try three acts when the reader needs to follow what happens over time. Give each act as much space as the events require.

1. **Setup.** A person asks an AI coworker to change Room 3 to Room 4 and grants the editor permission to patch one document.
2. **Decision.** The AI submits the patch. The runtime resolves the target and checks the grant.
3. **Outcome.** The runtime dispatches the matching edit and records the diff. In a second attempt, it denies the edit to a different document before dispatch.

A walkthrough can give the outcome in its opening paragraph and use the three acts to explain how it happened.

## Prose and executable examples

Introduce a definition close to the code. Explain why it exists, what assumptions it makes, and how to interpret its result. The Bel guide's examples for `atom` state the rule once and use several inputs to show its boundaries.

For a worked example, establish shared setup once. Show the ordinary case first, then vary one relevant input at a time when that isolates a condition. Add prose between checks when it helps the reader see a consequence or assumption the inputs and outputs leave implicit.

Keep the sequence of requests, grants, checks, and outcomes in the trace when the sequence matters. Link the executable example so the reader can verify the decision it illustrates.

## Workspace examples

- [CWP draft](../../areas/cwp/cwp.rbel.md)
- [Bel guide](../../areas/rbel/bel.rbel.md)
- [Document edit scope](../../projects/cwp-launch/examples/document-edit/edit-scope.rbel.md)
- [Document edit invocation traces](../../projects/cwp-launch/examples/document-edit/trace.md)
