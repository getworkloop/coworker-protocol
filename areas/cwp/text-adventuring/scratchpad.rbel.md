# Text Adventuring scratchpad

## REPL examples

Use one REPL for the first iteration, showing both @you's and the person-backed @gm's interactions there.

- TODO: If scope becomes a problem, explore using `bind` to define multiple REPL sessions for the examples. Separate REPL sessions are deferred until needed.

## REPL interface decisions

Use `pocket-monster/@you/…` and `pocket-monster/@gm/…` for participant-specific bindings, including sessions, integrations, grants, and working values. Keep shared adventure bindings directly under `pocket-monster/`, including `pocket-monster/instance` and conversation refs. Reusable pack definitions remain under `text-adventuring/`. These prefixes are conveniences for ordinary symbols; they establish no ownership, access policy, or authority.

Use explicit participant-bound session arguments for operations after opening a session. One REPL can hold `pocket-monster/@you/session` and `pocket-monster/@gm/session`; this does not require separate REPL processes.

The proposed low-level invocation shape is session, target resource ref, action name, inputs, and an optional execution integration ref. An invocation returns its ref without waiting for completion. A separate wait operation returns the outcome ref. Use one resource-read operation, with session and ref, for scenarios, messages, invocations, and outcomes. Listing conversation messages or pending invocations returns refs to read individually.

The person @gm fulfills a response invocation by submitting a proposal using its session and the invocation ref. The reply-only opening proposal supplies reply content; later turns can also supply game-state edits and version preconditions. The runtime derives the conversation and source-message link, checks the proposal, and commits the @gm-authored reply with the completing outcome. @you reads the conversation for the reply and the invocation separately for its completion. See the gameplay decisions below for rejected proposals and intermediate outcomes.

Use `cwp/` for the proposed REPL operation names, following the [RBel implementation plan](../../rbel/implementation-plan.md). These names and signatures are design sketches, not implemented functions. The earlier message-posting helper returned only a message ref; the current plain-send decision below returns a receipt containing the message ref, posting invocation ref, and committed checkpoint. Underlying actions and collection contracts still need definitions; older pending examples do not establish final API signatures.

Execution integration selection happens per invocation. Omission uses the coworker's default routing; an explicit integration selection is a preference unless marked required. A required integration must be honored or the request rejected. Retain the requested selection, preference/requirement, resolved integration, and settings with the invocation. The @gm defaults to person execution; the walkthrough can require the software and AI integrations for their respective demonstration turns. Execution adapters remain distinct from communication adapters that handle message delivery.

## RBel continuations and external waiting

Randall raised how asynchronous CWP work should connect to RBel execution. The Bel source contains `ccc` for capturing callable continuations, plus `thread` and evaluator scheduling. Those language mechanisms do not establish how the host suspends a computation awaiting an external event and resumes it when an outcome arrives. End-to-end host integration remains to be designed and verified; `cwp/await-outcome` in pending examples is a proposed API, not evidence of implemented waiting.

Keep these questions open rather than choosing async/await, futures, generators, or observables now:

- How does a waiting RBel computation yield control to the host, and how does an external event resume it?
- How do other language threads and REPL input continue while one computation waits?
- How do wakeups, timeout, and cancellation interact with the existing invocation and outcome lifecycle?

For the person-backed walkthrough, the proposed simple path is to start work and return its invocation ref, perform @gm's work through its session, then inspect the outcome. Avoid blocking the single REPL before the person can supply the reply. This is a walkthrough proposal, not a replacement for the previously described next-outcome and final-outcome waiting contracts. Resolve the host execution model before making those waits executable.

## Inbox notifications, mentions, and direct requests

The inbox belongs to the participant, not an individual integration. @gm retains one inbox across its person, software, and AI integrations. Integrations access that inbox through authorized participant-bound sessions. A direct action request has one handling integration at a time; the runtime records the selected executor. Notification delivery and triage are separate from responsibility for executing that request. Exact coordination mechanics remain to be defined.

Distinguish the integration requested by the caller, the integration delivering the notification or request, and the integration actually selected to execute it. They need not all be the same. An integration preference permits routing to another authorized, capable executor; a requirement must be honored or the request rejected. The runtime validates and records the actual selection. This replaces the earlier assumption that any explicit integration ref necessarily fixes the executor. Selection finishes before execution starts. Changing integrations after execution starts is modeled as self-redirection, not transfer of the active invocation. Selection must preserve coworker identity and does not widen authority.

Routing behavior is configurable per coworker. It may use a fixed default, deterministic routing rules, or another participant for triage and selection. The runtime enforces caller requirements, applicable authority, and execution support and records the actual executor without imposing one routing strategy on every coworker. The configuration and routing-operation contracts remain to be defined; there is no separate mid-invocation handoff mechanism.

The shared delivery interface is placing an item in the participant's inbox under applicable policies. The adapter decides whether to discover items by polling or notification and how to decide what merits a response. The runtime does not prescribe the triage strategy. A person can choose manually; an AI coworker can use another coworker or participant to run a quick model for triage. Such helper work remains subject to applicable authority and disclosure policies; inbox delivery itself supplies neither permission to share message contents nor permission to initiate further work.

Inbox items reference the underlying message or request rather than duplicating its contents. They carry delivery metadata, the reason for arrival, and the source version or checkpoint that triggered delivery. Recipients can inspect that triggering state and explicitly request newer state. The adapter reads the referenced resource under its applicable access policies; possession of the inbox item does not itself grant access to the source, including its historical versions. Exact field names remain to be defined.

Reading or fetching inbox items does not consume them or change their pending state. They remain pending until the adapter explicitly acknowledges or dismisses them through an authorized operation. Inbox acknowledgement and dismissal are separate from completing any underlying action request; fetching an item is not proof that it was handled.

A coworker’s inbox can contain three distinct reasons to pay attention:

- **Subscription:** “This happened.” Joining the adventure conversation subscribes @gm to new-message notifications by default. @gm receives the messages and decides whether to react.
- **Mention:** “Someone thinks you should look at this.” A tag draws attention without specifying an action to perform.
- **Direct request:** “Please perform this action.” It identifies particular work and has an invocation lifecycle, separate from notification delivery.

One message may produce all three. The inbox may group them around that message while preserving each notification or request’s identity and the reasons it arrived. Grouping must not dispatch the same requested work multiple times.

Subscription and mention notifications supply context, not new authority. A coworker can choose to initiate work using applicable grants. Direct requests also require applicable authority; receiving a request does not grant permission by itself.

For the person-backed @gm, replying sends a related message; replying to a direct response request can fulfill that invocation through the authorized fulfillment operation. Acknowledging records receipt without a reply, and ignoring removes the item from the recipient’s queue. Acknowledging or dismissing a notification does not fulfill a linked response request or delete the source message. The exact acknowledgement audience and treatment of declined or ignored direct requests remain to be defined.

## Participants, coworkers, and authority

