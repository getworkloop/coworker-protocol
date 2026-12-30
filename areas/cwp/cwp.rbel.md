# The Coworker Protocol

The Coworker Protocol (CWP) gives people, organizations, AI and
software a common way to delegate work. A team can trace a result back
to the request, the coworker who acted and the authority they had.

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

A conversation or message bookmark has the form `cwp://<uuid>`.
A graph also has its own UUID. A reader checks the resource type against
the durable claim in an authorized context. Adding a conversation to a
project preserves its identity and the identities of its messages.
Older links such as `cwp://<graph-uuid>/messages/<message-uuid>` still
resolve within the named graph. Possession of a link grants no access.
The hosted intent tools currently read the latest state and
reject historical links. In the examples, `@calendar` has the local ref `calendar`.

### How does the graph change?

A **commit** records one immutable transition from a parent graph state.
The graph's **mainline** is the accepted sequence of commits. An edit to
the meeting duration creates a new version of the plan under the same
ref. A commit can change several entities together. Its ref identifies
the transition, while a checkpoint tells a reader where to read the
resulting state.

**Implemented today.** The Coworker Runtime (CWR) records resources
and invocations, checks grants and supports checkpoint reads. Its local
SQLite log checks the expected position before appending a batch.
A log position can cover multiple checkpoints. The hosted intent tools
below are optional. The calendar walkthrough uses the in-memory runtime.

**Experimental.** The following model generalizes these operations to
typed entities, reusable relationship definitions, local commits and
governed publication. The small examples use symbolic refs in one
graph. Their record shapes illustrate the model and may change.

The executable definitions share the CWP module namespace. To check
all examples in order, start `coworkers/bin/rbel` from the repository
root and enter `(require "~@/areas/cwp/cwp.rbel.md")` in an example fence.

```rbel code
(namespace cwp)
```

### What does a version mean?

A **type** defines valid content, relationships and available actions.
A type is itself a versioned entity. A host can start with one trusted
definition for describing types. Each entity version pins the type
revision that explains its **content**, stored as RBel data. Reading a
note that looks like a program leaves it as text. A host must explicitly
select an evaluator to run a rule.

A type is an entity. Its pin pairs `cwp://type` with `cwp://type@revision`. The `type_ref` identifies
the logical type across renames. Its current `definition_ref` selects
one immutable publication. A record stores only its `definition_ref`.
The immutable definition supplies its logical type. Relationships pin
each endpoint by its exact definition ref.
Publication dates can help readers find a revision.

Revision 4 of the plan below uses the January 1, 2027 definition, which
allows 30 or 60 minutes. The February 1 definition allows only 60 minutes.
The original plan remains valid under its January definition.

```rbel example=plan-definition
(do (set meeting/plan '((ref sync) (revision 4) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73f03e7dac76@01a2c7e6-dd36-7683-8cbe-73f12103ba90)
                        (content ((minutes 30)))))
    (set meeting/january-definition '((pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73f03e7dac76) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73f03e7dac76@01a2c7e6-dd36-7683-8cbe-73f12103ba90))) (durations (30 60))))
    (define-function meeting/valid-plan? (row definition)
      (and (= (record/get row 'definition_ref) (record/get (record/get definition 'pin) 'definition_ref))
           (contains? (record/get definition 'durations)
                      (record/get (record/get row 'content) 'minutes))))
    (meeting/valid-plan? meeting/plan meeting/january-definition))
=> t

(meeting/valid-plan? meeting/plan '((pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73f03e7dac76) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73f03e7dac76@01a2c7e6-dd36-7683-8cbe-73f40170d880))) (durations (60))))
=> nil
```

Migrating the plan requires a new entity version with content that
passes the new definition. A **namespace** gives a short name to a ref.
In the proposed graph lookup, `~@/types/plan` starts at the graph's root
namespace. Resolve each segment at one checkpoint, checking access to
each namespace and the target. Save the resolved identity and revision.
If the binding changes before publication, resolve again or report a
conflict. Later renames cannot rewrite the pin.

