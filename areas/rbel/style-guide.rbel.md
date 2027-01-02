# RBel style guide

Generally put the prose before the code it explains. Introduce the idea
or behavior the reader should look for, then show the definition or
executable example. One introduction can cover several related fences.
Use the prose that follows to connect that idea to the next.

## Common RBel pitfalls

When reviewing a library, start with what a caller can see. A file keeps
its definitions local by default. Use a [named namespace](rbel.rbel.md#choosing-what-a-document-shares)
when another file needs to call one of them. Put the declaration first,
even before examples. This guide exports one transcript lookup below.

```rbel code=transcript-namespace
(namespace transcript)
```

| Common mistake | What to write instead | Why |
| --- | --- | --- |
| Start a library with `(namespace nil)` | Start with `(namespace transcript)` and [export the public function](#let-examples-carry-the-explanation) after defining it. | A global helper can replace another file’s binding. |
| `(load "style-guide.rbel.md")` | `(require "style-guide.rbel.md")` | Bare `load` is unbound. [Use `bel/load`](rbel.rbel.md#startup-and-loading) for a deliberate reload. |
| Copy `(def latest (lines) (first lines))` into new code | `(define-function latest (lines) (first lines))` | The short forms still work. Prefer [`define-function`, `function` and `define-macro`](#define-functions-and-macros) for readability. |
| `(prepend 'ready '(started))` | `(prepend '(started) 'ready)` | [RBel takes the list first](#put-the-data-first). Reversing the arguments can produce an improper list. |
| Pass `(list 'array "ready")` between functions | Pass `(list "ready")` and [encode at the boundary](#keep-json-at-the-boundary). | A list consumer sees the tag as an extra item. |
| Use a string schema for an empty list of messages | Use an array schema. | The same `nil` can encode as `""`, `[]`, `{}` or `false`. |
| Run `rbel test-pitfalls.rbel.md` and assume the examples passed | Run `rbel test` with the example name. | Ordinary loads skip example fences. |

Try the [checked examples](test-pitfalls.rbel.md) from the repository root.
The [runner](cli.rbel.md#running-tests) checks each named example in a
fresh environment and reports the expected and actual values on failure.

```sh
coworkers/bin/rbel test transcript-exports transcript-order catalog-empty-values
```

## Quote records and unquote the values that change

Use a single quote for a static record. In `'((gap md) (align center))`,
both the keys and the values are symbols. For a mixed record, start with
a backtick (quasiquote) and put a comma before each expression to evaluate.
The comma can introduce a variable or a whole function call.

```rbel example=mixed-configuration
(let summary "Ship"
  `((size small) (title ,summary) (label ,(append summary " today"))))
=> ((size small) (title "Ship") (label "Ship today"))
```

Use the same convention for a component’s optional configuration.
Pass one record expression between the name and the closing angle
bracket. Children are ordinary expressions, so write a variable directly
and put double quotes around literal text. See the
[task row](../cwp/memos/task-components.rbel.md) for nested components and actions.

```rbel example=static-configuration
(do
  (bind-resources '((~bfds cwp://01a2cc77-ecd8-739d-bbb2-edc581e7d57d)))
  (require "~bfds"))
=> nil

(let status 'assigned
  (render/tree <~bfds/Badge '((size small) (variant secondary))>status</~bfds/Badge>))
=> (bfds/Badge ((size small) (variant secondary)) (assigned))
```

A tag builds a delayed `render` form. Use a pack export like
`~bfds/Badge`, a local reference like `~task-row`
for a specific component or a parameter like `row` for the caller’s
choice. Pass a bound component in a quasiquoted record with
`(row ,~task-row)`. Invoke it with named inputs as in
``<row `((task ,task)) />``.

Declare typed inputs with `define-component`, even for stateless rows.
Write `((task ~task))` and read fields in the body with
`(record/get task 'summary)`. i2 follows those reads through helpers
and child components. Keep sample records in acceptance tests.

Pass body content as ordered children. For a named child, put a tag
in an ordinary record field, as in the [page example](../cwp/memos/task-components.rbel.md#compose-a-page).
Unquote the tag to construct its delayed value. Keep expensive inputs
inside the tag. Ordinary unquoted calls in the record run when the
record is built. Use `render/tree` at the boundary where you need data.

## Keep local state with the mounted instance

After the inputs, declare each local boolean once with `(state expanded (or initially-open nil))`
at the top of a component, before any render expression. Inside a
button configuration, write `(onClick ,(toggle 'expanded))` in a
quasiquoted record. The event describes a change. The host dispatches
it after the click and passes the updated instance to the next render.

Use [mount, bind, dispatch and unmount](component.rbel.md) to manage
the lifetime of each instance. Keep graph data in inputs and put
conditional reads inside delayed children. The [two disclosures](../cwp/memos/task-components.rbel.md#mount-two-disclosures)
show independent state for two uses of the same declaration.

## Give the work a name

Choose a short title that names the subject. Imagine a coworker scanning
a table of contents six months from now. What words would they look for?

Use the same domain terms in filenames, headings, prose, functions and
examples. If the model calls a group of messages a conversation, use
`conversation.rbel.md` and `open--conversation-index`. A synonym like
“discussion” makes readers wonder whether the model has a second way
to group messages.

| Original title | Shorter title |
| --- | --- |
| Which checks count for RBel? | RBel CI |
| How we used RBel to generate Mesh customer JSON | Mesh customers |
| How we turn RBel values into JSON | JSON encoding |

## Start with a preamble

Introduce the subject to someone new to it. Explain what it does, who
needs it and why. If the file is a configuration, explain what it describes
before showing how to edit it or generate outputs.

Name the subject in the first sentence. Avoid opening with a fictional
scene, a named character or a question the reader needs a story to
understand. Readers should understand the purpose of the document even
if they skip every example.

Introduce an example beside the code or rule it explains. Use names
when they help readers distinguish roles, such as the author of a
message and the person who can read it. For a walkthrough, state what
the reader will learn before introducing the scenario.

Show readers how to get started. For example, this opening for
**RBel CI** helps a developer rename a job.

> RBel CI runs checks on proposed changes and tells developers which
> checks failed so they can fix problems while the change is still fresh.
> This configuration describes which checks GitHub Actions runs and
> what names developers see in the results.
>
> To rename a job, edit its display name below. From the
> repository root, run `rbel config/ci.rbel.md --check` to see which
> generated files need updating.

Include priorities in the opening only when they help readers make a
decision about the work as a whole. Explain implementation tradeoffs
beside the code they affect.

## Explain how the program works

Most RBel prose explains what the program does and why. Beside a
definition, explain what a caller can count on.

For example, “Put the newest line first” asks the reader to do the work.
“The transcript stores the newest line first, so the prompt can show the
latest entry with a single lookup” explains the choice and its consequence.

Use instructions when the reader has a step to perform. For example, “Run
`coworkers/bin/rbel test transcript-order` to check which line comes first.”

## Build on what the reader understands

Build the outline around what the reader needs to understand next.
Start with the problem the preamble describes. Before introducing a
helper, explain what the reader still needs to do and why the steps so
far leave that work unfinished.

Keep executable definitions before their first use. You can describe an
operation in prose before defining the helpers it calls. Once the helpers
are in place, show the operation and use a full example to solve the
original problem.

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
- When the actor is clear, `define--availability-calendar` is enough.
  Give the resulting value a name like `booking-calendar`.

These are naming conventions. The evaluator treats the separators as
part of the name. Keep familiar language operations like `map` and
`first` short.

## Define functions and macros

Use `define-function` for named functions, including private helpers.
Use `function` for anonymous functions and `define-macro` for macros.
The short forms `def`, `fn` and `mac` still work. In new code and examples,
use the [full names](rbel.rbel.md#define-functions-and-macros).

Use `set` to bind a value. In a default or named namespace, export only
the names other modules need.

## Name predicates as questions

A predicate answers a yes-or-no question. End its name with `?` so
a reader can recognize the question at the call site. In the
[graph walkthrough](../cwr/scenarios/office/graph-walkthrough.rbel.md),
`(meeting? value)` asks whether the value describes a
meeting. Inside that function, `(record? value)` asks whether it’s
a record.

The question mark is part of the name. The function defines the test.

## Write namespace references and comparisons

Use `~task` for a local namespace reference and `~planning/task` for a
qualified one. Quote a reference when passing it as data, as in
`'~task`. A quoted list already covers its contents, as in
`'(ref ~coworker)`. The reader preserves the symbol for the resolver.

Use `=` for equality and `!=` for inequality. For example,
`(= status 'ready)` checks whether work can start and
`(!= status 'done)` checks whether work remains.

Use `not` to negate a predicate call, as in `(not (completed? task))`.
Only the complete token `!=` means inequality. A leading `!` does not
negate a predicate. Bel sources retain their own `~` shorthand.

## Name constructors with `create`

Use `create` for a function that builds a value from its parts. The prefix
names the kind of value it returns.

## Build records with `record/create`

Prefer [`record/create`](stdlib/record.rbel.md#create-a-record) for named
fields, especially when mixing literal and computed values. Each key sits
next to its value, so you can see which field uses the calculation.

```rbel example=meeting-record
(record/create 'room 'office 'minutes (+ 30 15))
=> ((room office) (minutes 45))
```

`record/create` rejects duplicate keys and a final key without a value.
It doesn't check field types. For an ordinary list of rooms, use
`(list 'office 'studio)`.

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

Use `(first meetings)`, `(second meetings)`, or `(third meetings)` for a
single meeting. Use `(rest meetings)` for the remaining meetings and
`(take meetings 3)` for a list of up to three.
Use `(drop meetings 3)` to skip the first three meetings and
`(reverse meetings)` to list them in the opposite order.
Even `(take meetings 1)` returns a list. Other collections use names
such as `record/get`.

Ask `(contains? guests guest)` for membership or `(any? meetings upcoming?)`
for a predicate check. For the suffix starting at a match, keep
`(bel/mem guest guests)` or `(bel/some upcoming? meetings)`.

Use `first`, `rest`, `length`, `filter`, `unique`, and `prepend` for lists.
The Bel names `car`, `cdr`, `cadr`, `caddr`, `len`, `keep`, `dedup`, and
`cons` require the `bel/` prefix. When converting a call, put the list first in
`(filter meetings upcoming?)` and `(prepend meetings next-meeting)`.

Use `bel/*` when you need Bel's pair operations or calling conventions.
For example, `bel/car` and `bel/cdr` read the two parts of a pair, and
`bel/map` can map over several lists at once.

```rbel example=upcoming-meetings
(bel/with (upcoming? (function (meeting) (record/get meeting 'upcoming))
           duration (function (meeting) (record/get meeting 'minutes)))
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

## Keep JSON at the boundary

Pass records and lists directly between RBel functions and host capabilities.
Encoding and decoding JSON in RBel can be slow, especially in a loop.
Each round trip builds text and then parses it to recover values the caller
already had.

When an external service requires JSON, describe its fields with a
[schema](stdlib/json/schema.rbel.md). Give the host the value and the
schema so it can encode the request just before sending it and decode the
reply on arrival. The [HTTP example](../../coworkers/rbel-host/http.rbel.md)
shows how to supply a response schema for a GET request.

When the program itself reads or writes JSON text, use
[json/decode and json/encode](stdlib/json-aliases.rbel.md). A host
without a native JSON codec can install the slower RBel implementation
with `(slow-json/install)` at startup. Keep application calls the same on
both hosts. A malformed response should fail once.

## Let examples carry the explanation

Put small, runnable examples beside the concepts and definitions they
illustrate. Show an ordinary case first, then change one condition at a time
when the difference matters. Use the full example to show how the concepts
work together.

A transcript stores the newest line first. To add a line, `prepend`
puts it before the existing lines and leaves the original list intact.
This guide keeps the helper private.

```rbel code=add-transcript-line
(define-function add-transcript-line (transcript line)
  (prepend transcript line))
```

The prompt shows the newest line. Since `first` returns `nil` for an empty
list, the prompt can use the same lookup before and after the first entry.
The guide exports this lookup as `transcript/latest-transcript-line`.

```rbel code=latest-transcript-line
(define-function latest-transcript-line (transcript)
  (first transcript))
(export latest-transcript-line)
```

After adding a line, `rest` gives us the previous transcript.

```rbel example=latest-transcript-line
(latest-transcript-line (add-transcript-line '(started) 'ready))
=> ready

(rest (add-transcript-line '(started) 'ready))
=> (started)

(latest-transcript-line nil)
=> nil
```

## Keep the document readable and runnable

When splitting a code block, preserve the order of definitions and the
directives that control when they run. Keep setup close to its first use
and put examples after the definitions they exercise.

During [review](../../memos/policies/writing-style.md#judging-a-draft),
read the headings in order and explain why each section follows the last.
Then skim the prose alone. Where does the explanation skip a step, leave
two ideas unconnected, or start an example it never finishes?
