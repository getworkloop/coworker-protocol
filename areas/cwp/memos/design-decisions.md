# CWP decisions on views, authority, execution and graph identity

Design record · December 30, 2026 · Decisions 1–102, including 8a and 8b

These decisions guide pack authors and runtime implementers. They describe
agreed behavior. Some features still need implementation and tests. The
names below illustrate the contracts and leave the exact RBel syntax open.
Keep the decision numbers stable when adding or superseding decisions.

An **intent** describes the outcome and why it matters. A **coworker** takes
responsibility for it. A **capability** describes an operation. A **grant**
confers authority. A **process** executes work. A **receipt** records evidence
of what happened. Assigning work alone confers no authority.

## Views and navigation

See the [entity example](task-entity.rbel.md) and [view example](task-views.rbel.md).

1. **Views are entities.** Publish, authorize, customize and revise a
   declarative view using the same CWP mechanisms as other entities.
   An authorized coworker can change the interface without a client release.
2. **Views compose.** A dashboard can use a list, a row and a coworker card,
   each declaring its own dependencies. Allow arbitrary nesting and inline
   layouts without publishing every fragment separately.
3. **Clients implement a versioned vocabulary of primitives.** Use semantic
   controls, layouts and style tokens. BFDS renders them on the web. Extend
   the vocabulary deliberately. Graphs cannot inject arbitrary HTML, CSS or JS.
4. **i2 derives data requirements from the view.** Combine nested selections,
   relationships and dependencies. CWR plans and authorizes the reads.
   Views are live by default. Authors do not write a separate fetch,
   subscription or cache synchronization routine.
5. **Durable actions invoke entity mutations.** Views gather input and
   present outcomes. CWR determines availability and rechecks authority,
   target identity, revision and business rules at commit. Hiding a button
   provides no enforcement.
6. **Local state is limited to interaction primitives.** Start with selection,
   draft, expanded, focus and navigation. Each needs defined scope,
   lifetime and reset behavior. A draft holds user edits against a pinned
   revision. Keep graph data in CWR and derived values in pure expressions.
   No general-purpose local state, effect hooks or mirrored query results.
7. **Navigation uses stable CWP addresses.** A graph declares destinations
   and exposed paths, including paths pinned to a revision such as
   `cwp://entity@rev/path`. Clients own history and presentation.
   Following a link checks the reader's authority.

## Disclosure across graphs

8. **Exposure is a distinct authority.** A reference points to a resource
   and grants nothing. Reading information does not authorize sharing it.
   Check the actual audience and permitted transformation for every source
   contributing to an output, including summaries and aggregates.

**8a. Separate live exposure from independent publication.**

| Permission | What it allows | Effect of source revocation |
| --- | --- | --- |
| Read | Consume an authorized projection | Further reads require current authority |
| Expose | Offer an addressable projection under continuing source authority | Dependent retrievals must honor revocation, even for cached or revision-pinned data |
| Publish | Create an independently governed derivative within the grant | A valid existing publication keeps its own identity, history, permissions and lifecycle |

Preserve provenance without revealing private participants or source data.
Revocation cannot recall plaintext already delivered. Require evidence of
authority fresh enough for the operation. Sensitive reads fail closed when
the peer cannot establish freshness. A partition can delay revocation discovery.

**8b. Re-exposure requires an explicit grant at every hop.** There is no
default depth cap when onward delegation is permitted. An upstream owner
can constrain depth, downstream audiences, transformations, expiry and
further delegation. Each hop can only narrow those terms. A permitted
intermediary and a permitted final audience can be different. Reject cycles.

For example, Randall allows Motherboard to expose seconds [30, 60) of a
private video to a school. Motherboard exposes [0, 10) of its preview.
The school receives [30, 40) of the original. A read-only grant ends the
chain. Publishing an independent clip requires separate permission.

## Connections and capability resolution

9. **Capabilities are versioned entities.** Describe discoverable operations,
   inputs, outputs, effects and required authority. Keep the definition,
   provider implementation and grant distinct. Graphs can publish capabilities.