Naming decision: Use “participant” for a resource that accepts action requests, replacing the working term “actor.” A coworker is a participant that can dispatch new independent work. No additional name is needed for the general type; say “non-coworker participant” when that distinction matters.

Working distinction from the collection and action discussion:

- A resource is addressable. A participant is a resource that can receive action requests and perform its exposed actions. A conversation can be a participant: it receives requests to store or list messages.
- A coworker is a participant that can also initiate work by requesting actions from other participants. The @gm can receive a response request and initiate a roll request to Roller.
- Participants can change state and return results; “reactive” describes them better than “passive.” A non-coworker participant performs operations within existing work using applicable passed-through authority; a coworker can contribute authority it already holds when dispatching new independent work.

When a message arrives, the runtime can notify participants that there is something they might act on. The notification supplies context; it does not itself grant authority for further work. A coworker can decide to initiate a request using authority passed with the triggering request, its own applicable grants, or both.

A coworker can narrow the authority it delegates. What looks like expanding authority beyond the triggering request means contributing an existing grant, subject to that grant’s scope and delegation conditions. It does not mean creating authority merely because an event occurred.

For example, @you post “Let’s play” to the conversation. The conversation stores the message, and the runtime may notify the @gm. The @gm can then request a roll using an applicable grant it holds; the message notification alone does not authorize that roll. This notification path remains distinct from the walkthrough’s explicit invocation of the @gm.

New work should retain which authority came from the triggering request and which the coworker contributed, along with the link to the triggering work. The exact representation and the detailed admission and authority records remain to be worked out; the participant/coworker distinction is now stated in the CWP definitions.

## Coworker identity and GM roles

Use **@gm** for the named coworker in this example, just as **@you** names the player. **GM**, or **Adventure GM**, denotes a role rather than an identity. @gm can retain its identity across person, software, and AI execution integrations.

A role can group action contracts, capabilities, or both. Declaring or implementing a role does not itself grant authority. Granting a role authorizes its included capabilities within a scope; listing action contracts in the role does not independently grant permission to invoke those actions. Delegation authority remains separate.

For example, @you can grant Bob the Adventure GM role for this adventure for one hour. Bob participates and authors replies as Bob; the grant does not make Bob assume @gm’s identity. Holding the role and being authorized to act on behalf of another identity are different arrangements.

Work can name a specific coworker or request an eligible holder of the GM role within this adventure. Role-addressed requests should retain the actual selected coworker in their execution records. Selecting one eligible GM versus explicitly requesting fanout, and the selection mechanism itself, remain to be specified.

## Graph ownership and grants

Use **@you** as the player’s name throughout the docs. @you owns the adventure’s graph instance and can delineate authority for its participants and coworkers. Graph ownership remains distinct from the current viewer and participant-bound session.

Graph creation records two distinct things:

- Creator: the authenticated participant that created the graph, retained as a fact about its origin.
- Initial administration grant: who may administer the graph and issue grants within it. Creation defaults to the authenticated creator, or an explicitly named administrator when the creator is authorized to establish that arrangement. Administration authority can later be delegated or revoked without changing the creator record.

For the adventure, @you is both creator and initial administrator. @you can issue scoped grants for resources within the instance. Owning a graph does not by itself establish authority over an external provider, account, or resource; that requires authority from its owner.

A policy defines when a capability may be exercised. Distinguish two kinds of policy grant:

- **Policy invocation grant:** permits its recipient to exercise specified capabilities under the policy within a scope. Any action requiring those capabilities may use the grant when its parameters and effects satisfy the limits.
- **Policy delegation grant:** permits its recipient to issue grants for a specified policy within defined limits.

Neither implies the other. A coworker may perform an action without being allowed to grant it to someone else. An administrator may be authorized to grant an action without being permitted to perform that action themselves. Grant creation is justified by the grantor’s delegation authority, not merely by an invocation grant they hold.

A policy delegation grant must specify which kinds of grants its recipient may issue: invocation grants, further delegation grants, or both. There is no implicit onward delegation. Issued grants must remain within the capabilities, parameter bounds, resources, recipients, and other limits the grantor is authorized to grant. Contributing an invocation grant to a request for work is distinct from issuing a new grant to another recipient.

For example, the @gm may receive an invocation grant to request rolls from Roller without receiving a delegation grant to give that permission to another coworker.

Still to define: the concrete creation and grant contracts; how the runtime establishes initial administration authority; scope and delegation validation; duration, revocation, and the effect of revoking a grant on grants derived from it; and how an invocation records passed-through versus contributed authority.

## Capability parameters and execution support

Grant capability permissions rather than permissions tied to individual action names. Each capability declares its parameter schema. Each action declares the capabilities it requires and how its inputs and effects map to those parameters. The runtime checks the resolved parameters and effects against applicable policies and grants. Adding an action does not create additional authority.

For example, Bob can receive permission to create messages as Bob in this adventure’s conversation for one hour. Different actions can exercise that permission, but none can use it to write as @you or target another conversation. The runtime establishes trusted facts such as acting identity and current time; caller-supplied fields cannot override them.

Authority and execution support are separate checks. A role is a convenient container for actions, capabilities, or both; a grant supplies authority for its capabilities, while the selected execution integration must actually support the requested action. Granting computer-use permission does not supply computer access or the means to operate it. Check support per integration rather than assuming it from whether the coworker is a person, AI, or deterministic software.

For the adventure, instance creation should give @gm invocation grants to read its scenario and conversation, reply to player messages, and request rolls from Roller, without delegation grants. @you retains administration authority. The exact schemas, action mappings, and enforcement mechanisms remain to be defined.

## Signed session identity

The desired authentication model is a signed, scoped, time-limited delegation from a person’s identity key to a session key. Bob could use a YubiKey or Secure Enclave-backed key to authorize the session to act as him. The session then signs requests and grants, preserving provenance back to Bob without requiring the identity key for each operation. Hardware integration and the exact signing format remain future work.

Keep two checks distinct:

- Identity delegation: may this session act as Bob within the stated scope and lifetime?
- Capability authority: may Bob, acting through this session within its limits, exercise or delegate the requested capability?

Session-issued grants require both valid identity delegation and sufficient capability delegation authority. A valid signature establishes provenance; it does not create authority. The first REPL demo can model this chain explicitly without implementing hardware-backed signing.

Session expiry, grant expiry, and revocation are distinct. Retain the difference between a grant being validly signed when issued and its being usable for an operation now. Completed work remains recorded.

Whether a grant must remain dependent on its issuing session after issuance remains unresolved. Do not assume session expiry retroactively invalidates every signed grant. The lifetime model below distinguishes issued authority from permission to issue replacements.

## Grant lifetimes and renewal

For this version, rely on stop TTL and kill TTL to bound grant use. Defer early revocation, authority-version or invalid-before checks, and revocation propagation. These are future design options, not checks required by this implementation. Issued grants remain usable within their scope and TTL limits; withdrawing renewal does not invalidate them early.

