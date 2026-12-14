# Writing examples

[Shared writing guide](writing-style.md)

## Tone and voice

### Defensive

**Before**

> “This was only ever intended as a limited example, so it should not be judged as a complete implementation.”

**After**

> “The example checks one document edit. We still need to check edits across multiple documents.”

### Forced folksiness

**Before**

> “We repeated each decision in configuration, code, and commentary.
> Keeping all three in agreement was enough of a pain that we built RBel.”

**After**

> “We repeated each decision in configuration, code, and commentary.
> We built RBel so we could express all three in a single document.”

### Insidery

**Before**

> “We use the approach from last week's discussion, with the usual checks.”

**After**

> “The runtime checks the grant before sending the edit to the document editor.”

### Meta commentary

**Before**

> “This section aims to provide clarity around how we frame the scope of the grant.”

**After**

> “The grant permits edits to Room 3's document.”

### Jargon

**Before**

> “The orchestration layer operationalizes authorization alignment for the mutation workflow.”

**After**

> “The runtime checks whether the grant permits the requested edit.”

## Active voice and sentence order

**Before**

> Before the edit can proceed, the grant must be checked.

**After**

> The runtime checks the grant before it sends the edit to the editor.

## Inverted pyramid

> The runtime denied the second edit. The editor had permission to change
> only the first document.
>
> The AI tried to replace Room 3 with Room 4 in two documents. The runtime
> sent the first edit to the editor and stopped the second before dispatch.

## Three-act structure

1. **Setup.** A person asks an AI coworker to change Room 3 to Room 4 and grants the editor permission to patch one document.
2. **Decision.** The AI submits the patch. The runtime resolves the target and checks the grant.
3. **Outcome.** The runtime dispatches the matching edit and records the diff. In a second attempt, it denies the edit to a different document before dispatch.

## Comparison

**Before**

> To write a function call in RBel, move the opening parenthesis before
> the function name and remove the commas.

**After**

> In JavaScript, multiplying two numbers looks like `a * b` and calling
> a function looks like `multiply(a, b)`. In RBel those expressions are
> `(* a b)` and `(multiply a b)`. In RBel, `*` is itself a function.
> We can pass it to another function just as we’d pass `multiply`.

## Prose and executable examples

- The [Bel guide](../../areas/rbel/bel.rbel.md) shows how `atom` behaves with different inputs.
- The [document-edit walkthrough](../../projects/cwp-launch/examples/document-edit/trace.rbel.md) follows the edit through the permission check to the recorded outcome.
