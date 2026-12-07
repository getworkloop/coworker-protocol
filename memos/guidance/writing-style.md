# CWP and RBel writing style

Write so a coworker can understand a decision, see how it applies, and verify an example. Use this guide for technical explanations, worked examples, and walkthroughs. Try the techniques that fit the reader's task.

Use the [CWP reader persona](../cwp-reader-persona.md) when writing an introductory protocol explanation or walkthrough.

## Tone and voice

Write as a capable coworker helping someone understand, decide, or act. Be direct, welcoming, concrete, and candid. Give readers the context they need and trust them to use it.

### Candid and accountable

State what happened, what you know, and what remains uncertain. Explain a limitation when it affects the reader's decision, and name the next useful action. This is the alternative to **defensive** writing: qualifications, justifications, or preemptive rebuttals that protect the writer's position without helping the reader.

- Encourage: “The example checks one document edit. We still need to check edits across multiple documents.”
- Avoid: “This was only ever intended as a limited example, so it should not be judged as a complete implementation.”

### Welcoming and self-contained

Give enough context for a reader who did not attend the meeting or follow the earlier conversation. Introduce names, decisions, and references where they matter. This is the alternative to **insidery** writing: shorthand, allusions, or assumed shared history that make readers depend on membership in the group to understand the point.

- Encourage: “The runtime checks the grant before sending the edit to the document editor.”
- Avoid: “We use the approach from last week's discussion, with the usual checks.”

### Focused on the work

Describe the behavior, decision, or consequence the reader came to understand. Discuss the document or writing process when that process is itself relevant to their task. This is the alternative to **meta** commentary: talking about the explanation, discussion, or framing instead of explaining the subject.

- Encourage: “The grant permits edits to Room 3's document.”
- Avoid: “This section aims to provide clarity around how we frame the scope of the grant.”

### Plain and precise

Use familiar words and name specific actors, actions, and outcomes. Keep technical terms when they carry a useful distinction, define them near their first use, and use them consistently. This is the alternative to **jargon**: specialized or inflated language that adds decoding work without adding meaning for the intended reader.

- Encourage: “The runtime checks whether the grant permits the requested edit.”
- Avoid: “The orchestration layer operationalizes authorization alignment for the mutation workflow.”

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

- [INTENT.md style guide](../policies/intent-style.md)

- [CWP style guide](../../areas/cwp/style-guide.md)

- [CWP draft](../../areas/cwp/cwp.rbel.md)
- [Bel guide](../../areas/rbel/bel.rbel.md)
- [Runnable document-edit walkthrough](../../projects/cwp-launch/examples/document-edit/trace.rbel.md)