- **Stop TTL:** after this deadline, the grant cannot admit new independent coworker work. Work already admitted can continue using host participants within the grant’s scope until kill TTL.
- **Kill TTL:** after this deadline, the grant authorizes no further actions, including host participant operations. The runtime enforces the limit itself; it does not need an expired grant to authorize enforcement. Completed effects remain recorded and are not undone.

Coworkers define independent-work boundaries. Roller is a coworker in this example: @gm cannot start a new Roller invocation under the grant after stop TTL. Host software serves as a non-coworker participant, so an authorized Stop operation or storing a reply for existing work can still occur before kill TTL. This replaces the earlier proposal to treat every child invocation as new independent work.

Stop TTL must not be later than kill TTL. Delegated grants may narrow scope and shorten lifetimes, never expand them. Their effective stop and kill deadlines cannot exceed those allowed by the authorizing delegation grant; issuing a child grant does not restart its parent’s clock.

Renewal issues a new grant under currently valid issuance authority rather than extending an old grant. Withdrawing permission to issue replacements does not by itself invalidate an already-issued grant. Short lifetimes bound outstanding authority at the cost of more frequent renewal and dependence on issuer availability.

Defer advisory “renew by” check-ins and best-effort early-stop signals. If added later, silence would allow continued use only within existing deadlines, not imply renewal. Immediate revocation would need an explicit mechanism; neither “stop now” nor “kill now” has been adopted as a revocation contract.

Requests retain explicit grant refs, validated against the authenticated session and required capability parameters. Preserve the original refs for each invocation. Continuing under replacement authority must be explicitly recorded, not silently substituted. The continuation protocol remains to be defined.

The first walkthrough uses grants long enough to complete the example and does not demonstrate renewal. Instance creation establishes the scenario, conversation, and initial grants together, ready for inspection and use by the transcript.

## Attribution without impersonation

The authenticated participant is fixed for an invocation and cannot be replaced through action inputs. Message authorship derives from authenticated identity. Bob holding the GM role still authors as Bob. Bob’s authorized session acts as Bob with session and delegation provenance retained. If Alice acts for Bob, retain Alice as the acting identity and record the representation explicitly; do not pretend Bob performed Alice’s action.

## Pack variables and secrets

The pack declares typed variables, descriptions, and optional defaults. It also declares secret requirements, which may have default refs to protected resources. Each instance supplies its own variable values and secret bindings; binding or resolving a secret ref does not grant use or disclosure authority.

Configuration rules for the first implementation:

- Declarations are required unless they have defaults or are explicitly optional.
- Supplied values override defaults. Unknown names and missing required configuration fail validation during instance creation.
- Variable values and secret bindings stay fixed for the instance’s lifetime initially. A fixed secret ref does not freeze its underlying value; it can resolve to a rotated credential according to the resource’s semantics.
- Record resolved variable values and secret refs, never secret values, in inspectable instance configuration. Reading configuration remains subject to authority.
- Validate required secret bindings during assembly without disclosing their values. Check authority to use or disclose a secret when an operation actually needs it. Configuration readiness does not guarantee provider access.
- The AI integration uses a bound credential through the runtime for an authorized provider request without putting the credential value in @gm’s prompt or conversation. Permission to use a credential and permission to disclose it remain distinct.
- Denied secret use records a denial for that invocation. The instance remains available for person and software turns; do not silently switch execution integrations.

The pack declares a scenario variable; each graph instance supplies its scenario-specific value during assembly. For Pocket Monsters, this value describes the desired Pokémon-inspired game, rather than generic instructions for acting as a game master. The scenario text stays in the instance file; the pack declares the reusable configuration slot. The exact binding and how it is exposed through the scenario resource remain design work. These configuration rules do not introduce shared scenario-setup code.

## Collections and capabilities

The Text Adventuring pack defines a collection named `conversations`, its conversation item contract, and its supported actions, including `create--conversation`. Instance assembly creates an instance-local collection from that definition and exports its ref as `pocket-monster/conversations-ref`. The Pocket Monsters play walkthrough invokes creation on that collection after opening the sessions and keeps the returned individual `pocket-monster/conversation-ref`. The instance prepares the scenario and game state; it does not precreate the play conversation. The new conversation includes @you and @gm as participants. Collection definitions, assembly, and action schemas remain pending implementation.

A collection is a CWP node that groups individually addressable item nodes. Name its item contract and how membership is established. A collection of conversations and a conversation containing messages are different collections with different item types.

Keep a collection’s declaration, membership, and owning operations distinct. The pack declares reusable structure; each graph instance has its own resources and state. Only the owning operations change authoritative membership. A view or list presents that membership without creating another writer. Membership and action discovery do not themselves grant read or execution authority.

CRUD and list operations are optional capabilities, explicitly declared rather than automatically inherited. Keep these meanings separate:

- Capability: a named kind of work, such as creating a message, with a parameter schema. Resources declare which capabilities they support; grants authorize their exercise.
- Action contract: the operation’s inputs, results, and declared effects.
- Grant: permission to exercise a capability within specified parameter bounds and conditions, independent of the name of the action used.

Collections can also expose domain-specific actions. Creating or listing items targets their collection; reading, updating, or deleting an existing item can target its own ref. Collection-level actions also manage collections themselves. Removing a view or collection exposure does not by itself delete the underlying records.

## Action targets and execution

`cwp/invoke` can target an actionable resource, including a conversation or coworker. Keep the target distinct from the handler: creating a message targets a conversation and is handled by its owning runtime operation; asking the @gm to respond targets the @gm and uses its selected execution integration. Both use action contracts, authority checks, and recorded invocation outcomes.

A game failure can be a successful action result: the @gm can successfully report that an attempt to befriend a creature failed. Execution status and the game’s result answer different questions.

Recording a message does not itself dispatch a @gm response. Repeated delivery of the same request should refer to its existing status and result; an explicit new attempt is separate work and can link to the original invocation.

Deferred convenience: `cwp/post-message` could invoke the conversation’s create-item action, wait for completion, and return the created message ref. Define the underlying action contracts and show their invocations and outcomes directly before introducing helpers.

## Action requests as the primitive

Explore making the action request the underlying protocol primitive, with messages as a conversational form or sugar over it. This goes beyond implementing a separate message-creation operation through actions: the message itself could be a presentation of the request.

For example, “Let’s play” could appear as a message while its underlying request targets an action on the conversation. The action contract declares whether it records content, notifies participants, or requests a response, including any further actions and their effects. The message’s text alone does not grant authority or determine dispatch.

Keep the request distinct from its execution. A request can be visible before work is accepted and remain available after completion. Presenting it as a message does not mean it is merely an invocation that has not happened yet.

Test the model with an informational message: “record this in the conversation” should be expressible as an action request without asking any coworker to respond. Recording content and requesting a @gm response remain distinct effects, even if a declared action composes them.