RBel's `require` already resolves `~@/` from the host's source root.
Graph lookup loads no code. A missing module never falls back to a graph
search. Hosted UUID refs still work independently of friendly names.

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

### Can two kinds of work advance the same intent?

A **relationship type** defines a direction, allowed endpoint types
and how many links are allowed. Declare it once and reuse it. Here both
conversations and invocations can advance many intents. Each assertion
names the same definition. Reverse lookup reads that assertion backward.

```rbel example=reusable-relationship
(do (set meeting/advances '((pin (advances 1))
                            (from (conversation invocation))
                            (to intent) (limit many)))
    (define-function meeting/connect (kind source target)
      (if (and (contains? (record/get kind 'from) (first source))
               (= (record/get kind 'to) (first target)))
          (list (record/get kind 'pin) (second source) (second target))))
    (meeting/connect meeting/advances '(conversation planning) '(intent include-all)))
=> ((advances 1) planning include-all)

(meeting/connect meeting/advances '(invocation search) '(intent include-all))
=> ((advances 1) search include-all)

(meeting/connect meeting/advances '(intent include-all) '(conversation planning))
=> nil
```

This example checks direction and endpoint kinds using supplied labels.
A host must resolve real endpoints and check cardinality across the
resulting graph. A parent ref can live in the child's content when it
shares the child's lifetime and readers. Give a contribution its own
ref when it needs independent evidence, access, revision or revocation.
Keep the message that expressed an intent separately addressable.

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

A **coworker** can be a person, an organization, an AI or a software
service. A coworker can request work and perform actions. When a person
acts for an organization, the record should identify both and show
what the organization authorized. Each has its own ref in the graph.
Here is the smallest declaration for `@calendar`.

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

In the model, a **type declares** the action and its contract. A
**coworker implements** it through an integration. Two calendars can
implement the same scheduling contract using different search strategies.
Today the pack places contracts directly on coworker declarations.
The example below shares one contract explicitly. General lookup through
a versioned type remains experimental.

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
    (set meeting/calendar-type
      (record/create 'pin '(calendar-type 1)
                     'actions (record/create 'find--time meeting/contract)))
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
              (list 'actions (record/get meeting/calendar-type 'actions))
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

