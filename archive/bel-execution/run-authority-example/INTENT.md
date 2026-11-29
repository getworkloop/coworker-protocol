# Run the authority example intent

## Purpose

Use the bootstrapped Bel evaluator to run the existing document-edit scope rule against both targets.

## Current State

The document-edit example defines the rule, the shared grant, and the two cases. Running it depends on the Bel evaluator bootstrap.

## End State

The bootstrapped evaluator runs both cases against the same grant and returns the expected allow and deny results.

## Constraints

Load the existing rule and shared grant and run both calls in one environment. Use the Bel implementations of structural equality and short-circuit conjunction.

## Tradeoffs

Prioritize reproducing both existing cases before adding more authority examples.

## Judgement Guidance

Use the two targets to isolate whether a mismatch comes from loading the rule or evaluating it.

## Escalation Conditions

Raise any mismatch that would require changing the existing scope rule, grant, or expected verdicts.

## Verification Steps

Confirm that `edit-in-scope` returns `t` for `team-meeting.md` and `nil` for `other-meeting.md`. These results give [RBel document checking](../../rbel-document-checking/INTENT.md) known cases for verifying example blocks through the CLI.

## Activation / Revalidation

Use this intent once the evaluator is bootstrapped. Revisit it if the example’s rule, grant, or expected results change.

## Appendix

- [Bel execution intent](../INTENT.md)
- [Boot the Bel evaluator intent](../boot-bel-evaluator/INTENT.md)
- [RBel document checking intent](../../rbel-document-checking/INTENT.md)
- [Authority example](../../../projects/cwp-launch/examples/document-edit/trace.rbel.md)