10. **Graphs own connections.** Each connection identifies an account and
    its configuration. A trusted adapter holds the credentials. Multiple
    coworkers can receive different grants. A personal graph can expose a
    narrow Gmail operation to a family graph without sharing the account secret.
11. **Resolve requests independently of the provider by default.** A caller
    may require a specific connection, channel or conversation. Native adapters,
    another graph or Moldable may supply an implementation. Preserve specific
    service semantics. Never silently change sender, audience, disclosure,
    cost or delivery guarantees during fallback.
12. **Filter on constraints before ranking preferences.** For “cheapest
    Qwen,” require the model family and all applicable budget, context,
    residency and disclosure constraints, then minimize cost. Define ranking
    policy in RBel. Retain an inspectable explanation of the eligible
    alternatives, selection and actual cost. Escalate if no candidate qualifies.

## Intents and execution

See [intents, roles and grading](intents-roles-and-grading.md).

13. **Intents are first-class entities.** Combine prose and executable RBel
    under shared headings. Purpose and outcomes define success. Context and
    data bound the inputs and their use. Constraints determine eligibility.
    Judgment ranks choices. Verification tests outcomes. Escalation, activation
    and revalidation govern what happens next. Human, AI and deterministic
    judgment can participate at different steps.
14. **Intents outlive executions.** Persist one-time and standing objectives
    independently of any assigned coworker, process, model or server.
15. **Delegation preserves hard constraints.** Link child intents to their
    parents. Children can refine purpose and judgment and narrow authority.
    A larger scope requires an explicit decision by the appropriate authority.
    Count commitments across all descendants against the shared parent budget.
16. **Activation is durable and deduplicated.** Graph events, schedules and
    conditions can activate an intent. Use live dependencies where applicable.
    Preserve pending work across restart and avoid repeating completed effects.
17. **Escalation creates a related intent.** Suspend only dependent work.
    A human, authorized coworker or policy can resolve the escalation.
    Retain the decision and its relationship to the original work.
18. **Completion and satisfaction are separate.** Execution can finish with
    a verified, failed or inconclusive outcome. Mark the intent satisfied only
    with the required evidence. Revalidate standing intents when conditions
    change. A settled payment alone does not prove inference delivery.
19. **Pin each execution to its intent revision.** Existing work can retain
    its instructions unless superseded, cancelled or revalidated. Check current
    authority on subsequent operations. Historical instructions cannot revive
    a revoked grant.

## Grants and approval

20. **Grants are independently managed entities.** Record issuer, recipient,
    scope, constraints, delegation rights, conditions, lifecycle and audit
    history. Grants can depend on current graph facts such as membership.

    | State | Start work | Continue existing work |
    | --- | --- | --- |
    | Active | Within scope | Within scope |
    | Draining | Denied after `start-until` | Within existing limits until `execute-until` |
    | Revoked or expired | Denied | Cancel and prevent further effects |

    Apply the same distinction to manual drain and hard revocation. Spawning
    replacement work cannot evade drain. Cancellation cannot undo a committed
    external effect.
21. **Renew only under explicit policy.** Recheck conditions before renewal.
    If verification fails, existing expiry stands. Never renew a revoked grant
    or expand its scope through renewal. Explicitly indefinite grants are valid.
22. **Approvals that confer authority issue scoped grants.** For example,
    authorize one exact message to one candidate within 24 hours. Agreement
    with a hiring plan can remain an ordinary entity mutation.
23. **Compose grants only to satisfy declared requirements.** CWR checks
    the full authority path and records evidence in the receipt. Two separate
    $500 grants do not implicitly authorize a $1,000 purchase. Read access and
    a general send grant do not together authorize confidential disclosure.

## External operations

24. **Record uncertain outcomes explicitly.** An invocation can be pending,
    running, succeeded, failed, unknown or cancelled. Use unknown when an
    effect may have occurred but confirmation is missing. Reserve cancelled
    for work stopped before the effect occurred. Preserve confirmed facts
    separately, such as a settled payment with no inference result received.
    Reconcile the original invocation before retrying. A grant to investigate
    its outcome does not authorize repeating the operation.