A pack bundles coworkers, resource templates, setup parameters and
[entity definitions](entity.rbel.md#entity-schemas) for reuse. A pack
can supply just the types and relationships another pack needs.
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

## What can we try locally?

Suppose the organizer drafts a 60-minute plan and then marks it ready.
A **mutation** is a deterministic change to graph data. Given the same
parent, pinned rules and recorded inputs, replay must yield the same
change or conflict. An **effect** reaches outside the graph, like sending
an invitation. Record a coworker's choice or a service response as input
so replay never asks the coworker again or sends another invitation.

In the experimental model the organizer sees a permitted snapshot B
plus local commits E and F. F depends on E. Other readers still see B.
While the organizer works, another writer publishes C. Replay E's request
on C, then F's on the accepted replacement for E. These new commits
preserve the original requests and identify the drafts they supersede.

```rbel example=duration-draft
(do (define-function meeting/edit (current expected replacement)
      (if (= current expected) replacement 'conflict))
    (set meeting/minutes (record/get (record/get meeting/plan 'content) 'minutes))
    (meeting/edit meeting/minutes 30 60))
=> 60

(meeting/edit 45 30 60)
=> conflict

(record/get (record/get meeting/plan 'content) 'minutes)
=> 30
```

The example tests one precondition. In a graph, matching content alone
cannot prove ancestry. Stop on a missing dependency, conflicting edit
or lost grant. If F fails after E was published, E remains on mainline.
An exact retry returns the earlier receipt. Reusing its request ID for
different input fails.

One invocation can span commits for request, progress and outcome. Each
mutation traces back to the invocation responsible for it. Delegated
work and independent approvals have their own linked invocations.
Publish pending effect requests with the accepted changes. Only then
may an authorized executor send an invite and record success or failure.
Delivery retries need a stable key and cooperation from the receiver.

## Who can lower a quorum from five to three?

This experiment computes a decision in memory. It writes no policy.

Suppose the team wants faster reviews of scheduling rules. That intent
explains the proposal. A **policy** sets conditions for acting. A
**grant** gives a particular coworker authority within a scope. A vote
records consent. The publisher needs both sufficient consent and a grant.

**Five distinct eligible reviewers must approve the change.** The rule
at the actual parent governs publication. A proposal cannot authorize
itself by changing the rule or granting its author permission.

| Event | What the team can do |
| --- | --- |
| Open proposal P at Base | Revision R pins Base, policy Q5, the edit from 5 to 3 and the unchanged group and counting rules. |
| A, B and C approve R, then A repeats | Three count. Each approval can advance mainline under its own recording grant. |
| D approves | Four still fall short. Review stays open. |
| E approves | At parent H5, Pat can publish if all five remain eligible and Pat still holds the publication grant. |
| Publish commit K | The decision, installation of Q3 and closure of P become visible together. |
| Open a fresh proposal | Three eligible approvals of that proposal now meet the threshold. |

The example assumes authenticated votes and a roster listing each
eligible member once. Counting each roster member once excludes
repeats, outsiders and votes for another revision. The caller supplies
the parent's rule and Pat's authority separately.

```rbel example=quorum-change
(do (define-function meeting/check-publication (rule revision roster votes authorized)
      (let counted
        (filter roster (function (who) (contains? votes (list who revision))))
        (if (and authorized (>= (length counted) (second rule)))
            (list 'accepted rule revision counted)
            'pending)))
    (set meeting/roster '(a b c d e)
         meeting/four '((a r) (b r) (c r) (a r) (outsider r) (d r) (e other))
         meeting/five (append meeting/four '((e r))))
    (meeting/check-publication '(q5 5) 'r meeting/roster meeting/four t))
=> pending

(meeting/check-publication '(q5 5) 'r meeting/roster (take meeting/four 3) t)
=> pending

(meeting/check-publication '(q5 5) 'r '(a b c d) meeting/five t)
=> pending

(meeting/check-publication '(q5 5) 'r meeting/roster meeting/five nil)
=> pending

(meeting/check-publication '(q5 5) 'r meeting/roster meeting/five t)
=> (accepted (q5 5) r (a b c d e))

(meeting/check-publication '(q3 3) 'next meeting/roster '((a next) (b next) (c next)) t)
=> (accepted (q3 3) next (a b c))
```

### What if mainline moves?

Reconstruct the candidate on the latest parent. Recheck authority,
eligibility and policy there. Check content, endpoint types and required
relationships in the resulting state. Publish the whole batch only if
the parent is still current. Otherwise repeat the checks. No transaction
stays open while reviewers deliberate.

Approval records and unrelated edits can move the tip without changing
R. Compare the reviewed edit, preconditions and material assumptions.
Changing the minimum to two or replacing the group definition needs a
new revision and fresh votes. If equivalence is uncertain, reopen review.
If E simply loses eligibility under the same rule, the example counts
four. Revoking Pat's grant blocks publication even with five votes.

### How can we verify K later?

Follow K to its actual parent H5 and the decision identifying R. Recover
the original base and edit, Q5's content, type and evaluator versions,
each vote and recording commit, identities, membership, grants and
revocations. Check authority when each vote was recorded and again for
publication. Recompute the five names and exclusions at H5, including
A's repeat. Compare the accepted mutations, publisher, invocation and
outcome with the reviewed change. Today's roster and Q3 cannot explain
K. If required history is missing, report **unverified**.

**Undecided.** Which dependencies make a review stale? Should other
pending Q5 proposals restart or finish under five? How should withdrawal,
self-approval and multiple identities count? The local log can reject a
stale append. How should hosts bind every governance check to that
operation, retain old evaluators and handle delivery retries?

## Can two teams decide independently?

**Proposed federation.** One Infra graph offers the same `deploy--service`
v2 release to Eng and Prod. Each team sees an interface scoped to its
session. Eng can discover `preview--deploy` and Prod can discover
`read--release`. Neither sees Infra’s internal routing.

| Question | Who decides? |
| --- | --- |
| **Exposure** — What can I discover? | Infra chooses what to list for each audience. Hiding a listing leaves existing grants intact. |
| **Authority** — May I call it? | Infra checks the caller’s grant even for a known version. A service calling as itself needs its own grant. |
| **Trust** — Whose evidence counts? | Each recipient sets its own rules for accepting a claim about an exact version. |

Eng accepts Infra’s claim that it tested this exact v2 and adopts it.
Prod has no matching trust rule, records a decline and keeps v1.
Each team’s owner commits the decision in that team’s graph. Infra
cannot commit for either team, and neither team can commit for the
other. Adoption alone grants no permission to deploy.

To explain Eng’s choice later, replay the received offer and claim
against Eng’s policy at the decision’s parent. Check the actor and
resulting version against the saved decision. In the experiment,
withdrawing trust changes the evaluation of a pending offer and leaves
the earlier decision and installed version intact.

**Experiment limits.** The identity example identifies v2 by resource
revision 1 and `build-42`. The trust and proposal examples use source
checkpoint 23 for v2 and 11 for v1. These are fixture labels, separate
from SQLite log positions. The examples agree on who adopted or declined
which release. They establish no mapping between version identifiers.
Only the proposal example reopens separate logs and verifies decisions
after restart. The examples assume identities, simulate delivery and
exercise no network authentication, concurrent publication or deployment.

### Whose evidence does Labs trust?

**Proposed trust model.** Labs records a private assessment of a subject
for a particular scope. Labs trusting a contractor for supplier review
says nothing about the reverse direction or another scope. An introduction
can move Labs from no record to 0 (aware and undecided).

| Assessment | Meaning | How Labs decides |
| --- | --- | --- |
| ±1, ±2, ±3 | Trust (+) or distrust (−) in evidence, domain knowledge or judgment, respectively | Grades on outcomes may inform these assessments. |
| +4, −4 | Authorized representative or opponent | The owner explicitly decides who represents or opposes Labs. |
| +5, −5 | Own credential or impersonator | The owner explicitly decides the identity relationship. |

No accumulation of grades establishes representation or identity.
Even +5 cannot authenticate a caller or grant permission to act.

**Superblock.** Labs marks X as an impersonator (−5). If the contractor
positively trusts X in that scope, Labs denies the request even with
valid Infra eligibility. This checks one hop from the contractor to X.
Trust from X to the contractor does not match. With permission, a verifier
returns only the result. Hidden or missing evidence, missing permission
or an unverified withdrawal means unknown and sends the case to review.
A verified withdrawal clears this match. With the trusted introduction
and valid eligibility, Labs can then accept. Submitting a bid still
requires a separate Labs grant.

### How does Labs recognize Infra?

Labs independently confirms Infra’s stable graph ref and initial public
key, checks current key control and explicitly records the binding.
Labs separately decides who may sign eligibility claims and who may
rotate keys. An authenticated signature identifies the signer. Labs
still decides whether to rely on that claim.

For planned rotation, the authorized current key signs the graph ref
and old and new keys. The successor signs the same change to prove
possession. Labs keeps the graph ref and rejects newly presented receipts
under the retired key. To replay an earlier decision, Labs checks the
saved receipt against the binding then in force and uses the policy and
evidence available then. A successor’s revocation of that claim sends
the current case back to review without rewriting the earlier acceptance.

**What runs today.** Separate local experiments simulate private screening
and policy decisions, and verify signatures, rotation and replay after
restart with a preconfirmed binding. First contact and live federation
remain proposals. The executable outcome grades and grants here are
unchanged.

## Further reading

- [The planning example](entity-path.rbel.md) runs a graph traversal in both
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
