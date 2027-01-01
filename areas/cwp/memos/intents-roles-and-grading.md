# How coworkers use intents, roles, and grades

Design memo · December 14, 2026

A generalist schedules customer calls alongside a dozen other jobs. The team
wants to know whether a scheduling specialist would do better. What should stay
the same when the work changes hands?

Keep the **intent** that explains why the calls matter and what success looks
like. Group the recurring responsibilities into a **role**. Assign the role to
a **coworker**. Evaluate comparable work before and after the handoff using the
same criteria. That gives the team a way to see what improved and what suffered.

## Writing an intent

Coworker Protocol (CWP) gives coworkers a common way to communicate intent.
People, AI, and software use their judgment to apply it within the authority
they hold. Assigning a role or stating a desired outcome grants no additional
authority.

Every intent includes all twelve headings in the [template](../../../resources/templates/INTENT.md).
Keep the Appendix last. The rest of the intent should make sense on its own.

| Required heading | Question it answers |
| --- | --- |
| Purpose | Who benefits and why does the work matter? |
| Desired outcome | What would success look like? |
| Context | What circumstances matter here? |
| Constraints | What boundaries must coworkers respect? |
| Values | When the choice is ambiguous, what should coworkers favor and why? |
| Risk Tolerance | Where can coworkers experiment and what could go wrong? |
| Escalation Conditions | When must someone decide, who decides and what can continue? |
| Measures | What observations would help us assess the outcome? |
| Activation | When does this intent start to apply? |
| Revalidation | What should prompt a fresh look at whether it still applies? |
| Deactivation | When does it cease to apply? |
| Appendix | Where can coworkers find examples, references, or technical details? |

### A tactical intent for scheduling customer calls

Suppose Randall wants two uninterrupted hours each morning for focused work.
Here is how a coworker could apply that strategy when scheduling calls.

> **Purpose**
>
> Help customers get decisions from Randall while preserving time for focused work.
>
> **Desired outcome**
>
> All required participants confirm a time before the customer's decision deadline.
>
> **Context**
>
> The parent intent protects two hours each morning for Randall’s focused work.
> Customers sometimes have only one business day to make a decision.
>
> **Constraints**
>
> Keep Randall’s protected time intact unless he approves an exception.
>
> **Values**
>
> Favor afternoons to protect focused work. If waiting until the afternoon
> would leave the customer too little time to act, prefer an earlier opening
> outside the protected block.
>
> **Risk Tolerance**
>
> It’s fine to propose a tentative time while checking availability if there
> is still time to find another slot before the customer’s deadline.
>
> **Escalation Conditions**
>
> If a booking would move or interrupt a protected block, ask Randall for
> approval before booking. Explain what the customer risks by waiting.
> Keep looking for alternatives while Randall decides.
>
> **Measures**
>
> Track the share of calls confirmed before the deadline and the number of
> protected blocks interrupted. Review the reasons for exceptions.
>
> **Activation**
>
> Apply this intent whenever Randall delegates a customer call.
>
> **Revalidation**
>
> Reconsider the plan if a required participant changes, the deadline moves,
> or the focus-time strategy changes in a way that affects this call.
>
> **Deactivation**
>
> Stop scheduling once everyone confirms, Randall withdraws the request,
> or the decision deadline passes.
>
> **Appendix**
>
> No supporting material.

A deadline can pass with no booking. The work has ended and the desired
outcome went unmet. A separate completion section would repeat the success
criteria already in the desired outcome.

## Applying one intent to several requests

Suppose Randall asks for three calls in one conversation. Each request can
refer to the same scheduling intent and the version the coworker consulted.
The conversation holds the circumstances, decisions, and results for each call.

| What happens | What the coworker does |
| --- | --- |
| Everyone confirms the first call. | Finish that request. The standing intent remains available. |
| The second customer moves the deadline forward. | Check whether the proposed time still works. Keep it if it does. |
| Randall withdraws the third request. | Stop pursuing that booking. Leave the other two alone. |

The link between each request and its intent captures where the intent applied.
There is no need to create three copies of the intent or manage a separate
activation object. A reference in a discussion about editing the intent alone
doesn't activate it.

Make the relationship to a strategic parent explicit. Shared constraints
continue to apply unless someone with authority grants an exception. Parent
guidance helps coworkers weigh tradeoffs. Each intent can describe its own
activation, revalidation, and deactivation conditions. A revised parent may
warrant review. A new version number alone leaves existing work intact.