25. **Declare retry semantics per external operation.** Keep one stable
    invocation identity across attempts and restarts. Recheck current
    authority before each attempt. Distinguish repeatable reads, retries
    under a provider-enforced idempotency key, reconciliation before retry,
    retries requiring approval and operations that never retry automatically.
    If an effect is uncertain and the provider cannot guarantee deduplication,
    escalate. A new attempt must not silently create a second obligation.
26. **Every invocation leaves a durable receipt.** Record the requester,
    intent revision, capabilities, connection, grants, chosen provider,
    cost, outcome and supporting evidence where applicable. Distinguish
    provider claims from independent checks. Configure detail and retention
    by policy. Redact, omit or separately protect sensitive inputs and
    outputs. Reading a receipt grants no access to its underlying resources.
27. **Preserve immutable observations.** Append attributable attestations
    instead of overwriting earlier evidence. Each graph derives status
    under its own trust policy. A payment can settle, a client can time out
    and a provider can attest to completion. Those facts can coexist
    without proving delivery to the client.

## Identity and graph participation

28. **A coworker persists across implementations.** Record which human,
    model, program or service performed each execution. A change of
    implementation preserves the coworker's identity, relationships and
    history. Enforce grant restrictions on eligible implementations.
    Authorize and disclose changes between human and automated operation.
29. **Identity applies to people, organizations, agents, software, appliances
    and graphs.** Express control, responsibility, representation and
    vouching through ordinary relationships and attestations. These are
    examples. Leave the vocabulary open for graphs and packs to evolve.
    No universal owner or fixed relationship schema is required.
30. **Identities can span graphs.** Each graph decides what it knows about
    a participant, what it trusts and what it permits. Support local
    identities and distinct identifiers across contexts. Participation
    need not reveal a globally linkable identifier.
31. **Prefer minimal identity disclosure.** This is a direction for design.
    Allow anonymous access where appropriate and request only the evidence
    an operation needs. Leave evidence formats and verification levels
    open. A pseudonym alone cannot guarantee anonymity.
32. **A graph can participate as a coworker.** Metal can address Workloop,
    grant it capabilities, delegate an objective and receive results.
    Workloop can route work internally without exposing its organization.
33. **Graph nesting describes an organization.** A recruiting graph can serve
    Engineering and Sales at once. Nesting and navigation confer no
    implicit data access or administrative rights in either direction.
    Nesting creates no entity edge that a query can follow into another
    graph (decision 101). Joining or leaving a graph preserves the
    participant's identity.
34. **Graphs declare their external interfaces.** Expose selected views,
    capabilities, entities, events and intents to authorized audiences.
    A graph can present different interfaces to different participants.
    Discovery alone grants no right to invoke an operation or read its data.
    Keep internal implementation details private.

## Components, query demand and navigation

Decisions 35–46 refine decisions 1–7. The
[component acceptance checklist](component-acceptance.md) follows one
project from its first render through Back and Forward.

35. **Start with BFDS.** Use existing BFDS components, properties and
    style tokens to guide the first client vocabulary. Register supported
    components under `bfds/`. Packs and graphs compose their own views
    using the same calling convention. Generalize the primitives after
    exercising the library in applications.
36. **Component tags are RBel expressions.** Lower tags to `render`.
    Accept one optional configuration expression that yields a record.
    Quote static records and use quasiquote with unquote for dynamic
    entries. Children are ordinary expressions. Write literal text in
    double quotes. A bare symbol looks up a binding.
37. **Components are values.** Use `define-component` to name a reusable
    component and declare its inputs. A library tag names a registered
    control. A namespace reference selects a component. A lexical binding
    can supply the row inside a list. Start with choices i2 can resolve
    during compilation so each caller gets its own selection.
38. **Children are lazy.** A layout receives an ordered collection of
    immutable renderable values. It can ignore, forward, rearrange or wrap
    them. Preserve the author's lexical scope. Pass named children such as
    a sidebar through ordinary record entries. Leave each subtree
    unevaluated until the layout uses it.
39. **Compile possible reads and activate them on demand.** i2 derives
    dependencies through composition. CWR evaluates graph conditions on
    the same authorized snapshot as the selected branch. The renderer
    signals local conditions such as expansion. Skipping a child must
    also skip reads and subscriptions needed solely by that child.
