# CWP and RBel writing style

This guide explains how we write and review CWP and RBel documentation.
For a step-by-step revision, follow the [editing runbook](editing.md).

Picture one reader. What brought them here? What will they be able to
understand, decide, or do after reading that they couldn’t before?

That change is how we judge the writing. The [CWP reader persona](../cwp-reader-persona.md)
describes a reader encountering Coworker Protocol for the first time.

## Say what the document is about up front

Most documents benefit from a short opening that names the subject and
says what the reader will learn. When a walkthrough uses a story or an
example, say what it illustrates before the story begins. That gives
readers a reason to pay attention to the details that follow.

## Tone and voice

Write as a coworker who takes the reader’s problem seriously. Clarity,
candor, and respect show up in what a writer includes and what they leave out.

### Keep the roles clear

In ordinary documentation, name the people and systems doing the work.
Writing for a specific reader doesn’t mean casting that reader in the
story. When several coworkers act, “you” can obscure whose decision or
permission matters.

In an AI prompt, use “you” to address the coworker responsible for the
task. Direct address also works in instructions when the reader actually
performs the step.

### Name the component doing the work

TeamWorkloop is the company. Workloop is the app. CWR is the coworker
runtime. Name the component that performs each action. For example,
“Workloop displays the conversation. CWR records who said what.”

Keep names in code and file paths exactly as written.

### Be candid about what happened

State what happened, the evidence for it, and what remains uncertain. Keep a
qualification when it changes what the reader can reasonably conclude or
do next. Cut it when its only purpose is to shield the writer from criticism.
That’s where careful writing turns **defensive**.

### Avoid forced folksiness

A casual phrase can make a point clearer. When it’s there just to make
the writer sound relatable, it’s **forced folksiness**. If a phrase like
“enough of a pain” takes the place of an explanation, describe what made
the work difficult and what changed.

### Welcome someone who missed the conversation

**Insidery** writing makes the reader reconstruct a discussion they
weren’t part of. Give them the context behind a decision where it matters.
Knowing the reason for a choice lets them judge whether it fits their own
circumstances.

When a decision changes how others should work, [record the story](posts.md)
and link to it from the current guidance.

### Focus on the work

Once readers know what the document covers, get to the work. **Meta**
commentary gets in the way when it keeps announcing what the writer
plans to explain. Give readers the behavior, decision, or consequence
they came for.

### Be plain and precise

Use familiar words until the subject calls for a finer distinction.
Introduce a technical term where that distinction first matters and keep
its meaning consistent. A term becomes **jargon** when the reader has
to decode it without gaining any precision.

## Active voice and sentence order

When responsibility matters, name the actor first, then say what they
do and what they act on. Active voice helps readers see who makes a
decision and who carries it out. Keep each condition close to the action
it governs so the reader can tell when the rule applies.

## Choose a structure that serves the reader

### Inverted pyramid

When readers need an answer quickly, lead with the rule, decision, or
result. Follow with the context they need to use it, then supporting
detail and references. Readers can stop as soon as they have enough
to act.

### Three-act structure

When readers need to understand how something happened, follow the
work through setup, decision, and outcome. Establish what someone wanted
and what constrained them. Show the choice that mattered and what
followed from it. Give the most space to the part the reader will find
hardest to understand.

The two structures work together. A walkthrough can lead with the outcome and
then walk through the three acts that explain it.

## Build on what the reader already knows

When a familiar idea takes an unfamiliar form, show the same idea both
ways. Keep the problem and the names the same so the reader can see
what changed. Spend the explanation on what the comparison leaves open.
What does the new form make possible? Which decision now belongs to
someone else?

For instance, an engineer who knows function calls can see where the
parentheses moved. A [pair of examples](writing-techniques.md#comparison)
can show why Lisp treats arithmetic and ordinary function calls alike.

## Prose and executable examples

Readers should be able to follow the reasoning in the prose and check
it in the code. Introduce a definition where the reader needs it.
Explain its purpose, the assumptions it depends on, and how to interpret
its result.

Establish shared setup once. Show the ordinary case first, then vary
one relevant input at a time to make the cause of a change easy to see.
Explain any consequence the inputs and outputs leave implicit.

Use the same names in prose, code, and traces. In a CWP walkthrough,
the reader should be able to follow the request, grant, invocation, and
outcome across all three. Preserve the order of events when it affects
the result. Link to the runnable example so readers can check the claim
themselves.

## Judging a draft

Reread the draft as someone encountering the subject for the first time.
Read the headings in order. Why does each section follow the previous
one? Then skim the prose alone for leaps in reasoning, missing connections,
and examples the draft introduces and never returns to.

At each sentence, use only what the reader has learned so far.

- **Instructions.** What should I do, and when? If “Keep private room
  data on the host” describes what the software already does, cut the
  command. Say “The host stores private room data locally.”
- **Qualifications.** What would I lose by cutting “trusted” from
  “trusted checkout”? If it adds no guidance, cut it. If a review
  matters, say “Review a contributor’s changes before running their code.”
- **Distinctions.** Which settings belong in each group? If only the
  Worker name matters, drop “For public settings” and say “Edit
  `name` in `config/wrangler.rbel.md` to rename the Worker.”
- **Tradeoffs.** What decision does “even though that means keeping two
  files in sync” explain? Cut it from setup instructions. Where readers
  decide whether to check in the manifest, explain why. “On a clean
  build, Nix can read the checked-in manifest before building its
  generator. When you change the source, regenerate the manifest.”
- **Placement.** Do I need this detail yet? Move the warning about
  running local code from the introduction to just before the first
  command that runs it.

Return to the reader’s original question. What can they do now? Watch
someone try to use the draft. Where they hesitate, what they misunderstand,
and what they can work out on their own reveal where a revision would help.

When giving feedback, describe the difficulty the reader
will face and why it matters. Leave the writer room to solve it.

## Further reading

- [Writing examples](writing-techniques.md)
- [INTENT.md style guide](intent-style.md)
- [CWP style guide](../../areas/cwp/style-guide.md)
- [RBel style guide](../../areas/rbel/style-guide.rbel.md)
- [CWP draft](../../areas/cwp/cwp.rbel.md)
