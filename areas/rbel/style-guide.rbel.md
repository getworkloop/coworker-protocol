# RBel style guide

Write prose and code in the order you want someone to understand them.
Introduce one idea, show the code that implements it, then use prose to
connect that piece to the next. If a reader has to scroll past an entire
implementation before learning why its parts exist, move the explanation
next to the parts it describes.

## Give the work a name

Choose a short title that names the subject. Imagine a coworker scanning
a table of contents six months from now. What words would they look for?

| Original title | Shorter title |
| --- | --- |
| Which checks count for RBel? | RBel CI |
| How we used RBel to generate Mesh customer JSON | Mesh customers |
| How we turn RBel values into JSON | JSON encoding |

## Start with a preamble

Before the first definition, answer four questions in a few sentences.

- What is this?
- Why does it exist?
- When goals compete, what takes priority, and in what order?
- How does a person or program use it?

Name the decision the priorities guide. For example, a coworker deciding
when to run a new check could use this opening for **RBel CI**.

> RBel CI helps developers catch problems while a change is still fresh.
> When choosing which checks to run and when, we prioritize fast feedback
> for developers first, correctness second, and runtime performance third.
>
> Edit the names below to keep GitHub Actions, the merge rules and the
> performance runner in sync.

Leave the details for the prose, code and examples that follow.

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

## Introduce Lisp conventions as they come up

Assume the reader knows how to call a function in another language.
Lisp is a family of programming languages that write function calls as
lists. RBel follows that convention. Where a reader might expect
`f(x, y)`, RBel writes `(f x y)`. The function comes first, followed by
its arguments.

A short explanation at the first unfamiliar expression lets the reader
use what they already know to follow the rest of the program.

## Name things for the person reading the program

Choose names that help someone understand the program as they read it.
Imagine that person will never write RBel themselves.

Read the expression aloud. Would someone familiar with the subject
understand what happens?

Prefer familiar words. Spend a few extra characters when they save the
reader a moment of translation.

## Lisp origins, Ruby ergonomics

Keep Lisp’s simple call structure and take a cue from Ruby when naming
operations. Read a call aloud. Can you tell who does what, and what
the caller gets back?

- Use `actor/verb--object` when the module acts on something else.
  In `cwr/open--session`, the runtime opens a session. In
  `cwp/define--action-contract`, the object is an action contract.
  A single hyphen joins words within the verb or object.
- Use `object/verb` when the module already names the object.
  `record/create` creates a record and `record/get` reads a field.
- Give values names like `booking-calendar`. Use `def` and `set` for private
  helpers in a default or named namespace. Export only shared names.
  When the actor is clear, `define--availability-calendar` is enough.

These are naming conventions. The evaluator treats the separators as
part of the name. Keep familiar language operations like `map` and
`first` short.

## Name predicates as questions

A predicate answers a yes-or-no question. End its name with `?` so
a reader can recognize the question at the call site. In the
[graph walkthrough](../cwr/scenarios/office/graph-walkthrough.rbel.md),
`(meeting? value)` asks whether the value describes a
meeting. Inside that function, `(record? value)` asks whether it’s
a record.

The question mark is part of the name. The function defines the test.

## Name constructors with `create`

Use `create` for a function that builds a value from its parts. The prefix
names the kind of value it returns. For example, `(record/create 'minutes 30)`
builds a record with one field.

## Put the data first

For new RBel operations, put the value being transformed first. That lets
`pipeline` pass each result directly to the next call. Use a pipeline when it
helps the reader follow the work in order.

```rbel example=meeting-duration
(pipeline (record/create 'minutes 30)
  (record/with 'minutes 60)
  (record/get 'minutes))
=> 60
```

Lists use the default vocabulary. Write `(first meetings)` for a single
meeting and `(take meetings 3)` for up to three. Other collections use
names such as `record/get`. Use `bel/*` when you need the original Bel
calling convention, such as mapping over several lists with `bel/map`.

```rbel example=upcoming-meetings
(with (upcoming? (fn (meeting) (record/get meeting 'upcoming))
       duration (fn (meeting) (record/get meeting 'minutes)))
  (pipeline (list (record/create 'upcoming nil 'minutes 15)
                  (record/create 'upcoming t 'minutes 30)
                  (record/create 'upcoming t 'minutes 60))
    (filter upcoming?)
    (take 3)
    (map duration)))
=> (30 60)
```

## Prefer immutable updates

Prefer functions that return a new value and leave their inputs unchanged.
Callers can then keep both versions and compare them. If a meeting lasts
30 minutes, `(record/with meeting 'minutes 60)` returns an hour-long meeting.
The original `meeting` still lasts 30 minutes.

## Let examples carry the explanation

Put small, runnable examples beside the concepts and definitions they
illustrate. Show an ordinary case first, then change one condition at a time
when the difference matters. Use the full example to show how the concepts
work together.

For example, a transcript stores the newest entry at the head of a list.
Adding a line joins it onto the existing transcript and leaves the older
entries available through the tail.

```rbel code=add-transcript-line
(def add-transcript-line (line transcript)
  (join line transcript))
```

The prompt cares only about the newest entry. An empty transcript has no
newest entry, so the prompt can use the same lookup before and after the
first submission.

```rbel code=latest-transcript-line
(def latest-transcript-line (transcript)
  (car transcript))
```

The first example checks that the newest line comes from the latest
submission. The second checks the empty state.

```rbel example=latest-transcript-line
(latest-transcript-line (add-transcript-line 'ready '(started)))
=> ready

(latest-transcript-line nil)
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