40. **Distinguish conditional, deferred and windowed reads.** A false
    condition removes demand. Deferred work can finish after the initial
    view is ready. A window requests a bounded range in stable order.
    Plan the range before constructing rows. Keep fetching, scheduling
    and cleanup out of component code.
41. **Share compatible live demand.** Reuse work only where the query,
    parameters, snapshot and authorization context allow it. Releasing
    one consumer preserves the others. Release a branch when its final
    consumer leaves. Discard late deliveries from retired subscriptions.
    Check current authority on activation and on subsequent changes.
42. **Declare interaction state at the top of the component.** Put
    `state` declarations before render expressions. Initialize each once
    per mounted instance. Events change local state. Rendering describes
    the event and stays pure. Keep graph facts in CWR, derive presentation
    values with expressions and let the runtime track pending mutations.
    A draft stores the reader's edits against a source revision.
43. **Key by stable identity.** Within a navigation entry, identify an
    instance by parent, declaration site and stable entity identity.
    Carry identity through a collection even when a child receives only
    a title. Require an explicit stable key for ambiguous stateful rows.
    Diagnose missing or duplicate keys. Never fall back to position.
44. **Use revisions for invalidation.** Reordering or revising an entity
    preserves its instance. Check affected dependencies and suppress
    redundant rendering when the authorized projection is unchanged.
    Keep mutation targets and revisions current. Changes to permissions,
    local state and inputs can independently trigger updates. Replacing
    an entity disposes the old instance and its demand.
45. **Preserve the reader's place per history entry.** Back and Forward
    restore bounded presentation state such as expanded sections, selected
    tabs, scroll position and eligible drafts. Fresh navigation creates
    an independent entry even for the same destination. Discard state
    with its entry. Only explicitly routed values belong in shared links.
46. **Release inactive pages and reauthorize on return.** Leaving a page
    releases its query demand. History stores no authoritative query
    results or permissions. On return, restore presentation state against
    current authorized data, respecting any explicit revision pin. Remove
    inaccessible state and prevent stale content from flashing on screen.

## Applications, packs and execution placement

47. **Build Workloop as a CWP pack.** Use the same entities, views,
    policies, mutations and capabilities available to other pack authors.
    Workloop can compose reusable packs for conversations, teams and tasks.
48. **The client is a generic CWP browser.** An entrypoint tells it what
    to open. The pack supplies all branding, navigation, onboarding and
    application behavior. The browser controls credential handling, trusted
    consent prompts and recovery when the entrypoint is unavailable.
49. **An application is an entity people can open.** It identifies a root
    view and presentation configuration. Different applications can
    present the same graph data. A graph can author its own application
    using definitions from multiple packs.
50. **A pack is an entity people can distribute and reuse.** Each immutable
    published revision identifies its definitions and declared dependencies.
    Publisher attestations refer to that revision. The installation snapshot
    pins the resolved dependency revisions (decision 95). A pack can supply
    several applications or have no user interface at all.
51. **Installation and activation are separate.** Installing a pack makes
    definitions available. The graph decides what can run and grants
    access separately. A visitor can open an application whose hosting
    graph already has its dependencies without installing anything locally.
52. **Anonymous access is an ordinary graph context.** A root view can
    present a public experience or offer sign-in. Authentication changes
    the session's identity and effective permissions. Reevaluate access
    when that context changes. The pack chooses when to request sign-in.
53. **Separate publication, data residency and execution placement.**
    An application can compose authorized projections from personal and
    organizational graphs. Each source retains authority over its data.
    A local graph with the pack, dependencies and a local model available
    can run offline. Publishing the application confers no access to data
    held by people using it.
54. **Make packs and applications auditable by default.** Expose definitions,
    dependencies, executable logic, requested capabilities and disclosure
    requirements for inspection. Keep proprietary data and implementation
    details on a separate graph behind an authorized capability. Describe
    what crosses that boundary and what the caller can expect in return.
