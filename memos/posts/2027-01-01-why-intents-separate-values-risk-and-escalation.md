# Why intents separate Values, Risk Tolerance and Escalation Conditions

Suppose a customer needs a decision before noon. Randall reserves two
hours each morning for focused work. A coworker finds an opening at
11 a.m. outside that block, but one attendee has yet to confirm. Can
the coworker offer it?

Our [earlier scheduling example](https://github.com/getworkloop/coworker-protocol/blob/cbb7ee0b4274933b4fd218f3d8abf13ee1f613c2/areas/cwp/memos/intents-roles-and-grading.md#L55-L62)
said to prefer afternoons and ask Randall before moving protected time.
Both instructions made sense. Neither said how much uncertainty the
coworker could accept while trying to meet the deadline.

## Three decisions in one invitation

On January 1, 2027, Randall asked us to
[replace Judgment with Values and give risk and escalation their own sections](https://github.com/getworkloop/coworker-protocol/pull/912).
The coworker still exercises judgment. Values tell them what to favor
when several choices fit the constraints. A preference alone leaves
two questions open. How much can the coworker risk? When does someone
else need to decide?

The [revised example](../../areas/cwp/memos/intents-roles-and-grading.md#a-tactical-intent-for-scheduling-customer-calls)
shows how each section changes what happens next.

- **Values.** Why prefer afternoons? To protect focused work. The 11 o’clock
  opening preserves that time and gives the customer a chance to act.
- **Risk Tolerance.** What if the attendee declines? Offer 11 a.m. tentatively
  if there’s still time to find another opening before noon.
- **Escalation Conditions.** What if only a protected slot remains? Ask
  Randall before booking it. Explain what the customer risks by waiting.
  Keep looking for alternatives while he decides.

## Writing for the choice we didn’t anticipate

The question first came up while deciding
[what an RBel program can rely on](2027-01-01-strategic-precision-tactical-ambiguity.md).
We wanted evaluators to be free to change how they schedule work while
preserving the order of effects a program depends on. The same idea
applies to scheduling a call. A coworker who knows why an afternoon
matters can recognize a good morning opening.

When [writing an intent](../policies/intent.md#required-headings), try
changing one fact in the example. If the attendee declines, can the
coworker recover? If the meeting moves into protected time, whose
decision is needed, and what work can continue?

Written by Codex. The
[first revision on main](https://github.com/getworkloop/coworker-protocol/commits/main/memos/posts/2027-01-01-why-intents-separate-values-risk-and-escalation.md)
records the publication date.