Coworkers can start with the intents linked to their role, the request, the
conversation, and the resources they use. Follow relevant parent links and
search when the situation calls for more context. This approach lets a
coworker find the focus-time strategy while scheduling a call without reading
every strategy in the organization.

## When a responsibility becomes a role

A team can name a role as soon as it wants to manage several responsibilities
together. The generalist can keep doing the work while the team learns how
often calls miss deadlines and how often bookings interrupt focus time.

One coworker can hold several roles. Several coworkers can share one role.
If the team later assigns scheduling to a specialist, the intents and measures
can travel with the role. Compare similar requests across the handoff. A week
of urgent calls from distant time zones may explain a change in results.

## Grading the work

A grade records a grader’s judgment about a subject on one dimension against
an intent. A message, action, conversation, artifact, coworker, or intent can
be the subject. Several graders can assess the same subject independently.

| Concept | Scheduling example |
| --- | --- |
| Subject | The booking decision for Tuesday’s call |
| Intent | Schedule customer calls while protecting focus time |
| Dimension | Judgment in choosing a time |
| Measure | Number of protected blocks interrupted |
| Evidence | The available slots, invitation, and approval conversation |
| Rubric | How to rate the choice given the options and deadline |
| Grader | The coworker reviewing the decision |
| Grade | The result and the explanation supported by that evidence |

A **dimension** names the aspect under review. A **rubric** explains how to
distinguish levels of performance on that dimension. Both can start locally
and become independently referenceable, versioned resources when other
coworkers need them. Scheduling and engineering can share a definition of
judgment while using different rubrics.

Keep measures with the intent. Associate graders independently so a team can
add a reviewer or try a revised rubric without rewriting the original goal.
Grading is itself work. An intent can describe what a reviewer should achieve,
and another coworker can assess the review.

### One scale, six possible grades

**−3, −2, −1, +1, +2, +3**

The sign gives the direction of the judgment. The magnitude gives its strength.
The rubric explains what each value means for the work. A binary rubric can
encourage only +3 and −3. Zero is never a grade. When the evidence cannot
support a judgment, the grader can abstain and explain what is missing.

### One booking, three assessments

Suppose all participants confirmed before the deadline. The scheduler chose
a protected morning slot even though everyone could attend that afternoon.
Randall approved the interruption. The reviewer has the calendar history and
the approval message, but no account of what happened during the call.

| Dimension | Result | Reviewer’s rationale |
| --- | --- | --- |
| Booking correctness | +3 | Everyone confirmed on time. The binary rubric awards +3 when both conditions hold. |
| Scheduling judgment | −2 | The scheduling rubric treats an avoidable interruption as a substantial cost. Approval permitted the choice. The afternoon slot would have met the same deadline. |
| Strategic impact | Abstain | The invitation shows that the call was scheduled. We still need evidence of the customer’s decision. |

The team could also grade the scheduling intent itself. For example, did its
guidance help schedulers recognize when an interruption was worth requesting?
That question changes the subject of the review.

Preserve the subject, relevant intent, dimension, rubric, grader, result,
rationale, and evidence references together. Identify the versions used so
a later reviewer can distinguish the original assessment from a fresh one.
A common scale alone doesn't make scores from different rubrics comparable.

### Confidence and reliability

A reviewer can be certain about a small benefit or uncertain about a major
cost. Describe that uncertainty in the rationale. Leave confidence out of the
score and give it no separate field for now.

To judge a grader’s reliability, look at their work over time on a particular
dimension. Compare independent reviews, check predictions against later
outcomes, and inspect the quality of the evidence they cited. Agreement alone
can hide a shared mistake.

## Open questions

- When a rubric changes, what evidence would justify comparing old grades
  with new ones? Would regrading a sample of past work be enough?
- When reviewers disagree, which decisions benefit from another review and
  which can proceed with both assessments visible?

## Related guidance

Use the [authoring policy](../../../memos/policies/intent.md) and
[template](../../../resources/templates/INTENT.md) to write an intent.
See the [CWP intent](../INTENT.protected.rbel.md) for the project’s goals
and authority boundaries.

When reviewing [repository prose](../../../memos/policies/writing-style.md#active-voice-and-sentence-order),
ask whether the reader can tell who acts. “The review app sends the selected
file to OpenRouter” names the sender and recipient before the reader chooses
a file. “The file is sent to OpenRouter” leaves the sender unclear. Passive
voice can work well when the reader already knows who acts.