55. **External communication requires an explicit grant.** Deny network
    access by default for pack execution. Route graph-to-graph calls,
    remote inference and telemetry through granted capabilities. Check
    whether the source permits disclosure to the recipient for that use.
56. **The graph resolves execution placement and provider selection.**
    Applications declare functional requirements. Apply the graph's
    intent resolution policies and every source's hard constraints before
    ranking eligible providers, as in decisions 11–12. If a local-only
    summarizer loses its model, report the unmet requirement or escalate.
    Never send the conversation to a remote model on that basis.

## Application permissions and earned autonomy

57. **The personal graph hosts authenticated applications by default.**
    Its placement policies determine where work runs. The publishing
    graph can provide the anonymous entrypoint. Signing in preserves
    each participating graph's authority over its own data.
58. **Graphs set their own update policies.** A graph can pin a revision,
    require review or automatically accept compatible updates from trusted
    publishers. Validate migrations before switching. An update that
    requests more authority still needs a separate grant for that scope.
59. **Request granular capabilities.** An application can present its
    requirements together or ask as features need them. Let the reader
    inspect, narrow and revoke grants through a trusted interface. For
    example, allow a calendar availability check for seven days without
    revealing event details. Unrelated features can continue after denial.
60. **Allow dynamic requests under graph policy.** A coworker can discover
    a new capability while pursuing an active intent. Identify the
    requester, explain the purpose and route the request through the
    trusted authorization process. A graph can prohibit dynamic requests.
61. **Grant authority to identities.** Constrain use by application,
    intent, execution context, resources, duration and delegation rights.
    A scheduling coworker's calendar grant gives other coworkers in the
    same application no access. The issuer can explicitly permit use
    across applications.
62. **Delegate authorization as work.** A requesting coworker declares
    its intent. An authorization coworker can handle routine decisions,
    negotiate narrower access and issue grants within its own delegated
    authority. Escalate decisions outside that authority. A human prompt
    is one way to resolve an escalation.
63. **Give personal graphs a default authorization coworker.** Start with
    deterministic RBel policies. Let the responsible identity configure
    or replace the coworker and delegate particular kinds of decisions.
64. **Grade authorization decisions against outcomes.** Use previous
    decisions and feedback to evaluate scope, utility, interruptions and
    privacy. Replay proposed policies against past cases to surface likely
    mistakes. Repeated approval alone creates no standing authority.
65. **Grants can depend on independent grading.** The issuer specifies
    performance conditions, who evaluates them independently of the
    recipient and how failures narrow, suspend or revoke authority.
    Specify what happens to work already underway using decision 20.
66. **Authorize progression in advance.** An optional RBel policy defines
    the maximum scope and the evidence required to advance or step back.
    A recruiting coworker might progress from drafting to supervised
    sending and then autonomous outreach within approved limits. Graders
    establish eligibility. Only the issuer's policy authorizes a change.
    Delegating outreach requires its own authorization. Progression cannot
    override revocation, expiry or a drain. Each issuer chooses the stages.

## Intent lineage and revalidation

67. **Requalify through intent revalidation.** An intent can identify
    changes to a model, instructions, tools or workflow that require
    fresh evidence. A grant can depend on the intent's current satisfaction
    and specify which operations require supervision during revalidation.
68. **Scope grants to intents by default.** Record the purpose a grant
    serves. Define what happens when that intent is satisfied, abandoned
    or superseded. Standing work can use standing intents. General-purpose
    authority requires an explicit choice.
69. **Use strategic precision and tactical ambiguity.** Specify the outcome,
    purpose, constraints, evidence and escalation conditions precisely.
    Leave coworkers room to choose tools, collaborators and sequencing
    wherever those choices remain within their authority.
70. **Coworkers may create subordinate intents.** Explain how each child
    serves a parent and what evidence would demonstrate its contribution.
    Coworkers can revise or abandon tactics within inherited constraints
    and delegated authority.
71. **Intent contributions form a directed acyclic graph.** A testing
    harness can serve onboarding and release confidence simultaneously.
    Record each contribution separately from authorization and resource
    commitments. Adding a parent never pools grants or budgets implicitly.
