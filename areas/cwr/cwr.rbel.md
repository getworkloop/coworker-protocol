# Coworker Runtime

You ask the team calendar for half an hour next week. A person can look
through the week and suggest Tuesday at 10. A program or an AI assistant
can answer the same question. How do you know the answer came from the
calendar you asked, and which request it answers?

Coworker Runtime (CWR) runs the work described by the
[Coworker Protocol](../cwp/cwp.rbel.md). It records the request, checks
who may act and connects each result to the request that produced it.

A **graph** is an instance of a **pack**. The pack describes coworkers,
actions and initial resources. When the host creates a graph, it names
the owner and supplies the setup and adapters. Each graph records its
own work. In the [office walkthrough](scenarios/office/graph-walkthrough.rbel.md),
Randall owns the graph and can read Chief’s confirmation. The exchanges
between Chief and the guest calendars remain private.

[What a graph remembers](memos/graph-persistence.md) explains how coworkers
can continue work after a restart. The proposed
[graph query architecture](memos/graph-query-architecture.md) shows how
CWR can derive indexes from CWP definitions and rebuild them after replay.

[Build a feature](memos/build-a-feature.md) walks through an action from discovery to a verified result.

## Follow a request

In the [scheduling walkthrough](scenarios/meeting.rbel.md), the organizer
asks the same calendar for the same meeting through four integrations.
From the repository root, start `nix develop -c ./coworkers/bin/rbel`
and load this document in an example fence. The walkthrough runs locally
with scripted model answers. Its last section shows how to use live models.

```rbel example=meeting
(require "scenarios/meeting.rbel.md")
=> nil
```

### Who received the work?

`cwr/request--invocation` returns a reference the organizer can use to
follow the work. The organizer can require a particular integration.
Here the request went to the calendar through its person integration.

```rbel example=selected-calendar
(let record (cwr/read--resource schedule/organizer-session schedule/work)
  (list (record/get record 'caller_ref) (record/get record 'executor_ref)
        (record/get record 'execution_integration_ref)))
=> (organizer calendar by-hand)
```

### Who can answer?

`cwr/receive--invocation` checks the session against the selected coworker
and integration and checks its execution grant. Receiving pending work
marks it running. The executor gets the recorded input, which in this
case asks for 30 minutes.

`cwr/submit--result` checks the completion grant and validates the answer.
A person can correct an invalid answer with a new submission ID.
`cwr/run--invocation` performs these same steps for a handler and submits
a failure if the handler fails or produces an invalid result.

### How does the organizer get the answer?

`cwr/await--outcome` returns the final outcome reference. In the
[in-memory runtime](runtime.rbel.md), it reports an error if the answer
is still pending. The organizer can check again later. The outcome points
back to the original request.

```rbel example=calendar-receipt
(let receipt (cwr/read--resource schedule/organizer-session
                (cwr/await--outcome schedule/organizer-session schedule/work))
  (list (= schedule/work (record/get receipt 'invocation_ref))
        (record/get receipt 'result)))
=> (t ((start "Tuesday 10 am") (minutes 30)))
```

## Action lifecycle

An action request starts an attempt to perform work in a CWP graph. The request identifies the target participant, the action, and its inputs. The runtime establishes the caller’s identity from its authenticated session or host connection.

1. **Create the invocation.** The runtime creates an addressable invocation recording the caller, target participant, action, and supplied inputs. The invocation identifies the attempt through validation, authority checks, execution, and outcomes.
2. **Validate the request and check authority.** The runtime resolves the target and action, validates the inputs against the action contract, and evaluates the declared capabilities under applicable policies and grants. An invalid or denied request receives a final outcome explaining why the requested work could not proceed. The requested action does not execute.
3. **Select execution.** For an authorized request, the runtime resolves and records the integration that will perform the action. A required integration must be honored or the request rejected. A preference allows the runtime to choose another permitted integration. Changing how a coworker executes an action preserves its identity and the action contract.
4. **Execute the action.** The selected implementation receives the invocation and the context and operations it is authorized to use. A person, AI, or software implementation works against the same action contract. Further action requests pass through the runtime’s validation and authority checks and retain their relationship to the work that requested them.
5. **Validate results and record outcomes.** The runtime validates returned results against the action contract and checks authority and any version preconditions before applying proposed changes. Accepted changes and their outcomes identify the committed checkpoint. Intermediate commits can make work visible while the invocation remains pending; a final outcome completes it with success, failure, or another terminal result defined by the contract.

The caller receives the invocation ref and can inspect or wait for its outcomes. Execution may finish immediately or remain pending while a coworker works. Reading an invocation or its outcomes does not execute the action again.

Denial of the original request ends that attempt before execution. Rejection of a later proposal from its authorized executor applies none of that proposal’s changes and records a non-final outcome, leaving the invocation pending by default. The executor can revise the proposal or explicitly finish with failure. Previously committed work remains recorded.

Storing a message, undertaking a response, and publishing a reply are separate actions. For example, a teammate’s question is stored in a conversation before the organizer starts a linked `respond_to--message` invocation. Publishing the reply through `reply_to--message` links it to the source message and the response invocation it fulfills. The runtime commits the accepted reply and the response’s completing outcome together.

A final outcome closes the invocation’s outcome history. Retrying failed work or following a redirect creates a new linked invocation with fresh authority checks. Inspection and delivery retries do not themselves repeat completed work.