The exact relationship between request identity, message identity, conversation membership, and invocation records remains to be defined. This is a design direction to explore, not an implemented contract.

## Declare effects before execution

Callers need to know what an action can cause before requesting it, including cascades of further actions. Inputs and output schemas alone do not describe those consequences. The contract should distinguish:

- Guaranteed effects: what successful completion creates or changes.
- Conditional effects: what may happen and under which declared conditions.
- Further work: which actions may be initiated and the bounds of their effects, including downstream cascades.

For example, an adventure-creation operation should declare that it creates an instance, a scenario resource, and a conversation with participants. An AI @gm response may request a roll. Leave tactical choices open within the declared effects and applicable authority. Declaring an effect does not grant permission to perform it.

A UI can display predictable changes optimistically as pending, then reconcile them with the actual result. Conditional effects must remain conditional: a possible roll is not a completed roll. The declaration format and how the runtime checks effects against it remain open design work.

## Gameplay API decisions

These decisions describe the intended API, not implemented behavior. Where the older pending transcripts below differ, update those sketches to follow these decisions. Exact function names and record schemas remain to be defined.

### Prepared instance and acting sessions

The instance file loads the pack and runtime and supplies the configured adventure, including its scenario, initial grants, and instance-local conversation collection. The invocation walkthrough uses that environment to play rather than assembling the adventure again.

Loading the prepared instance makes the runtime, instance ref, `pocket-monster/conversations-ref`, @you and @gm refs, and scenario/game-state refs available. The playing transcript opens participant-bound sessions and then creates the play conversation. These resource refs identify the prepared adventure; they do not themselves grant authority. The remaining export names and session-opening signatures still need definitions.

For the first demo, use simple host-bound sessions. The host establishes the participant/integration binding, and operations derive identity from that session while still checking applicable authority. The signed challenge/delegation flow in older pending sketches is deferred, along with production authentication. This is a demo session choice, not a protocol-wide authentication requirement.

Opening a session explicitly names both the participant and integration. The host validates that binding and the authority to establish the session; naming those refs alone does not authenticate the caller or grant authority. Exact session-opening signatures and authentication mechanics remain to be defined.

Use explicit participant-bound session arguments throughout. The runtime derives acting identity from the session. @gm keeps the same identity and response action contract across person, software, and AI execution integrations. Select the integration per request, with person as the default. Each integration receives the shared scenario and conversation through the triggering player message; private execution state stays separate.

### Sending and completing a turn

Use `cwp/request-invocation` to request an ordinary action invocation instead of a separate `cwp/submit-proposal` operation. For the opening reply, the proposed `reply_to--message` action targets the conversation and names the response invocation it fulfills. Request admission returns the new reply-action invocation ref, not an immediate successful completion. Inspect its outcome separately; pending reads do not redispatch the work.

The reply-action contract validates the executor's authority to fulfill the named response, derives trusted authorship and the source-message link, and checks edits and resource-version preconditions. Successful execution atomically stores the reply and permitted edits, completes the original response, and records the reply action's successful outcome. The reply action and original response have distinct invocation and outcome refs. A rejected reply action records its own outcome and leaves the original response pending with none of the requested edits applied. Request-ID deduplication prevents repeated effects; a corrected request uses a new ID. Earlier proposal/submission descriptions below retain the intended validation and atomicity rules, but do not establish a separate submission API. Exact action and request schemas remain pending design.

In the person-backed opening walkthrough, @you sends “Let's play” to the conversation. Then, using @gm's session, the person inspects @gm's inbox, reads the referenced message, and chooses to respond. This demonstrates inbox-driven participation rather than treating the player's send as an automatic request for a @gm reply.

Before submitting @gm's reply, the person explicitly reads the scenario and game-state resources through @gm's session. The walkthrough shows the context used to make the decision and the resource versions available for proposed edits and declared dependencies. Software and AI adapters can automate the same authorized reads.

The opening person-backed turn describes the prepared scene without editing game-state resources. It demonstrates messaging and response completion; protocol records still change normally. The later software-backed berry-and-creature turn introduces the first game-state edits alongside dice work and evidence links. This is the walkthrough's progression, not a restriction on what person-backed @gm integrations can do.

Send targets the conversation; a named recipient is optional. An unaddressed send completes when the message is stored, whether or not anyone replies. Participants may choose to respond, starting separate work linked to that message under applicable authority. Notification delivery does not itself grant authority or require a response.

When @gm chooses to respond voluntarily, it starts a response invocation linked to the source message before preparing the reply. This uses the same admission, authority checks, intermediate outcomes, and completion model as directly requested work. Inbox notification alone does not create that response invocation or grant authority for it.

Starting a voluntary response identifies the source message, with an optional inbox-item ref to acknowledge. This also supports responding to a message discovered outside the inbox. When an inbox ref is supplied, the runtime validates that it refers to that source and that the session may acknowledge it.

Starting response work can acknowledge the inbox item in the same commit that admits the new invocation. Validate authority for both effects before committing them together. Acknowledgement without starting a response remains a separate operation. This records taking responsibility for the work, not completing it or publishing a read receipt to other conversation participants.

Successful plain send returns the message ref, posting invocation ref, and committed checkpoint. The invocation ref identifies the operation that stored the message, not a promise of a participant's response. Exact field names remain to be defined.

This revises the earlier assumption that every gameplay send admits a @gm response request. The earlier combined post-and-request design committed both together or posted neither and returned message, response invocation, and admission checkpoint refs. That contract describes an explicitly combined operation, not ordinary unaddressed posting. Whether to expose that convenience alongside plain send remains to be settled.

The same send ID and request content return the original refs without posting another message or dispatching duplicate work. Delivery retries are distinct from new turns.

Person, software, and AI integrations use the same proposal mechanism and runtime checks. @gm submits reply content, game-state edits, and version preconditions, using its session and the invocation ref. The runtime constructs the message, trusted attribution, protocol links, and outcome records. It derives the conversation and source-message link from the request. It validates the proposal's authority, contracts, and preconditions before committing the batch.

A proposal explicitly requests either committing changes and keeping the invocation pending, or committing changes and completing it. Final successful completion groups the reply, state changes, and completing outcome. Intermediate commits may have non-final outcomes and need no final reply. A coworker can explicitly finish an invocation as failed without supplying a successful reply. Previously committed changes and child-work records remain intact.

Change submissions carry submission IDs. Repeating an ID with the same proposal returns its recorded result without applying changes again. A revised proposal gets a new ID, including revisions under the same pending invocation.

### Delivery privacy and canonical state

Participant notification and delivery handling can update the canonical graph without making those updates visible to every conversation participant. Sharing a conversation or reading its messages does not by itself entitle someone to know that another participant was notified, received a delivery, or saw a message. Resource visibility and notification audiences are governed by applicable privacy policies.

One canonical history does not imply that everyone can inspect every resource or receive every change notification. The visibility rules for delivery records, resource discovery, checkpoint metadata, and change feeds remain to be defined. In particular, a private delivery update must not automatically become a conversation-wide notification about that delivery.

