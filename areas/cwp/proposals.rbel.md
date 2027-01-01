# CWP proposals

These designs are retained for development and discussion. Their original
wording below includes proposed requirements; inclusion here does not claim
that the current runtime enforces them. The [core](cwp.rbel.md) defines a
coworker and executable pack declarations. Additional proposed definitions
below describe concepts still under development.

Before adding a required concept or guarantee to the core, identify a concrete
workflow, the failure without the proposal, and an executable check of its
boundaries. State the setup, implementation, and ongoing coordination cost
that the capability justifies. Recheck its assumptions and use existing
concepts when they can express the behavior. Account for coworkers and hosts
that already depend on an existing guarantee.
The [Motherboard acceptance case](../../projects/motherboard/INTENT.md) supplies
the immediate implementation target.

For the motivation behind CWP, read Randall Bennett’s essay,
[Why Coworker Protocol](../../memos/why-coworker-protocol.md).

## The CWP Reference (Ref)

CWP refs are how you refer to each resource in CWP. CWP form a graph, and a ref is the most basic unit for creating the graph. Refs look a lot like URLs, and mostly are the same thing but use reverse DNS generally.

```text
"./filename.rbel.md" ; relative local filepath.
"cwp://<root>[@checkpoint]/[<path>][#fragment]" ; url form
"~@[/<path>][#<fragment>]" ; relative to the current graph root
"~<name>[/<path>][#fragment]" ; a bound resource
```

The original draft proposed this absolute URL for the core document:

```text
cwp://org.coworkerprotocol/cwp.rbel.md
```

An optimized verison of this document designed for computers first would be:

```text
cwp://org.coworkerprotocol/cwp.rbel
```

For now, it's safe to just think of it like an HTTP url or uri (where it might not resolve to an actual file yet).

For local paths, we only allow relative to the current path, never absolute paths referencing the filesystem. Hosts are expected to resolve the absolute path which should remain opaque to CWP participants.

The [snapshot examples](test-ref-snapshots.rbel.md) check which version a
relative citation selects and which contributions a reader can find.
The [CWR resolver](../cwr/refs.rbel.md) reads one relative ref at an
explicit checkpoint in a session’s graph.

### Bindings

A binding gives a resource a short name in the current context. `~@` refers
to the current graph root. A bare name such as `~cwp` refers to the bound
resource itself. When a path follows the name, the resource resolves it.
For example, `~runtime/invocations/edit` asks the resource bound to
`runtime` to resolve `invocations/edit`.

The resource determines which operations it supports. A directory can
resolve a child such as `~adapters/software.rbel.md`. RBel's `require` needs
an executable document, so it never picks an entry point for a directory.
Relative loads inside a document start from that document's location.

Built-ins are bindings supplied by the host. The native and browser RBel
hosts bind `~rbel` to the language document, `~cwp` to the protocol and
`~cwr` to the runtime with its software adapter. A pack can load the same
documents wherever it runs. Naming a resource grants no additional authority.

## Resource versioning and storage ideas

The current runtime demonstrates in-memory checkpoints. The original draft
also described these broader resource and storage ideas:

Resources can optionally have checkpoints that are meant to describe the resource at a given instant. These identifiers are opaque, and will only be significant to host apps. For now, it's safe to largely ignore them as the first host apps barely support them... but they are a part of the syntax from the outset.

A CWP Node is meant to be an instance of a CWP Definition. Sometimes we store them as files, sometimes we store them as data in a database but it's an individually addressable unit.

## Independent work and grant lifetimes

The classification and expiry behavior below need executable enforcement
and boundary checks.

A coworker is a participant that can also dispatch new independent work. @you, @gm, and the dice-rolling coworker in Text Adventuring are coworkers, and therefore participants. Conversations and host software can serve as non-coworker participants, performing operations within already-admitted work.

Coworker identity is independent of how work is carried out. An execution integration connects the coworker to the implementation that performs its actions. Calling a non-coworker participant can remain part of existing work; dispatching work to a coworker crosses an independent-work boundary.

A grant’s stop TTL prevents new independent coworker admissions under that grant. Already-admitted work can continue invoking non-coworker participants within the grant’s scope until kill TTL. At kill TTL, no further actions may use that grant. These boundaries depend on the participant’s role in execution, not whether its implementation is a person, AI, or deterministic software.

## CWP Role

A role brings together multiple action definitions together into a set, which can be used by multiple coworkers.

## CWP Intent

