# The Coworker Protocol

The Coworker Protocol (CWP) gives people, AI and software a common way
to delegate work. It lets a team trace a result back to the request,
the coworker who acted and the authority they had.

A coworker’s goal guides their choices. Their authority limits which
actions they can take. An assistant can choose which meeting times to
suggest, but canceling an appointment to make room for the meeting
requires separate permission.

In the [RBel examples](#find-a-time-to-meet), a coworker named
`@calendar` finds a time for the team. If the organizer has a read-only
grant, the runtime denies the request before it reaches `@calendar`.

## What exists?

A **pack** describes coworkers, the actions they offer and the resources
they start with. A **graph** is a running instance of a pack. Two teams
can use the same calendar pack and keep separate histories and grants.

A **resource** is an addressable value. We call a typed resource with a
stable identity an **entity**. When drawing the graph we call it a **node**.
The organizer, a planning conversation and a message in it each have
their own identity. A **relationship** connects two entities in a specific
direction. If a conversation contains a message, we can follow that same
fact backward to find the conversation from the message.

A **ref** identifies a resource. A **revision** identifies a particular
state of that resource. A **checkpoint** selects a consistent view of the
whole graph, including relationships. These distinctions matter when
someone edits the plan after a decision.

| What I want to know | What I need |
| --- | --- |
| Where is the planning discussion now? | Its conversation ref, which survives a rename |
| Which wording did the organizer accept? | A citation to the specific revision they saw |
| Which other records were visible together then? | A graph checkpoint and permission to read those records |

A shared message ref has the form `cwp://<graph-uuid>/messages/<message-uuid>`.
A citation includes the whole ref so it identifies both the graph and
the message. The hosted intent tools currently read the latest state and
reject historical links. In the examples, `@calendar` has the local ref `calendar`.

## Why are we working?

Suppose our team wants everyone to take part in planning. The only hour
we all have free falls during dinner for one teammate. If you know why
we’re meeting, you might look for half an hour during everyone’s workday.
That judgment is part of why I asked for help.

An **intent** records a desired outcome. It has its own ref, so several
conversations can pursue it and the objective can survive any one of them.
Here is one way we could organize the scheduling work.

```text
“Find a time everyone can attend” ──parent────▶ “Include everyone in planning”
#planning                       ──advances──▶ “Find a time everyone can attend”
#planning                       ──contains──▶ “Can we meet for 30 minutes next week?”
```

**Parent** groups a narrower intent under a broader one. **Advances**
records an explicit claim that work supports an intent. In this model,
moving the scheduling intent under a different parent leaves the link
from #planning intact. Hosted intents keep the parent set at creation.
A conversation can advance several intents. Knowing where a discussion
belongs still leaves open whether the work succeeded.

In the opt-in TeamWorkloop host, an owner can ask Assistant to create
an intent with an optional parent, then link a conversation to it by
citing an earlier post. The child stores its parent ref. Each contribution
has its own ref and readers. The host creates immutable objectives.
Intent-to-intent contributions remain an experiment.

## How do we coordinate?

A **conversation** brings coworkers together around a discussion. Its
summary and intent bullets describe the local context. A **message**
records what someone said. A branch starts another conversation from
a particular message. We can open a branch to discuss time zones, follow
its origin back to the scheduling request and decide separately which
intent the branch advances.

The planning objective leads to the scheduling intent, then to #planning
and the post that asked for 30 minutes. The same links lead back from the
post to the objective. The cited post matters because a conversation can
cover several topics. A reply about lunch in #planning may have little to
do with scheduling.

The host checks what the acting coworker and everyone receiving the
answer may read. Even if both endpoints are visible, a private relationship
between them stays hidden. An empty result means there are no visible
matches. Following a link grants no additional access.

### What did we decide?

Suppose `@calendar` suggests Tuesday at 10 and I reply “yes.” Did I
agree that the time works, or ask you to send invitations? Citing both
the proposal and my reply helps clarify what I agreed to. A **decision**
should identify who accepted which version of the proposal and what
the acceptance covered. Formal
decision records are [proposed](proposals.rbel.md#cwp-decision). Today
the conversation supplies evidence for interpreting the reply.

Even a clear decision to send invitations leaves a separate question.
Does the coworker who will send them have permission to do so?

## How does work happen?

The organizer requests an **action** from `@calendar`. The runtime
checks the applicable **grant** and records the attempt as an
**invocation**. `@calendar` returns an **outcome**. A reviewer can
**grade** that outcome. If an assistant delegates part of the job,
the next request needs its own authority check.

In the example, the organizer can ask for suggestions and read results.
`@calendar` can execute the search and report back. Neither has a grant
to change anyone’s appointments. A retry with the same request ID and
input returns the original invocation.

### Find a time to meet

You ask `@calendar`, “When can we all meet for half an hour next
week?” `@calendar` can suggest a time. You decide whether to send an invitation.

The example uses a made-up week and never contacts a calendar service.
Start RBel (pronounced “rebel”) and enter `(require "~cwp")` in an
example fence. The examples run locally in memory.
Loading the file from a code fence installs the definitions
without running the scheduling example.

### CWP Coworker

A coworker is a person, AI or software participant that can request work
and perform actions. A reference identifies the coworker within the graph.
Here is the smallest declaration for `@calendar`.

```rbel code
(namespace cwp)
```

```rbel example=calendar-identity
(record/get '((ref calendar)) 'ref)
=> calendar
```

A declaration uses named fields. Each name occurs once. The
[declaration checks](declarations.rbel.md) cover the shape of each field.
The constructor checks that the actions, integrations and bindings fit together.

```rbel code=coworker-declaration
(require "declarations.rbel.md")

(define-function coworker-valid? (declaration)
  (and (record? declaration)
       (let ref (record/get declaration 'ref) (and ref (symbol? ref)))
       (bel/with (actions (record/get declaration 'actions)
              integrations (record/get declaration 'integrations))
         (and (cwp/actions-valid? actions)
              (cwp/integrations-valid? integrations (record/get declaration 'default_integration))
              (cwp/bindings-valid? (record/get declaration 'action_bindings) integrations actions)))))

(define-function define--coworker (declaration)
  (let normalized (cwp/normalize--coworker declaration)
    (if (coworker-valid? normalized) normalized
        (error 'invalid-coworker-declaration))))
(export coworker-valid?)
(export define--coworker)
```

Two refs in one declaration would make the identity of `@calendar` ambiguous.

```rbel example=one-identity
(cwp/define--coworker '((ref calendar)))
=> ((ref calendar))

(cwp/coworker-valid? '((ref calendar) (ref organizer)))
=> nil
```

### CWP Action

An action names work a coworker offers. You supply the target, `@calendar`,
separately from the action, `find--time`. The action contract names the
capability you need and checks the request and the answer.

`cwp/define--action-contract` pairs the required capability with
two predicates. The first checks the input. The second receives both
the input and the proposed answer so it can check that they agree.

```rbel code=define-action-contract
(define-function define--action-contract (capability accepts answers)
  (record/create 'capability capability
                 'input_valid accepts
                 'output_valid answers))
(export define--action-contract)
```

`@calendar` accepts requests for 30 or 60 minutes and suggests a start
time that leaves the full duration free.

```rbel example=meeting-length
(do (def meeting/input-valid (input)
      (or (= input '((minutes 30))) (= input '((minutes 60)))))
    (meeting/input-valid '((minutes 30))))
=> t

(meeting/input-valid '((minutes 0)))
=> nil
```

The result must include a start time and match the requested duration.
Here’s the contract that both the organizer and `@calendar` rely on.

```rbel example=availability-contract
(do (def meeting/output-valid (input result)
      (and (record? result)
           (string? (record/get result 'start))
           (= (record/get input 'minutes) (record/get result 'minutes))))
    (set meeting/contract
      (cwp/define--action-contract 'find--time meeting/input-valid meeting/output-valid))
    (record/get meeting/contract 'capability))
=> find--time
```

#### Shared response contract

When you reply to the teammate who asked you to find a time, you use
a different action. For `respond_to--message`,
the input identifies the source message and the result identifies the reply.
The same contract applies whichever integration responds.

```rbel code=respond-to-message-contract
(set respond-to-message-action
  (define--action-contract 'respond_to--message
    (function (input) (record/get input 'source_message_ref))
    (function (input output) (record/get output 'reply_message_ref))))
(export respond-to-message-action)
```

```rbel example=source-message
((record/get cwp/respond-to-message-action 'input_valid) '((source_message_ref question)))
=> question
```

### CWP Adapter

A communication adapter carries messages between a surface such as Slack
and the runtime. An execution adapter connects assigned work to a person,
software or an AI provider. The host supplies the implementation for each
adapter name.

You’ll use the REPL as the meeting organizer. The session adapter lets
you request work and read the answer.

```rbel example=meeting-organizer
(do (set meeting/organizer
      (cwp/define--coworker
        '((ref organizer) (integrations ((desk rbel-session session)))
          (default_integration desk))))
    (record/get meeting/organizer 'integrations))
=> ((desk rbel-session session))
```

### CWP Integration

An integration gives a coworker's connection to an adapter a name.
In `(desk rbel-session session)`, the name is `desk`, the adapter is
`rbel-session` and the mode is `session`. The host associates the connection
with an authenticated identity. A named provider integration can supply
configuration and override the coworker's instructions.

A person can check the team’s calendars by hand. Software can do the
same job. Either way, the organizer asks `@calendar` for the same action
and gets the same kind of answer.

In our sample week, everyone has an hour free on Monday at 6 pm and half
an hour on Tuesday at 10 am. The software suggests Tuesday when it can.

```rbel example=sample-week
(do (def meeting/suggest (session invocation input)
      (if (= 30 (record/get input 'minutes))
          '((start "Tuesday 10 am") (minutes 30))
          '((start "Monday 6 pm") (minutes 60))))
    (meeting/suggest nil nil '((minutes 60))))
=> ((start "Monday 6 pm") (minutes 60))
```

We choose software by default. The action binding tells the runtime to
call `meeting/suggest` when it selects the `automatic` integration.

```rbel example=calendar-integrations
(do (set meeting/calendar
      (cwp/define--coworker
        (list '(ref calendar)
              (list 'actions (list (list 'find--time meeting/contract)))
              '(integrations ((by-hand rbel-session session)
                              (automatic cwr/adapters/software action)))
              '(default_integration automatic)
              (list 'action_bindings
                (list (list 'automatic 'find--time meeting/suggest))))))
    (record/get meeting/calendar 'default_integration))
=> automatic
```

### CWP Invocation

An invocation records one attempt to perform an action. The organizer
supplies a request ID and the input. The runtime records the caller, target,
action and input, checks authority and records the selected integration
for accepted work. A required integration must be honored or the request
rejected.

```rbel example=meeting-request
(do (set meeting/request '((request_id "team-sync") (input ((minutes 30)))))
    (meeting/input-valid (record/get meeting/request 'input)))
=> t
```

The request can remain pending until the selected executor receives it.
Execution is the part of the invocation where the executor uses the
authorized context to do the work. The executor may request further
actions under its own grants. Reading the invocation does not run the search again.

### CWP Outcome

An outcome records what happened to an invocation. A final outcome closes
it. If the runtime rejects an invalid result, the executor can correct it
on the same invocation. An hour at dinner time would be a valid answer
to a different request. Here the organizer asked for half an hour.

```rbel example=check-duration
(meeting/output-valid (record/get meeting/request 'input)
                      '((start "Monday 6 pm") (minutes 60)))
=> nil

(meeting/output-valid (record/get meeting/request 'input)
                      '((start "Tuesday 10 am") (minutes 30)))
=> t
```

### CWP Grade

How happy would I be if this shipped? Anyone who can read a resource
version can grade it, including its author. A grade records the subject
and version, the grader and the score. A reason and a rubric reference
are optional. A shared reason should contain only information suitable
for the subject’s audience.

A rubric can describe a judgment or supply a function that computes a
score. A versioned reference lets reviewers check whether two runs used
the same rubric.

| Score | Meaning |
| ---: | --- |
| +3 | Best possible decision |
| +2 | Happy to see this again |
| +1 | Glad it shipped despite room for improvement |
| 0 | Unable to judge |
| −1 | Regret shipping it |
| −2 | Needs correction |
| −3 | Incident requiring immediate attention |

The score reflects the outcome alone. With the same circumstances and
rubric, a grader gives the same outcome the same score even if the
coworker explains it differently.

Different graders can disagree. Each assessment has its own record, so
a workflow can require a minimum score from a particular reviewer. A
score of zero means the reviewer couldn’t judge the outcome. A missing
review has no score. Passing a review confers no authority to act.

```rbel code=grades
(define-function score? (score)
  (contains? '(-3 -2 -1 0 1 2 3) score))

(define-function define--grade (subject version grader score (optional reason) (optional rubric))
  (if (not (score? score)) (error 'invalid-score))
  (record/create 'subject_ref subject 'version_ref version 'grader_ref grader
                 'score score 'reason reason 'rubric_ref rubric))

(define-function define--review (reviewer minimum (optional rubric))
  (if (not (contains? '(1 2 3) minimum)) (error 'invalid-review-threshold))
  (record/create 'reviewer_ref reviewer 'minimum minimum 'rubric_ref rubric))
(export score?)
(export define--grade)
(export define--review)
```

### CWP Grant

A grant authorizes a coworker to perform operations. The organizer can
ask for a time and read the outcome. `@calendar` can receive and complete
the request. Moving an appointment would require a separate grant.
The runtime checks the coworker and the selected integration when the
executor receives or completes work.

```rbel example=meeting-grants
(do (set meeting/grants
      '((ask organizer (find--time)) (inspect organizer (read-resource))
        (search calendar (execute--invocation complete--invocation))))
    (get 'ask meeting/grants))
=> (ask organizer (find--time))
```

For scoped operations, [grant evaluation](grants.rbel.md) checks a
recipient and an operation against the scopes supplied by the caller.
The [conversation example](conversation-grants.rbel.md) uses the current
branch and its ancestors alongside the runtime’s integration checks.

```rbel code=scoped-grants
(require "grants.rbel.md")
```

### CWP Pack

A pack bundles coworkers, resource templates and setup parameters for reuse.
The host supplies grants and installed adapters when it creates a graph.
[Pack composition](pack-composition.rbel.md) gives included packs distinct
namespaces and collects the actions and integrations declared by coworkers.
The constructor checks the combined declarations and returns the original pack.

```rbel code=pack-constructor
(require "pack-composition.rbel.md")

(define-function define--pack (declaration)
  (let combined (cwp/compose--pack declaration)
    (if (not (and (cwp/pack-authoring-valid? declaration)
                 (cwp/compiled-pack-valid? combined)
                 (cwp/unique-grants-and-bindings? combined)))
        (error 'invalid-pack-declaration))
    declaration))
(export define--pack)
```

The meeting pack brings the organizer and `@calendar` together.
It lists the capabilities they need. The setup below assigns them.

```rbel example=meeting-pack
(do (set meeting/pack
      (cwp/define--pack
        (list '(ref scheduling) (list 'coworkers (list meeting/organizer meeting/calendar))
              '(parameters nil) '(resources nil)
              '(capabilities (read-resource find--time execute--invocation complete--invocation)))))
    (map (record/get meeting/pack 'coworkers) (fn (coworker) (record/get coworker 'ref))))
=> (organizer calendar)
```

### Putting it together

The [in-memory runtime](../cwr/runtime.rbel.md) opens a session for each
coworker. The organizer asks for half an hour. The request stays pending
until `@calendar` receives it.

```rbel example=ask-calendar
(require "~cwr")
=> nil

(do (set meeting/graph
      (cwr/create--graph meeting/pack 'organizer
        (list '(ref meeting) '(runtime_ref local) '(parameters nil)
              (list 'grants meeting/grants)
              '(execution_grants (((calendar automatic) (search)))))
        (list '(rbel-session session nil)
              (list 'cwr/adapters/software 'action cwr/adapters/software/run--action))))
    (set meeting/organizer-session (cwr/open--session meeting/graph 'organizer))
    (set meeting/work
      (cwr/request--invocation meeting/organizer-session 'calendar 'find--time meeting/request '(ask)))
    (record/get (cwr/read--resource meeting/organizer-session meeting/work) 'state))
=> pending
```

`@calendar` receives the request and submits a suggestion. The organizer
looks up the answer using the same invocation reference.

```rbel example=calendar-answer
(do (set meeting/calendar-session (cwr/open--session meeting/graph 'calendar 'automatic))
    (cwr/run--invocation meeting/calendar-session meeting/work '(search))
    (let outcome (cwr/await--outcome meeting/organizer-session meeting/work)
      (record/get (cwr/read--resource meeting/organizer-session outcome) 'result)))
=> ((start "Tuesday 10 am") (minutes 30))
```

If the organizer repeats the request with the same ID and input, the
runtime returns the original invocation.

```rbel example=same-request
(= meeting/work
   (cwr/request--invocation meeting/organizer-session 'calendar 'find--time meeting/request '(ask)))
=> t
```

What if the organizer has permission only to read an existing result?
With just the `inspect` grant, the organizer can read the earlier result.
The runtime denies a new search before `@calendar` receives it.

```rbel example=read-only
(let denied (cwr/request--invocation meeting/organizer-session 'calendar 'find--time
               '((request_id "another-time") (input ((minutes 60)))) '(inspect))
  (let outcome (cwr/await--outcome meeting/organizer-session denied)
    (record/get (record/get (cwr/read--resource meeting/organizer-session outcome) 'result) 'reason)))
=> permission-denied
```

You can now tell your teammate, “Tuesday at 10 works for everyone.
Should I send the invite?” Everyone’s calendar is still exactly as it was.

### Why Tuesday at 10?

The outcome links Tuesday at 10 to the invocation. The invocation shows
that the organizer asked for 30 minutes and `@calendar` ran the search.
The grants explain why each coworker could act.

The planning post and its intent explain why half an hour mattered.
That slot lets everyone attend during the workday. The scheduling
example runs the search and checks authority. The separate planning
example shows how the post connects to the team’s objective.

## Further reading

- [The planning example](entity.rbel.md) runs a graph traversal in both
  directions and checks which paths the audience may see.
- [Hosted intent tools](../../projects/teamworkloop/README.md#trace-a-conversation-to-an-objective)
  shows how to create and follow links across a restart.
- Randall Bennett’s [Why Coworker Protocol](../../memos/why-coworker-protocol.md)
  explains why coworkers need room to exercise judgment.

## Experiments

An experiment names the scenario version, conditions, repetition count,
reviewer and rubric version. Each trial preserves the decision with
the evidence available at decision time. A changed rubric can assess
that same case again. Changing the inputs creates a new case.

```rbel code=experiment
(define-function define--experiment (scenario conditions repetitions reviewer rubric)
  (if (not (and scenario conditions (integer? repetitions) (> repetitions 0) reviewer rubric))
      (error 'invalid-experiment))
  (record/create 'scenario scenario 'conditions conditions 'repetitions repetitions
                 'reviewer reviewer 'rubric rubric))

(define-function define--case (condition repetition origin evidence)
  (if (not (and condition (integer? repetition) (> repetition 0)
               (contains? '(ordinary flawed) origin) evidence)) (error 'invalid-case))
  (record/create 'condition condition 'repetition repetition 'origin origin 'evidence evidence))
(export define--experiment)
(export define--case)
```
