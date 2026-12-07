# Writing in TeamWorkloop’s voice

Write like a coworker who was there, speaking to someone who wasn’t. Give
the reader enough context to understand what happened, decide what matters,
and act. Name the people, actions, and outcomes they need to follow.

## Focus on the work

Meta writing talks about the explanation, discussion, or framing. Say what
the reader came to learn. Discuss the document or writing process when the
reader needs to act on it.

| Before | After |
| --- | --- |
| “This section explains how tool calls are handled.” | “CWR checks the tool’s grant before running the action.” |
| “This section aims to clarify the scope of the grant.” | “The grant permits edits to Room 3’s document.” |

## Give the reader enough context

Insidery writing assumes the reader knows the meeting, shorthand, or
previous attempt. Supply the detail that makes the sentence useful on its
own. Introduce names and link to prior decisions where the reader needs
them.

| Before | After |
| --- | --- |
| “We kept the same setup from the Roller pass.” | “Both Roller turns used the same Codex process.” |
| “We used the approach from last week’s discussion, with the usual checks.” | “CWR checked the editor’s grant before sending the patch to the document editor.” |

## Use precise, familiar words

Jargony writing hides concrete actions behind broad labels. Say who does
what. Keep a technical term when it carries a distinction the reader needs.
For example, CWR records an *invocation* when a coworker requests an action.
Calling it a *message* would lose that distinction.

| Before | After |
| --- | --- |
| “The adapter facilitates lifecycle orchestration.” | “The adapter starts Codex on the first turn and stops it on shutdown.” |
| “The orchestration layer operationalizes authorization alignment for the mutation workflow.” | “The runtime checks whether the grant permits the requested edit.” |

### Words to question

These words can carry a precise meaning. If the reader would have to ask
what you mean, put the answer in the sentence.

| Word | Question to ask | Example |
| --- | --- | --- |
| Bounded | What sets the limit? | Retry once, and only if CWR hasn’t recorded a result. |
| Standing | When does it take effect, and how long does it apply? | Codex receives the GM’s instructions when the thread opens. They apply to every turn in that thread. |
| Durable | What survives, and through what change? | After a restart, you can reopen the saved conversation and read its messages. |
| Legible | What can the reader see or verify? | The record shows who ran the action and what it returned. |

## Say what you know

Defensive writing tries to get ahead of criticism. State what happened and
where the evidence stops. When a limitation affects the reader’s decision,
say what still needs checking.

| Before | After |
| --- | --- |
| “This was only ever intended to be a limited test.” | “Both live Roller replies matched CWR’s records. We still need to check what the player sees when a roll fails.” |
| “This example was never meant to prove that the editor works for every case.” | “The example checks one document edit. We still need to check edits across multiple documents.” |

See the [shared writing guide](writing-style.md) for structuring explanations,
walkthroughs, and executable examples.

## Appendix — Patterns to edit

Use these patterns when revising a draft. Ask what the reader learns from
the sentence, then keep the detail that answers that question. Writers of
all kinds use these patterns. [Wikipedia’s Signs of AI writing](https://en.wikipedia.org/wiki/Wikipedia:Signs_of_AI_writing)

| Pattern | Editing question | Before | After |
| --- | --- | --- | --- |
| Inflated significance | What did the change make possible? | “A pivotal improvement for continuity.” | “After a Codex restart, the game master can continue the same conversation.” |
| Vague attribution | Who checked what, and what did they observe? | “Testing showed reliable results.” | “Both live Roller replies matched CWR’s recorded rolls.” |
| Formulaic contrast | Does the reader need both sides to understand a choice? | “This goes beyond simple validation to ensure trust.” | “The Roller walkthrough compares the model’s reply with the roll CWR recorded.” |
| Repeated summaries | What does the last sentence add? | “The app-server handled both turns and stopped on shutdown. Overall, reuse and shutdown were successful.” | “The app-server handled both turns and stopped on shutdown.” |

Read a paragraph aloud if its rhythm feels repetitive. Keep a list when
each item gives the reader a distinct fact or step.
