# Active-voice review Intent

## Purpose

Give a coworker a practical way to spot-check Jev’s active-voice assessment of real work documents and build a reusable set of corrections.

## End State

From a local interface, a coworker selects a real repository file, runs Jev, sees its clause-level active/passive classifications and an understandable active-voice percentage, and corrects classifications. The original results and corrections persist separately and can be compared with a later grader version. Review is informed by Jev’s output, not blind.

## Parent intents

- [Writing graders Intent](writing-graders.strategic.intent.md): establish an inspectable first measure that helps coworkers improve writing.

## Related intents

No additional related intents.

## Current State

The local Python app assesses a repository document using Luna and Jev, displays classifications, and saves corrections. A live API test verified saving and reopening; the browser interface has not yet been visually verified, and classification quality needs review. Assessment now runs in RBel through a Python Wasm host; Python supplies HTTP and Decisions capabilities. See the [Python–RBel integration plan](../../areas/rbel/python-integration/README.md) and [project status](README.md).

## Related guidance

No additional guidance.

## Related runbooks

- [Tactical Intent](../../../wlp-mono/memos/runbooks/tactical-intent.md) describes how to keep this a demonstrable result.

## Related policy

No additional policy entry points.

## Related code

- [Jev grader experiment](jev-grader.rbel.md) is a starting point for model integration.

## Constraints

- Jev or an LLM determines voice; do not substitute a deterministic voice classifier.
- Show the source text and the clauses needed to check the result; make the denominator and handling of unclear or non-applicable cases visible.
- Retain each original model classification independently of the reviewer’s correction, with enough source and run context to compare later versions.
- Do not treat passive voice as automatically wrong. Rewrites and additional dimensions are outside this first result.

## Judgment Guidance

Choose a straightforward local experience and a clear definition of the measured clauses. Use real documents; include examples with genuinely ambiguous cases in spot-checking. The main unknown is how reliably Jev identifies and locates clauses in real documents.

## Risk Tolerance

Local experimentation is appropriate; saved review data must remain understandable on reopening.

## Escalation Conditions

No additional escalation conditions.

## Verification Steps

<a id="verification_assess_and_correct"></a>
### Assess and correct {#verification_assess_and_correct}

Run the UI on a real repository document. Confirm Jev’s clause classifications are tied to the text and that the displayed percentage follows the stated denominator. Inspect and correct at least one classification, then reopen the review and verify the original and corrected judgments are both available for a later grader comparison.

<a id="verification_unclear_cases"></a>
### Unclear cases {#verification_unclear_cases}

Spot-check representative active, passive, and ambiguous clauses. Verify that uncertainty or non-applicability is not silently counted as a confident active or passive judgment.

## Revalidation

- Recheck after changes to the model instructions, result format, or persistence.
- Retire when superseded by an equivalent or broader reviewed workflow.