72. **Support authorized discovery and collaboration.** Coworkers should
    be able to find related work and offer contributions where visibility
    policies allow. Defer the discovery and negotiation mechanisms.

## First conversation and inference sponsorship

73. **Open Workloop directly into a personal conversation.** Let the
    reader start typing immediately. Loading teams, installing optional
    integrations and setting up a workspace must not block the composer.
74. **Let people start anonymously and keep their work.** A visitor can
    talk to a personal coworker before enrollment. Let them claim the
    provisional graph and preserve the same conversation when they
    establish persistent control.
75. **Model free inference as a sponsored capability grant.** Workloop
    is the initial sponsor. Enforce individual limits, aggregate spending
    limits and eligibility checks. Reserve budget before execution.
    Sponsors choose allowances and abuse controls. Sponsorship alone
    confers no right to read the participant's graph.
76. **Keep Workloop useful without inference.** If no eligible provider
    or funding remains, explain the limitation without calling a model.
    Preserve work and keep messaging, graph browsing, task management and
    deterministic workflows available. Offer authorized alternatives
    without silently changing who pays or where data goes.

## Conversations, approvals and attention

77. **Conversations are an inference-independent CWP pack.** Sending a
    message commits a graph mutation. Schedule any responses separately.
    A sender can see that a message was saved even if no coworker replies.
78. **Standing intents guide participation.** A new message can activate
    work. A personal coworker might answer each message while a coworker
    in a group waits for a mention. Participation requires authority to
    read the relevant messages and perform the resulting actions.
79. **Mentions support scoped delegation.** A participant can address a
    request to a coworker outside the conversation. By default, share only
    the request, subject to disclosure permissions. Additional context
    and ongoing membership require separate authorization.
80. **Conversations and intents persist independently.** Link them through
    explicit many-to-many relationships. One conversation can establish
    several objectives. Several conversations can contribute evidence to
    one objective. Archiving a conversation leaves its intents intact.
81. **Coworkers can recognize work in ordinary conversation.** Consider
    clarity and delegated authority when deciding whether to keep a remark
    as context, propose an intent or establish one. Creating an intent
    confers no additional authority to execute it.
82. **Messages can embed interactive CWP views.** Render an intent card,
    document or dashboard through the same authorization, composition
    and demand mechanisms as a standalone view. Each reader sees only
    the information and actions available to them.
83. **Workflows choose live or pinned embeds.** Progress and dashboards
    usually follow the latest revision. Proposals, approvals and evidence
    usually pin a revision. Apply current access policy to both forms.
84. **Preserve the basis of a decision.** For evidence-bearing interactions,
    record the data, view and relevant dependency revisions alongside
    the actor, authorization context and receipt. Historical presentation
    definitions help explain what was shown without guaranteeing identical
    pixels or granting continued access.
85. **Approval requests are entities.** Give each request a lifecycle,
    policies, views and mutations. Humans and authorized coworkers can
    resolve the same request across surfaces. Bind any resulting grant
    to the approved operation. Revalidate material changes such as a
    different recipient or attachment before proceeding.
86. **Derive the attention inbox from actionable entities.** Combine
    authorized items across graphs, including approvals, questions and
    escalations. Unread activity alone does not require action. Opening
    an approval leaves it actionable. Resolving it in a conversation
    removes it from the inbox. A personal coworker can prioritize, group
    or resolve items within its authority.

## Attention, delivery and evidence

87. **Interruption policies are escalation conditions on intents.** A
    personal coworker can manage the reader's attention under their
    direction. An originating coworker can explain urgency, deadlines
    and consequences. The receiving coworker can resolve the issue within
    its authority, group it into a briefing, defer it or escalate it.
    Escalation can go to another coworker before it reaches a human.
88. **Notifications are capability invocations.** Resolve the desired
    outcome through an authorized channel. Apply the usual grants,
    disclosure limits, costs and receipt requirements to desktop alerts,
    email, texts and calls. Switching channels requires authority for
    the new channel and the information it would disclose.
89. **Intent graders evaluate delivery and acknowledgment.** The intent
    defines what counts as success. Graders evaluate the available
    evidence against that requirement. A delivery receipt alone cannot
    establish that a person read, understood or approved a request.

