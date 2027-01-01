# Writing and applying an intent

Place `INTENT.md` at the root of the workspace, area, or project it guides.
Use `INTENT.protected.rbel.md` instead when changing the intent should require
[code owner review](../../config/ci.rbel.md#code-owner-review). Keep one
intent at that location and update links when changing its name.

Every intent must include all twelve [template](../../resources/templates/INTENT.md)
headings as top-level sections under the title, even for a short task.
Keep each section as brief as the work allows.
If a section has nothing to add, keep its heading and say so briefly.
For example, under Constraints you might write “No additional constraints
beyond the parent intent.”

## Required headings

- **Purpose** explains why the work matters and who benefits.
- **Desired outcome** describes what a coworker could observe if the work
  succeeds. For ongoing work, describe the condition to maintain.
- **Context** supplies relevant facts, current conditions, and gaps in knowledge.
- **Constraints** sets the boundaries coworkers must respect.
- **Values** guide decisions when the situation is ambiguous. When several
  choices meet the constraints, explain what to favor and why.
- **Risk Tolerance** explains where coworkers can experiment and which
  consequences call for extra care.
- **Escalation Conditions** identifies when a decision is required, who
  makes it, which action waits and what work can continue.
- **Measures** identifies evidence of progress or success. Name a particular
  check when the method affects what the evidence proves.
- **Activation** says when the intent starts to apply.
- **Revalidation** identifies changes that warrant another look.
- **Deactivation** says when the intent stops applying. Work can end through
  success, withdrawal, or a missed opportunity.
- **Appendix** comes last. Include supporting examples and links to related
  work. Keep the intent understandable on its own.

For an example of how a coworker handles an uncertain booking, see
[why intents separate Values, Risk Tolerance and Escalation Conditions](../posts/2027-01-01-why-intents-separate-values-risk-and-escalation.md).

## Recording a change in direction

Keep the intent focused on what guides work today. When an outcome,
important constraint or way of working changes, [write a dated post](posts.md)
explaining what led to the decision. Link it from the Appendix and link
the post back to the relevant section. Routine wording edits need no post.

## Working within a parent intent

Link the parent when one exists. Explain how the local outcome advances it.
Respect shared constraints unless someone with authority grants an exception.
Use the parent’s guidance when making local tradeoffs. Raise proposed changes
to shared outcomes or constraints with whoever owns that decision. Authority
comes from applicable grants.

A coworker can find relevant intents through a role, a request, a resource,
a parent link, or search. Connect work to the versions that guided it so
another coworker can understand the decision later. The same standing intent
can apply to several requests. Each can finish independently.

Use judgment when timing is obvious. A new version alone leaves existing work
intact. Review affected decisions when circumstances or assumptions change.
A review may confirm the original plan.

See the [style guide](intent-style.md) and the
[worked scheduling example](../../areas/cwp/memos/intents-roles-and-grading.md).
