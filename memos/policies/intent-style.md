# INTENT.md style guide

Start with the [intent policy](intent.md) and [template](../../resources/templates/INTENT.md).
Follow the [writing guide](writing-style.md).

## Make success observable

Write for the coworker deciding what to do next. Name the people who benefit
and the actions they can take. For example, “A reviewer can trace each grade
to the exact clause and see the original decision after a correction.”

Give coworkers room to choose a method. Prescribe a tactic only when the
outcome or a constraint depends on it. Keep temporary paths, personal data
locations, and line numbers in implementation notes.

## Writing values

Use Values to guide a coworker through ambiguity. Describe two reasonable
choices and explain which consideration should carry more weight. For example,
if either meeting time works, favor the one that protects focused work.
If waiting would leave the customer too little time to act, favor an earlier
opening. Put any decision that requires approval under Escalation Conditions.

## Updating an existing intent

Preserve the meaning when moving guidance into the twelve required sections.

| Earlier heading | Where the guidance belongs |
| --- | --- |
| Current State | Context, when the facts affect a decision |
| End State | Desired outcome |
| Judgment or Judgement, with or without “Guidance” | Values, including what to favor when the choice is ambiguous |
| Tradeoffs | Values for competing priorities, Risk Tolerance for acceptable risks |
| Decisions to raise | Escalation Conditions for required decisions, Values for optional advice |
| Verification Steps | Measures for evidence, Constraints for mandatory methods |
| Activation / Revalidation | Activation for when to begin, Revalidation for review triggers, Deactivation for when to stop |

Keep Risk Tolerance and Escalation Conditions at the same level as Values.
Describe a risk in terms of what could go wrong and how easily coworkers
could recover. For each escalation, name the trigger and who decides.
Preserve any explicit pause and clarify whether it affects related work.

A paused project might resume when a customer requests a trial. A change to
the trial deadline might prompt review. Withdrawal of the request might end
the trial.

## Review before sharing

Read the purpose and outcome together. Can another coworker tell why the
work matters and recognize success? Check that the boundaries, evidence,
and timing agree. Check for all twelve headings, with Appendix last. Remove
repeated guidance. If a section has nothing to add, a short statement such
as “No supporting material” under Appendix is enough.
