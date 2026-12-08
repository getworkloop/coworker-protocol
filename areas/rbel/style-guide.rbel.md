# RBel style guide

Write prose and code in the order you want someone to understand them.
Introduce one idea, show the code that implements it, then use prose to
connect that piece to the next. If a reader has to scroll past an entire
implementation before learning why its parts exist, move the explanation
next to the parts it describes.

## Start with a preamble

Begin an RBel document with a short preamble that introduces what something
is, why we need it, and how we use it. Give the reader enough context to
understand its purpose and begin using it before walking through definitions.

Name the thing, explain the problem it helps solve, and describe how a person
or program uses it. Use concrete actors and actions. Let the following
sections develop the details through prose, code, and examples.

## Introduce concepts in dependency order

After the preamble, begin with the building blocks that have no dependencies
on other concepts introduced in the document. Explain and define each one
before introducing concepts that use it. Continue building on those
definitions until the reader can follow the full example.

For each concept, introduce its purpose, show its definition, and illustrate
its behavior with a small example. End with a full example that brings the
pieces together to do the work described in the preamble.

## Break code at meaningful boundaries

Give each fence a coherent job. Keep closely related definitions together.
Start a new fence when the reader needs a new concept, an invariant, or an
example to follow what comes next. Use headings for larger changes of topic.
Let the size of the idea set the length of the block.

Put the reason for a definition, the shape of its inputs and results, or a
decision that affects its callers in the prose immediately before the code.
Use comments for details someone needs while working inside a definition.
Keep the same names in prose, examples, and implementation.

## Name global variables

Give every global variable that is not a language primitive a name with at
least one slash prefix, such as `transcript/add-line` or `cwr/read-resource`.
The prefix helps readers trace a name to the code that owns it. Local
variables and function parameters can use short names without a prefix.

## Let examples carry the explanation

Put small, runnable examples beside the concepts and definitions they
illustrate. Show an ordinary case first, then change one condition at a time
when the difference matters. Use the full example to show how the concepts
work together.

For example, a transcript stores the newest entry at the head of a list.
Adding a line joins it onto the existing transcript and leaves the older
entries available through the tail.

```rbel code=add-transcript-line
(def transcript/add-line (line transcript)
  (join line transcript))
```

The prompt cares only about the newest entry. An empty transcript has no
newest entry, so the prompt can use the same lookup before and after the
first submission.

```rbel code=latest-transcript-line
(def transcript/latest-line (transcript)
  (car transcript))
```

The first example checks that the newest line comes from the latest
submission. The second checks the empty state.

```rbel example=latest-transcript-line
(transcript/latest-line (transcript/add-line 'ready '(started)))
=> ready

(transcript/latest-line nil)
=> nil
```

## Keep the document readable and runnable

A reader should be able to skim the prose to understand the design, then
follow the fences to see the behavior in detail. As you split an existing
block, preserve the order of definitions and the directives that control when
they run. Keep setup close to its first use and put examples after the
definitions they exercise.

See the [CWP and RBel writing style](../../memos/policies/writing-style.md)
for guidance on prose, walkthroughs, and worked examples.
