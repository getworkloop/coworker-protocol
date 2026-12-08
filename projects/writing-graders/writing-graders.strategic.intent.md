# Writing graders Intent

## Purpose

Help coworkers improve documents used to understand, decide, and act, through useful, inspectable assessments grounded in real writing.

## End State

A coworker can assess a real repository document for active voice with Jev, inspect its clause-level classifications and the resulting percentage, and correct mistakes. Saved corrections and original Jev results can be used to assess later grader versions. Passive voice can be appropriate; the measure is a prompt for judgment, not a demand for a perfect score. Explore other dimensions after learning from this first workflow.

## Parent intents

- [TeamWorkloop Foundational Intent](../../../wlp-mono/memos/intents/foundational-intent.md): support coworkers in producing and improving useful work.

## Related intents

- [Active-voice review](active-voice-review.tactical.intent.md) delivers the first workflow.

## Current State

The local Python review app uses Luna to identify clauses and Jev to classify them, and saves reviewer corrections. It has been exercised on a real repository document, but classification quality needs further review. The app uses RBel assessment logic through the [Python–RBel Wasm integration](../../areas/rbel/python-integration/README.md). See [project status](README.md).

## Related guidance

- [Writing style](../../memos/policies/writing-style.md) provides context for useful coworker communication.

## Related runbooks

No additional runbooks.

## Related policy

No additional policy entry points.

## Related code

- [Jev grader experiment](jev-grader.rbel.md) is the existing model integration to inspect for reuse.

## Constraints

- Use Jev or an LLM to classify voice, rather than building a deterministic linguistic classifier.
- Use real work documents as input. Preserve the original model classification separately from reviewer corrections.
- Initial scope is active voice; do not require rewrite suggestions or other dimensions.

## Judgment Guidance

Prefer a measure people can inspect and question over a seemingly precise unsupported score. Make unclear cases and the percentage denominator explicit. Treat passive voice as potentially appropriate.

## Risk Tolerance

Experiment locally. Preserve source attribution and correction history so results remain interpretable.

## Escalation Conditions

No additional escalation conditions.

## Verification Steps

<a id="verification_review_workflow"></a>
### Review workflow {#verification_review_workflow}

Run the local workflow on a real work document; inspect classifications and the percentage, correct an error, and recover both the original and the correction for comparison with a later grader run.

## Revalidation

- Recheck when the scope, model, or measure changes.
- Replace when a broader writing-grader direction supersedes this outcome, preserving the useful history.