### Policy declaration and application

Policies should normally be declared at the resource-definition level, including the privacy behavior of notification and delivery resources. Definition-level policies are constraints by default, with the definition explicitly identifying what may be overridden. Resource-specific policy application must preserve constraints that have not been made overridable. Proposed direction: applying new policies or changing policy application is itself governed by a capability, rather than being an unrestricted edit. The capability contract and precise override and composition rules remain to be defined. Recipient privacy should be expressed through these policies rather than a separate hardcoded delivery mechanism.

Distinguish what the protocol prescribes, what a host/adapter/runtime claims to enforce, and what has been verified for that implementation. Declaring a policy does not itself prevent an implementation from exposing data or bypassing a rule. Enforcement claims are implementation-specific. For this demo, specify and test the runtime's required behavior without claiming control over every host or adapter.

Policy changes require authority under the policies in effect before the change; a proposed policy cannot authorize its own application.

Access-control design rule: compare Google Cloud IAM, Cloudflare account IAM, AWS IAM, and Azure RBAC for each decision. Adopt behavior shared by all four; otherwise use the majority model. Where there is no majority, or the established model does not serve a concrete CWP requirement, identify the gap and make a deliberate exception. Missing documentation is not a vote, and similarly named products are not interchangeable: Cloudflare Access is useful related prior art, but is not a second vote or a substitute for Cloudflare account IAM.

Use z-index as an expression and visualization of constrained IAM precedence, not freely reorderable authorization semantics. Applicable explicit denials sit above grants; lack of a sufficient grant results in implicit denial. A grant, including an owner approval, cannot be moved above an applicable explicit denial. Permission boundaries constrain which grants can take effect without themselves granting access; a single winning rule does not replace that constraint check. This revises the earlier unrestricted highest-priority-first model while retaining its layered representation. Exact scope, boundary composition, and policy-attachment rules still need comparison before being specified. Earlier assumptions about definition-level constraints and owner-based policies must be reconciled with that comparison; an owner rule does not imply universal access.

Privacy and capability authorization may use the same policy evaluation model. Capabilities describe the work and its parameters; policies decide whether it is allowed under the applicable identity, grants, resource, and other facts. A separate privacy mechanism has not been established.

Proposed organization from Randall: resource reads and mutations can have distinct policy sets, including CRUD and collection-item operations. An action is associated with the policy sets for the capabilities it exercises. Specify how action inputs and effects select those capabilities, resources, and policy sets; the exact binding model and evaluation across multiple required capabilities remain open. This should retain the existing distinction between a capability and an action name, so a different action cannot bypass the policy governing the same capability.

### Shared game state and resource edits

Keep companions, inventory, location, and other game state in explicit instance resources. The conversation records what happened; all @gm integrations use the same authoritative game state. Resource shapes remain to be defined.

Initially support create, whole-resource replace, and delete. Replacements and deletions require expected resource versions; creation requires an explicit “must not exist” precondition. Patches within resources and field-level merging are deferred.

### Checkpoints and batching

Each instance has one checkpoint history accepted as canonical. This is a general rule, not a demo-only restriction. Branches may exist in a future design; branching and merging are outside the current scope.

A checkpoint identifies an immutable, consistent version of the whole instance, including pending work. Each committed change advances the canonical history and creates a checkpoint. Related updates can share a commit; reads create no new checkpoints.

Invocation admission and completion are the default batch boundaries. Intermediate commits are allowed when work needs to become visible before its parent completes. Child work can commit while its parent remains pending, and those committed records survive a later parent failure. Do not hold a transaction open while a person or AI works.

API results return checkpoint refs for their committed records. Completion returns its checkpoint with outcome and reply refs when applicable. Reads can select an exact checkpoint or explicitly request latest state. A latest read returns the exact canonical checkpoint it used, alongside resource data and version refs, so subsequent reads can gather a consistent view at that checkpoint.

### Conflicts and rejected proposals

Detect conflicts at whole-resource granularity. Coworkers explicitly declare additional resource-version dependencies; incidental reads do not automatically become dependencies. Alongside the mandatory write preconditions, these declarations identify the resources checked for a proposal. Unrelated resource changes need not invalidate it.

A conflicting submission applies none of its proposed batch. Return it as conflicted with the submitted change, affected resource refs, and expected and current versions. Retain conflict details and leave the original invocation pending for an explicit revised submission. Unrelated work continues. This is distinct from retrying a completed or failed invocation.

An invalid proposal also applies none of its proposed changes and leaves the invocation pending for correction. Rejecting a submission and ending an invocation are separate events.

Rejected proposals submitted by the invocation's authorized executor appear as non-final outcomes in its ordered history. This preserves conflicts, invalid proposals, and denied changes alongside later corrections without completing the invocation. Authority to submit for the invocation is distinct from authority to apply every proposed edit.

Outcomes are ordinary instance resources, governed by the same checkpoint model as other resources. Committing a rejection outcome and its rejection record creates a new canonical checkpoint. The rejected proposal's edits remain unapplied; recording their rejection is itself a committed resource change. The outcome carries that checkpoint ref.

API results distinguish conflicts, authority denials, and invalid proposals through structured statuses, so callers need not parse error text. The precise codes and detail schemas remain to be defined. An authority-denied proposal applies none of its proposed batch and leaves the invocation pending by default. The coworker can submit a narrower authorized proposal or explicitly report failure. Runtime-enforced expiry remains a separate boundary; rejection does not extend authority or lifetime.

@gm decides whether to use an existing roll or request another within its authority. The runtime does not prescribe that game decision. Committed child records remain inspectable without rerunning them.

### Outcomes and waiting

The “is responding” indicator is derived from audience-visible published activity and the response invocation's current lifecycle state. Show it only while the published activity is `responding` and that invocation remains pending. Successful completion, failure, or cancellation clears the indicator without a separate reset action. The earlier non-final progress outcome remains in the append-only history; ending the indicator does not erase it. A rejected reply-action invocation leaves the original response pending, so rejection alone does not clear its indicator. Inbox acknowledgement is private and does not itself publish responding activity. Readers must evaluate activity and lifecycle at a consistent checkpoint and under applicable visibility policies. RBel state spellings in the pending example are proposed representations, not implemented lifecycle APIs.

Reuse HTTP status codes generally. An invocation can produce multiple outcomes, each with an explicit completion indicator. Status code and completion are separate fields; callers do not infer lifecycle solely from the code.

Outcomes share an envelope identifying the invocation, status code, completion indicator, and checkpoint when applicable. The action contract defines the result body. Outcomes accompanying committed changes carry their checkpoint refs.

An invocation's outcomes form an ordered, append-only history. Progress outcomes remain inspectable after completion. Callers can request outcomes after the last one seen. A final outcome closes the history; no further outcomes are appended to that invocation.