An [intent](cwp.rbel.md#why-are-we-working) identifies a desired outcome.
This proposal gives coworkers a structured message to express or cite it.
The message can describe the purpose, outcome, context, constraints,
measures and when the intent applies.
The [intent template](../../resources/templates/INTENT.md) gives Values,
Risk Tolerance and Escalation Conditions their own sections. Values guide
ambiguous choices within the constraints. Risk Tolerance describes the
consequences coworkers can accept. Escalation Conditions identify decisions
that require someone else's authority.
The message and the objective have separate refs.

## CWP Decision

A decision is a message that makes an intent binding for some portion of the graph.

A proposal links to the intent and the part of the graph it would bind.
In a conversation or one of its branches, the conversation rules and each
coworker’s grants determine who can propose, accept, reject, comment on or
confirm a decision. Check each grant’s scope and lifetime when the coworker
acts. Within those rules, a proposal can specify who may respond in each
way and which responses it takes to confirm the decision.

Suppose a proposal requires Randall and Dan to accept. Randall replies
“Yeah, let’s do it.” Link his message to the proposal as his acceptance.
The proposal stays pending. When Dan also accepts, the decision takes
effect without another confirmation. A reader can trace the decision to
the proposal, both responses, their authors and the rules and grants that
made those responses count.

### Starting work in a branch

When a coworker starts work by creating a budget or issuing grants in a
branched conversation, link the branch and each new budget or grant to
the confirmed decision authorizing it in that conversation or an ancestor.
The coworker must also have authority to create the budget or issue the
grant. A link alone confers no authority.

One decision can cover several branches. For example, if Randall and Dan
authorize ten hours for a project, one branch can receive six hours and
another four. Giving the second branch five would exceed the decision.
Expanding the scope or total requires a new decision.

Check both directions. From a grant in the second branch, a reviewer with
access can find the decision and the messages that confirmed it. From the
decision, the reviewer can find both branches and their allocations. Check
that Randall’s acceptance alone cannot authorize either allocation.

## CWP Budget

A budget is an addressable resource that sets a spending limit in one
unit for a specified lifetime (TTL). A decision authorizing ten hours of
coworker time and $100 creates two limits, each with its own budget.
Work that consumes both must fit within both.

Branches can draw from a shared budget without agreeing on a split in
advance. They can also reserve a portion for a particular branch, as in
the six-hour and four-hour split above. A reserved portion counts against
the shared limit and stays unavailable to other branches.

To charge work to a budget, a coworker needs authority to perform the
action and a grant naming the budget they may use. Link the work and its
usage to the budget and the grant so a reviewer can trace each charge
back to the decision.

### Reserving and reconciling usage

Reserve capacity in every applicable budget before starting work. Keep
actual usage plus outstanding reservations within each limit. If two
branches each request the last available hour, only one can reserve it.
The other waits. Work needs another reservation before it can consume
more than it reserved.

When work finishes, charge actual usage and automatically release the
unused portion. If a coworker reserves the last hour and finishes in
40 minutes, 20 minutes become available again. The waiting branch still
cannot reserve a full hour.

### Running out or reaching expiry

When a budget runs out, pause work that needs more, preserve progress
and request additional capacity against the original decision. Increasing
the approved total requires a new decision.

A budget and each grant to use it have independent lifetimes. If one
coworker’s grant reaches its kill TTL at noon, pause work using that
grant, reconcile usage and release unused reservations. Other coworkers
with valid grants can keep using the shared budget. If the budget itself
expires on Friday, pause and reconcile all work drawing from it, even
if some grants last longer.

After expiry, request fresh authority for whatever expired. Unused
capacity in an expired budget cannot fund further work. Resume only
when the grant and budget are valid and the work has reserved capacity.

## CWP Policy

A policy defines the rules that determine whether a participant may exercise a capability. The runtime evaluates those rules against the facts of an invocation and any applicable policy grants.

Resource definitions normally declare policy constraints, with explicit override points. Changing a resource’s policies requires authority under the policies in effect before the change; a proposed change cannot authorize itself.

Access control follows established IAM precedence: applicable explicit denials block grants, and no sufficient grant means implicit denial. Permission boundaries limit what grants can authorize without granting access themselves. A layered or z-index representation must preserve these rules. Exact policy schemas and attachment rules remain open.

These are proposed protocol requirements. Enforcement claims belong to the particular host, adapter, or runtime and must be distinguished from verified behavior.

## Proposed CWP Policy Grant

[Conversation grants](conversation-grants.rbel.md) exercises live inheritance, recipient identity and denial in a branch tree.

Similarly to how an invocation is a single instance of an action, a policy grant is a concrete instance of a policy. It explains who granted the authority, who received the authority, and in which scope can the recipient exercise the capability. The scope can also limit the grant to particular resources, requests, budgets, or other conditions.

## Redirects and general proposal commits

The current action path demonstrates output validation and correction. The
broader redirect, arbitrary change-proposal, and expiry rules need their own
implementation and checks.

An invocation can have multiple ordered outcomes. Non-final outcomes leave it pending; a final outcome completes it. A redirect completes the original invocation. Following it is explicit and creates new linked work with fresh authority checks, including when the target is the same coworker through another integration.

A rejected proposal from the authorized executor produces a non-final outcome. None of the proposed changes are applied, and the invocation remains pending by default so the executor can revise the proposal or explicitly report failure. Storing the rejection outcome follows ordinary commit and checkpoint rules. Runtime-enforced expiry remains a separate boundary.

## CWP Secret

A secret is a value that can be referred to by ref, and to be read has disclosure requirements that must be fulfilled.

## CWP Secret Disclosure

A secret disclosure is a record of when a secret was disclosed and to whom. and for what purpose.

## Supporting definitions and executable packs

These proposed definitions are retained outside the core. The executable
coworker and pack declarations are defined in CWP.

```rbel code=load-coworker-definition
(require "cwp.rbel.md")
```

## The CWP Resource

A resource is an individually addressable value. Coworkers, messages,
invocations, and outcomes are resources. A reference identifies a resource.
The in-memory runtime records versions of resources at graph checkpoints.

## The CWP Reference (Ref)

A reference identifies a resource within a host's resolution context. The
RBel declarations below use symbols for declared identities; the in-memory
runtime also generates structured references for recorded work. Callers use
those references to read existing records without executing the work again.

## The CWP Edge

A CWP edge is a directed reference with metadata. It can connect resources
in the same graph or in different graphs.

Every CWP entity is an individually addressable node. This includes
definitions and individual occurrences. Named, directed edges identify
their relationships. For example, an invocation links to the action it
invokes, and a decision links to the intent it makes binding and the scope
where it applies.

## The CWP Node

A node is an individually addressable resource described by a definition.
Its storage format is a host implementation choice.

## CWP Graph

A CWP graph is a particular set of addressable resources, their relationships, and their current state. A pack supplies reusable definitions and resources from which a runtime can create a graph. Two adventures can use the same pack while keeping separate graphs.

Graphs can interconnect through edges while each keeps its own state
and access rules. For example, a work branch in a project graph can link
to a decision in the TeamWorkloop graph. Someone who can read the branch
can see the reference. Reading the decision still requires permission
in the TeamWorkloop graph. The link itself grants no authority to act.

A graph can have checkpoints identifying consistent versions of its resources and state. A participant-bound session lets a coworker act within the graph.

## CWP Participant

A participant is an addressable resource that can receive action requests.
Receiving a request does not grant authority to perform it. The runtime checks
applicable authority before dispatching the requested action.

## CWP Capability

A capability names a kind of work governed by authority checks. Each RBel
action contract below declares one capability. Multiple actions can declare
the same capability.

## CWP Action

An action names an operation with a contract for its inputs and results. In
this RBel representation, `input_valid` checks input and `output_valid` checks
successful output against the original input. The runtime checks the declared
capability before dispatch. Action names use `verb_with_snake_case--object_with_snake_case`,
such as `respond_to--message` and `reply_to--message`; the target participant
is supplied separately. See the [CWP style guide](style-guide.md).

## CWP Message

A message records information shared in a conversation. The runtime derives
its author from the participant-bound session. A reply identifies its source
message and the response invocation it fulfills.

## CWP Conversation

A conversation is a list of messages. A branched conversation links to its
parent conversation. Following those links gives its lineage.

## CWP Invocation

An invocation records one attempt to perform an action: caller, target, action,
input, selected execution integration, and outcomes. A child request can name
its parent invocation. Admission, execution, and result submission are
separate operations; admitting a request does not execute it.

The runtime validates input and authority before dispatch. Repeating a request
with the same request ID and contents recovers its invocation; changing the
contents under that ID conflicts. Reading recorded work does not execute it.
These recovery checks currently apply within the in-memory runtime's lifetime.
See the [action admission implementation](../cwr/runtime.rbel.md#action-admission-and-execution).

## CWP Policy Grant

A grant identifies authority available to a participant. Loading a pack or
requesting an action does not create that authority.

The in-memory runtime represents a grant as a reference, a grantee, and an
operation allowlist. Action checks match the caller and declared capability
against supplied grants. Executor receipt and completion require their own
grants and must match the selected coworker and integration. Resource reads
also check the resource's readers.

## CWP Outcome

An outcome records an invocation's result: invocation reference, status code,
completion flag, checkpoint, and result body. The action contract defines the
successful result body. Outcomes form an ordered history; a final outcome
completes the invocation.

On the configured action path, invalid successful output records a non-final
rejection and leaves the invocation running. A corrected submission uses a
new submission ID. A final result closes the invocation to new submissions;
repeating an identical recorded submission recovers its receipt.
See the [result submission implementation](../cwr/runtime.rbel.md#submit-a-result).

## CWP Pack

The executable pack declarations and constructor are defined in [CWP](cwp.rbel.md#cwp-pack).

## CWP Runtime

A runtime operates CWP graphs: it accepts requests, creates invocations, checks
authority, selects execution integrations, and records outcomes. A host
supplies the environment in which the runtime runs.

Checkpoints identify graph state. The number of graphs a runtime supports and its process arrangement are implementation choices.

See [Coworker Runtime](../cwr/cwr.rbel.md#action-lifecycle) for the action lifecycle.