Consider three messages about the same incident. The required evidence
depends on the outcome the sender asked for.

| Requested outcome | Evidence a grader could accept |
| --- | --- |
| Inform Randall that the deployment finished | A delivery receipt from the authorized destination |
| Get Randall to acknowledge the incident report within five minutes | An acknowledgment attributable to Randall for that report within the deadline |
| Obtain approval before proceeding | An authorized decision on the pinned proposal and the grant needed to proceed |

If the evidence falls short, the intent remains unsatisfied. Follow its
retry and escalation conditions within the existing grants.

## Pack identity and publication

90. **Packs own their application vocabulary.** A pack can define
    `~conversation`, `~message` or `~grade` using ordinary CWP entities.
    CWR enforces the declared policies and keeps legacy runtime records
    distinct, even when a pack uses the same names.
91. **Separate reusable definitions from team configuration.** The
    `~workloop` pack supplies conversation types, operations and views.
    `~teamworkloop` owns the organization, participant identities and
    explicit grants for the shared graph.
92. **Names resolve within a pack.** Declare dependency bindings in the
    pack document. A developer can override a binding in the workspace
    to try a local checkout without editing the published declaration.
93. **Identity survives edits and renames.** Commit the generated UUIDv7
    mappings in `identities.generated.rbel.md` alongside the pack. When
    renaming a binding, carry its existing UUID forward.
94. **Published revisions are content-addressed.** In `cwp://uuidv7@hash`,
    the UUID identifies the entity and the hash pins a revision. Publish
    content as a Merkle DAG. Editing one block changes its hash and the
    hashes of its ancestors. Unchanged branches retain their hashes.
95. **An installation has its own snapshot.** The snapshot records which
    immutable revisions satisfy the pack bindings. Upgrading `~workloop`
    changes the installation hash while the unchanged `~teamworkloop`
    pack retains its revision.

## Capabilities in composed views

96. **Capabilities reference operations.** Derive inputs and outputs from
    the referenced query or mutation. A grant specifies who may invoke
    the capability and within what scope.
97. **Queries exist independently of views.** A query bounds the fields
    and relationships a consumer can request. i2 derives each view's
    selection within that boundary. A compact transcript can request
    only message text even when the query also exposes authors.
98. **Views declare their read capabilities.** The root view names the
    capability it needs. i2 resolves the reference and includes it in the
    plan so the caller can execute the view without choosing a capability.
99. **Nested views inherit the current query context.** A child that
    declares a capability starts a separately authorized read. The
    conversation uses `~read-messages`. Its author card can request
    `~read-profile` without the conversation declaring that dependency.
100. **Enforce each read independently.** When profile access is revoked,
     an open conversation drops the author's name and picture and shows
     a fallback. Messages the viewer can still read remain in order, and
     new authorized messages continue to arrive.

## Graph boundaries

101. **Queries and entity relationships stay within one graph.** To obtain
     a profile from another graph, invoke the author's coworker under an
     explicit grant. Store only the fields permitted for local use under
     the exposure or publication terms in decisions 8a and 8b. Local
     readers still need permission to read that profile.
102. **Rendering never initiates external operations.** Opening a view,
     refreshing it or processing a live update reads the local graph.
     If the picture is missing, show a fallback. Even an image URL must
     not cause the renderer to contact the author's graph or another
     provider. A separate authorized operation can bring the picture
     into the graph.

## Examples to keep testing

- **Motherboard.** Authenticate the Sendblue sender, read authorized Gmail
  and GroupMe sources, verify what may be shared with that parent, and reply
  in the originating conversation. Check that a restart cannot duplicate a send.
- **Metal.** A Hiring Coordinator can interview department leads privately
  and disclose an approved recommendation in Slack. Require a separate
  grant for external outreach. Reject stale approvals after the message changes.

## Next review

The [first Workloop conversation](workloop-first-conversation.md) is a
proposed acceptance test for the rebuild. Its scope is open for review.

[Open questions and proposed answers](design-review-agenda.md) are separate
from this record. Move an answer here only after agreement.