Waiting supports both the next outcome after a caller-specified outcome and the final outcome. Either can time out without cancelling or failing the work. The caller can inspect or wait again without dispatching another invocation. A timeout reports the state observed rather than guaranteeing it will remain pending.

### Action redirection

Self-redirection can target the same coworker through a different execution integration. It uses the redirect model rather than transferring an active invocation: the original invocation completes with a redirect, and following it explicitly creates linked work subject to the caller's authority and integration requirements. Previously committed work remains recorded; redirection does not itself rerun or undo it.

A redirected invocation references the original request and relevant committed results. The new executor can read current state explicitly rather than treating an earlier checkpoint as current. These references preserve purpose and prior work without copying private adapter state or granting access to referenced resources. The new executor reads them under its own applicable authority. Exact continuation-input and reference schemas remain to be defined.

Initially, action redirection means the recipient is not performing the action and identifies where the caller can request it instead. The redirect completes the original invocation. Following it is explicit caller-initiated, linked work with fresh authority checks. It does not automatically reroute or repeat the original action.

A reference to an existing result and delegation to child work remain distinct. Exact redirect codes, parameter forwarding, and redirect chains are deferred.

### Next API draft: the complete opening turn

The next drafting task is pending RBel code and return-value examples for this sequence, using the configured instance rather than repeating adventure assembly:

1. @you sends an unaddressed “Let's play” message and receives the posting receipt.
2. @gm reads its participant-owned inbox without consuming items, then reads the referenced source message at its triggering version or checkpoint.
3. @gm chooses to start a response using the source message ref, optionally acknowledging the matching inbox item in the same admission commit.
4. @gm explicitly reads the scenario and game state and obtains their resource versions. These reads provide context; relevant dependencies are declared explicitly rather than every read becoming a precondition automatically.
5. @gm submits a reply-only proposal, and the runtime commits the reply and final outcome together. The scene was prepared during instance setup; this turn changes protocol records but not game-state resources.
6. @you reads the reply and completion records. Inspecting them again does not rerun the response or create another message. The next software turn extends this path with dice, state edits, and evidence links.

Keep these blocks pending until the required operations are implemented. Show proposed calls and returned data together so missing inputs, refs, or contracts are visible. Exact API names, signatures, and schemas are still design work, not decisions implied by this sequence. The later software and AI examples must retain the same @gm identity and response contract.

### Remaining API questions

- Exact names for the agreed instance exports and session-opening signatures, replacing the deferred signed-session sketches with simple host-bound sessions for the demo.
- Response-start receipt fields and duplicate protection, including coordination between integrations handling the same inbox item.
- How callers discover voluntary response work from the source message or conversation without exposing private delivery and triage records.
- Privacy defaults for notification and delivery resources, and how resource discovery, change feeds, and checkpoint metadata respect those policies.
- Whether to expose an explicitly combined post-and-response-request operation alongside plain send.
- Exact function signatures, schemas, HTTP code mappings, and action-specific outcome bodies.
- Representation of resource versions, absence preconditions, and collection membership dependencies.
- Submission/send ID scope and retention, and handling an ID reused with different content.
- Linking successive proposals and conflict records to their pending invocation.
- How pre-admission rejections are represented and where their records belong before a response invocation is admitted.
- Outcome ordering tokens, pagination, and what next-outcome waiting returns after the caller has already seen the final outcome.
- Failure-completion authority checks and the relationship between explicit completion and runtime-enforced expiry.

## Prior art

### Cloud IAM comparison — December 2, 2026

Randall requested comparing established IAM models before making further policy-composition decisions. The official documentation shows common building blocks, but different combining algorithms. The access-control design rule above adopts agreement-first, majority-next use of established cloud IAM behavior. Constrained z-index layers remain an agreed representation of that precedence, not an independent combining algorithm.

| System | Documented model |
| --- | --- |
| [AWS IAM](https://docs.aws.amazon.com/IAM/latest/UserGuide/reference_policies_evaluation-logic.html) | Identity and resource policies can grant access; explicit deny overrides allow. Permissions boundaries constrain permissions by intersection. Detailed evaluation depends on policy and principal type. |
| [Google Cloud IAM](https://docs.cloud.google.com/iam/docs/policy-types) | Resource-attached role bindings grant permissions and inherit through the resource hierarchy. Deny policies and principal access boundaries restrict access. Required permissions must be granted and not blocked by applicable denials or boundaries. |
| [Azure RBAC](https://learn.microsoft.com/en-us/azure/role-based-access-control/overview) | Principal, role definition, and scope form an assignment. Role permissions are additive; an applicable deny assignment blocks access. Management and data operations have distinct permission sets. |
| [Cloudflare account IAM](https://developers.cloudflare.com/fundamentals/manage-members/policies/) | Policies combine actor, resource group (scope), and permission group (roles). Effective permissions are the union of direct and group-assigned policies. |
| [Cloudflare Access](https://developers.cloudflare.com/cloudflare-one/access-controls/policies/) | Application-access policies use action-type precedence and configured order. Bypass and Service Auth are evaluated before Block and Allow. The first matching Allow or Block ends evaluation. This is distinct from account IAM. |

Synthesis: model a request using principal, operation/permission, resource scope, and conditions. Roles group permissions; assignments or grants bind them to principals at a scope. Cloud IAM permissions are not automatically equivalent to CWP's independently defined action contracts. Policy attachment to resources and hierarchy does not establish that all policy must live on resource definitions.

Direction under the agreement-first, majority-next rule: use the established IAM default-deny and explicit-grant approach, with explicit denials overriding grants as supported by AWS, Google Cloud, and Azure. Permission boundaries are relevant prior art; their exact CWP counterpart and composition rules still require comparison rather than blanket adoption. A nonmatching rule contributes no decision. Default denial is the absence of a sufficient grant, not an explicit deny rule that would defeat every grant. Treat read, mutation, notification delivery, and policy administration as permissions evaluated through the same model. Constrained layers may express this precedence; freely reorderable first-match rules are not the general authorization model.

### Earlier workspace references

These references informed the discussion; only the named documents were read, without following their links. Use workspace-bound references rather than personal drive URLs or machine-local paths:

- [CWR Actions](~TeamWorkspace/cwr-actions.md): contracts independent of implementations; resource targets and handlers; request identity; execution status versus domain results. The document labels its terminology historical. Its distributed feeds, claims, and recovery are broader than the first in-memory demo.
- [Runtime Permissions](~TeamWorkspace/runtime-grants.md): prior art for explicit recipient, scope, allowed operations, authority source, expiry, and result-recording references. Derived grants cannot exceed their authorizing authority; sharing results does not transfer access, and technical access is not permission. Missing authority stops the affected operation while unrelated preparation can continue. Its grants are action-oriented; our design grants capabilities and separates invocation authority, delegation authority, and signed session identity. It does not define the session-signing or grant-survival rules above.
- [PackGraph collections and views](~TeamWorkspace/packgraph.md): explicit collection declarations, typed membership, owning operations, optional creation capabilities, and authority separate from discovery or presentation. It describes intended behavior, not proof of client implementation.

These are reference notes, not adoption of the older documents’ complete contracts. Workspace binding resolution for the links still needs to be established.

## Follow up later

- Define how filesystem-backed resources and subresources fit the resource model, including addressing, read/update operations, and authority boundaries. Explicit game-state resources do not yet imply a filesystem layout or a particular subresource model. Keep this as follow-up design work.
- Reconcile runtime and graph instance in [the CWP definitions](../cwp.rbel.md). Randall clarified that a runtime defines how a host uses Coworker Protocol and can host multiple graph instances. The current CWP Runtime definition instead calls it the current graph instance, and graph instance has no definition of its own. Add that definition and revisit which unit is addressable and produces checkpoints. For this example, proceed with the runtime hosting multiple instances; defer the core definition changes until we return to this distinction.
- Define CWP collections and CWP collection actions.
- Show invocation-time execution selection: the @gm defaults to the person integration, while the software and AI invocations select theirs explicitly. Preserve @gm identity and action contract; no separate active-integration switch is needed.
- Keep graph ownership and the current viewer distinct: [instance assembly](./instance.rbel.md) establishes "@you" as graph owner; the invocation example selects "@you" as the current viewer.

---

other stuff i moved

The person supplies a fixed opening reply. `fulfill--response` is a proposed host action for completing @gm’s pending response request. The runtime checks that this session may fulfill that invocation. In one operation, it stores a @gm-authored reply in the source conversation, links it to the player’s message, and completes the original invocation with `reply_message_ref`. It must not create a second reply if the original invocation is already complete.

```rbel code pending
(set pocket-monster/@gm/opening-fulfillment-ref
  (cwp/invoke pocket-monster/@gm/session pocket-monster/host-ref 'fulfill--response
    (list
      (list 'invocation_ref pocket-monster/@you/opening-response-ref)
      (list 'text
        "You stand beside a sunlit meadow. A small moss-backed creature peeks from the tall grass. It watches the berry pouch at your belt. What do you do?"))
    (list pocket-monster/@gm/fulfill-grant-ref)))

(cwp/await-outcome pocket-monster/@gm/session pocket-monster/@gm/opening-fulfillment-ref)
```

Return to @you’s session. Read the conversation for the story, then inspect the original response outcome for the work’s completion.

```rbel code pending
(cwp/read-resource pocket-monster/@you/session pocket-monster/conversation-ref
  (list pocket-monster/@you/read-grant-ref))

(set pocket-monster/@you/opening-response-outcome-ref
  (cwp/await-outcome pocket-monster/@you/session pocket-monster/@you/opening-response-ref))

(set pocket-monster/@you/opening-response-outcome
  (cwp/read-resource pocket-monster/@you/session pocket-monster/@you/opening-response-outcome-ref
    (list pocket-monster/@you/read-grant-ref)))

(set pocket-monster/opening-reply-ref
  (std/field (std/field pocket-monster/@you/opening-response-outcome 'result)
    'reply_message_ref))

(cwp/read-resource pocket-monster/@you/session pocket-monster/opening-reply-ref
  (list pocket-monster/@you/read-grant-ref))
```

For this draft, the conversation record contains ordered `message_refs`. Following those refs reads the messages; the outcome identifies the exact reply that fulfilled the request.

## @you explore the tall grass

The creature is close enough to approach. The next turn combines exploring the grass with offering it a berry, so the software-backed response has one concrete decision to make.

## @you try to befriend a creature

Create the next player message with the same conversation action and capability grant.

```rbel code pending
(set pocket-monster/@you/berry-post-ref
  (cwp/invoke pocket-monster/@you/session pocket-monster/conversation-ref 'create--message
    (list
      (list 'recipients (list pocket-monster/@gm/ref))
      (list 'text
        "I step into the tall grass, crouch down, and offer the creature a berry."))
    (list pocket-monster/@you/create-grant-ref)))

(set pocket-monster/@you/berry-post-outcome-ref
  (cwp/await-outcome pocket-monster/@you/session pocket-monster/@you/berry-post-ref))

(set pocket-monster/@you/berry-post-outcome
  (cwp/read-resource pocket-monster/@you/session pocket-monster/@you/berry-post-outcome-ref
    (list pocket-monster/@you/read-grant-ref)))

(set pocket-monster/berry-message-ref
  (std/field (std/field pocket-monster/@you/berry-post-outcome 'result)
    'message_ref))
```

## The software-backed @gm asks Roller and replies

Request the same response action, this time explicitly selecting the software execution integration. This selection applies to this invocation; it does not change @gm’s default or identity.

```rbel code pending
(set pocket-monster/@you/berry-response-ref
  (cwp/invoke pocket-monster/@you/session pocket-monster/@gm/ref 'respond_to--message
    (list (list 'source_message_ref pocket-monster/berry-message-ref))
    (list pocket-monster/@you/request-grant-ref)
    pocket-monster/@gm/software-integration-ref))

(set pocket-monster/@you/berry-response-outcome-ref
  (cwp/await-outcome pocket-monster/@you/session pocket-monster/@you/berry-response-ref))

(set pocket-monster/@you/berry-response-outcome
  (cwp/read-resource pocket-monster/@you/session pocket-monster/@you/berry-response-outcome-ref
    (list pocket-monster/@you/read-grant-ref)))

(set pocket-monster/berry-reply-ref
  (std/field (std/field pocket-monster/@you/berry-response-outcome 'result)
    'reply_message_ref))

(cwp/read-resource pocket-monster/@you/session pocket-monster/berry-reply-ref
  (list pocket-monster/@you/read-grant-ref))
```

The software integration implements a small, fixed procedure in the pack: request one roll from Roller, then choose one of two prepared replies. For this first draft, propose `roll--die` inputs `sides = 20` and `seed = 7`, with the deterministic result defined as `1 + (seed modulo sides)`, giving **8**. This deliberately simple rule is an example contract to implement and verify, not a claim about an existing random generator.

A result of 8 or higher selects: “The creature takes the berry and settles beside you. It seems willing to follow. Beyond the meadow, a narrow trail leads toward a ruined watchtower.” A lower result selects: “The creature sniffs the berry, then retreats into the grass. You can wait quietly or follow the trail toward the ruined watchtower.”

@gm uses its own applicable roll grant to invoke Roller. Roller is an independent coworker; this is new coworker work, not an internal host operation. The roll request, result, and reply’s use of that result must remain visible. They are produced by executing this response request; @you do not invoke Roller again to inspect them.

## @you continue the adventure

With the proposed roll of 8, the creature has joined you. Send the next message, leaving the shared conversation and scenario intact.

```rbel code pending
(set pocket-monster/@you/trail-post-ref
  (cwp/invoke pocket-monster/@you/session pocket-monster/conversation-ref 'create--message
    (list
      (list 'recipients (list pocket-monster/@gm/ref))
      (list 'text
        "I follow the trail toward the ruined watchtower with my new companion. What do we notice?"))
    (list pocket-monster/@you/create-grant-ref)))

(set pocket-monster/@you/trail-post-outcome-ref
  (cwp/await-outcome pocket-monster/@you/session pocket-monster/@you/trail-post-ref))

(set pocket-monster/@you/trail-post-outcome
  (cwp/read-resource pocket-monster/@you/session pocket-monster/@you/trail-post-outcome-ref
    (list pocket-monster/@you/read-grant-ref)))

(set pocket-monster/trail-message-ref
  (std/field (std/field pocket-monster/@you/trail-post-outcome 'result)
    'message_ref))
```

## The AI-backed @gm replies

Select the AI integration for the same response action. It receives the scenario and conversation so far, including the person’s opening and the software turn. It can decide whether to request Roller within its granted authority.

```rbel code pending
(set pocket-monster/@you/trail-response-ref
  (cwp/invoke pocket-monster/@you/session pocket-monster/@gm/ref 'respond_to--message
    (list (list 'source_message_ref pocket-monster/trail-message-ref))
    (list pocket-monster/@you/request-grant-ref)
    pocket-monster/@gm/ai-integration-ref))

(set pocket-monster/@you/trail-response-outcome-ref
  (cwp/await-outcome pocket-monster/@you/session pocket-monster/@you/trail-response-ref))

(set pocket-monster/@you/trail-response-outcome
  (cwp/read-resource pocket-monster/@you/session pocket-monster/@you/trail-response-outcome-ref
    (list pocket-monster/@you/read-grant-ref)))

(set pocket-monster/trail-reply-ref
  (std/field (std/field pocket-monster/@you/trail-response-outcome 'result)
    'reply_message_ref))

(cwp/read-resource pocket-monster/@you/session pocket-monster/trail-reply-ref
  (list pocket-monster/@you/read-grant-ref))
```

The wording can vary. Check that the reply continues this adventure, answers the trail message, and is authored by @gm. A valid reply completes the same contract as the person and software replies.

The runtime uses the integration’s bound provider credential only for an authorized provider request. The secret’s value does not enter the prompt or conversation. A disclosure or use denial ends this invocation with a recorded denial; the instance and earlier turns remain available. Read that outcome before extracting a reply ref. There is no automatic retry or fallback to another integration.

## Inspect the completed turns

The runtime records the target, caller, selected execution integration, grant refs, and outcome for each invocation. Read those records without resubmitting their actions.

```rbel code pending
(cwp/read-resource pocket-monster/@you/session pocket-monster/@you/opening-response-ref
  (list pocket-monster/@you/read-grant-ref))

(set pocket-monster/@you/berry-response
  (cwp/read-resource pocket-monster/@you/session pocket-monster/@you/berry-response-ref
    (list pocket-monster/@you/read-grant-ref)))

(cwp/read-resource pocket-monster/@you/session pocket-monster/@you/trail-response-ref
  (list pocket-monster/@you/read-grant-ref))
```

For the software turn, propose that an invocation exposes `child_invocation_refs`, in creation order. Its sole coworker child in this fixed procedure is the Roller request. The record shape must distinguish coworker children from host operations if those are also recorded as children; this sketch uses the list for coworker children only.

```rbel code pending
(set pocket-monster/@you/roll-invocation-ref
  (car (std/field pocket-monster/@you/berry-response 'child_invocation_refs)))

(set pocket-monster/@you/roll-invocation
  (cwp/read-resource pocket-monster/@you/session pocket-monster/@you/roll-invocation-ref
    (list pocket-monster/@you/read-grant-ref)))

(set pocket-monster/@you/roll-outcome-ref
  (std/field pocket-monster/@you/roll-invocation 'outcome_ref))

(cwp/read-resource pocket-monster/@you/session pocket-monster/@you/roll-outcome-ref
  (list pocket-monster/@you/read-grant-ref))

(cwp/read-resource pocket-monster/@you/session pocket-monster/berry-reply-ref
  (list pocket-monster/@you/read-grant-ref))
```

Check that the child targets `pocket-monster/roller-ref`, its caller is @gm, its inputs specify the proposed die and seed, and its outcome contains 8. The parent link should lead back to `pocket-monster/@you/berry-response-ref`. For this draft, the reply message’s `evidence_refs` includes the roll outcome ref, and its `reply_to_message_ref` identifies `pocket-monster/berry-message-ref`. The @gm response outcome identifies that reply. These links explain the decision without repeating the roll.

Reading the conversation should now expose six messages in order: three from @you and three from @gm. Internal roll work is linked evidence, not an extra player-facing story message. Repeat these reads and confirm the message and invocation lists have not grown.

## Your turn

The adventure is still running. Replace the text below with your next move, then submit a new response request using the AI integration. This creates new work in the same instance; it does not recreate the scenario or replay the preceding turns.

```rbel code pending
(set pocket-monster/@you/next-post-ref
  (cwp/invoke pocket-monster/@you/session pocket-monster/conversation-ref 'create--message
    (list
      (list 'recipients (list pocket-monster/@gm/ref))
      (list 'text "I ask my companion to help me inspect the watchtower entrance."))
    (list pocket-monster/@you/create-grant-ref)))

(set pocket-monster/@you/next-post-outcome-ref
  (cwp/await-outcome pocket-monster/@you/session pocket-monster/@you/next-post-ref))

(set pocket-monster/@you/next-post-outcome
  (cwp/read-resource pocket-monster/@you/session pocket-monster/@you/next-post-outcome-ref
    (list pocket-monster/@you/read-grant-ref)))

(set pocket-monster/next-message-ref
  (std/field (std/field pocket-monster/@you/next-post-outcome 'result)
    'message_ref))

(set pocket-monster/@you/next-response-ref
  (cwp/invoke pocket-monster/@you/session pocket-monster/@gm/ref 'respond_to--message
    (list (list 'source_message_ref pocket-monster/next-message-ref))
    (list pocket-monster/@you/request-grant-ref)
    pocket-monster/@gm/ai-integration-ref))

(set pocket-monster/@you/next-response-outcome-ref
  (cwp/await-outcome pocket-monster/@you/session pocket-monster/@you/next-response-ref))

(set pocket-monster/@you/next-response-outcome
  (cwp/read-resource pocket-monster/@you/session pocket-monster/@you/next-response-outcome-ref
    (list pocket-monster/@you/read-grant-ref)))

(cwp/read-resource pocket-monster/@you/session
  (std/field (std/field pocket-monster/@you/next-response-outcome 'result)
    'reply_message_ref)
  (list pocket-monster/@you/read-grant-ref))
```

Continue while the instance is running and your grants remain valid. This first runtime stores state in memory; stopping it loses the adventure. Once the proposed contracts are implemented, copying the code blocks in order should take you from the opening request to your own next turn.
