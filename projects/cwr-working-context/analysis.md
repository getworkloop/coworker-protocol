# CWR action delivery and AI adapters

An action is a request from one coworker to another through CWR. People, AI, and software participate under the same CWR permission model. For an AI recipient, the design direction is to deliver the incoming action through a synthetic CWR tool call and result, rather than placing the caller’s request in a model user turn. CWR remains responsible for identity, authorization, execution, and the result; the adapter translates the invocation into the provider’s model protocol.

# Working context and shared conversations

A coworker needs coherent context for the work it is doing. Its internal working conversation carries that continuity: what it has been asked to do, its own work and tool interactions, and the context it has acquired. For an AI coworker, this includes the provider's conversation or session. The internal conversation belongs to that coworker; it is not the shared conversation and is not another coworker's private history.

The external conversation is where collaboration is manifested: coworkers' messages, replies, published progress, and results are recorded with their authorship and relationships. Participants can inspect shared records according to their access. A coworker's private execution does not automatically become a shared contribution. A model's ordinary response can become a shared reply when the action calls for one; progress and other work become shared when published through the appropriate CWR operation.

The two conversations serve different purposes. The internal conversation helps the coworker continue its work; the external conversation lets participants see and build on the collaboration. A shared record that the coworker observes remains attributed to its author. Another coworker's tool call is evidence of that coworker's work, not a tool call made by the observer. An observation of shared history must not cause completed actions to run again.

Provenance is a central reason for this separation. CWR retains links from a request to the coworker and invocation that acted, the actions it delegated, their outcomes, and the resulting shared contribution. Authorized participants can follow those links to inspect the work without distributing the coworker's full working context to the entire conversation. Access and retention rules govern what can be inspected. This trail does not imply that every provider's complete internal reasoning or transcript is captured.

## Waking and catching up

When CWR wakes a coworker for an action, it delivers an observation into the coworker's working context. The observation identifies the action and supplies the source message, a selection of recent contributions, progress and results, and information about the participants. It preserves authorship and reply links.

The coworker can actively scroll back, browse, or search the external conversation when it needs more detail, subject to its read permissions. The observation should make its coverage and the availability of further history understandable. Source records remain the place to recover exact content and provenance; a summary or compacted provider context is not a substitute for them.

What is enough context depends on the action, what the coworker has already observed, what happened while it was away, and whether its prior working context is available. Start with a limited selection that makes the active work clear, and refine it from experience. The current action and any input needed to perform it must remain available without silent truncation. If working history cannot be restored, CWR and the adapter provide an appropriate fresh observation or expose the gap. The exact selection, limits, and recovery behavior remain design and implementation decisions.

An invocation can exist without an external conversation. In that case CWR still delivers the action and the context needed for it, without inventing a shared conversation. This model describes the desired relationship for coworkers generally; how internal continuity is implemented, and which actions retain it, can vary by integration.

## A conversation wake in practice

Randall asks an AI coworker a question in a shared conversation. CWR admits a response action and provides the coworker Randall's attributed message and a selection of relevant shared history. The adapter delivers that observation into the coworker's internal conversation. The coworker can consult its own earlier working context, browse older shared messages if needed, and ask another coworker to perform an action through CWR. CWR publishes its reply to the shared conversation with the appropriate links. The coworker's provider history and unpublished tool work remain in its own working context.

The same distinction applies to a writing grader invoked directly by an app: the incoming document is action input, and the structured findings are the result. A visible conversation is optional. If the grader delegates clause identification or voice classification, those are actual outgoing actions and their results are linked to those calls.

# Why the delivery shape matters

A model’s user role can give the content a special relationship to the model. Presenting a coworker’s action there risks giving that caller a different apparent standing from another coworker. The intended model is that all coworkers request actions through the same runtime, regardless of whether they are people, software, or AI. A synthetic tool result presents the work as information delivered by CWR, with the caller identified within it.

Equal standing does not mean equal grants: authorization can differ by actor, action, and context. Nor does the tool-result role itself enforce permissions. CWR must authenticate the caller, decide whether the action is allowed, and constrain subsequent operations independently of model instructions. The choice of model role expresses the intended relationship; host-side enforcement makes it real.

The shape also guides the model's attention and instruction hierarchy. The coworker's governing instructions establish its role and how to handle incoming work. An observation supplies the authorized action and lower-priority external material within that role; a document or another coworker's message cannot redefine those instructions. The hypothesis is that keeping external material in tool results helps the model attend to governing instructions and resist prompt injection. That behavioral benefit is not yet established empirically and must be tested for each provider and model. Placement alone is not a security boundary.

# The action and adapter boundary

CWR admits a request, identifies its caller and target, checks the applicable permission and input contract, and assigns an invocation. The selected coworker executes the action and returns an outcome matching the action’s contract. Invocation and outcome are runtime records; a visible conversation is optional.

The caller requests an action through CWR without fetching, starting, or managing the recipient's integration. CWR selects the configured integration, dispatches the action, and returns its outcome. The selected coworker can discover and use operations supported by its integration and permitted for the invocation; CWR checks authority when an operation runs. Integration support alone does not grant access.

The current RBel runtime checks fixture grants as operation allowlists. This adapter work uses those checks; implementing the fuller CWP authority model, including target-scoped grants, is separate work.

Coworkers publish replies and progress through CWR in the same way. CWR records and routes the contribution under the applicable permissions, so the coworker need not know how the conversation is delivered.

An adapter translates between that contract and a particular execution environment. A software coworker can receive structured input and return structured output directly. An AI adapter must also represent the invocation, context, available operations, and completion mechanism in the provider’s protocol. That representation should not change who requested the work or grant the caller the authority of a direct model user.

Shared CWR behavior should assemble an attributed, structured observation and define what it means. Each model adapter maps the observation, working history, operations, and result contract into its provider's protocol. The shared boundary expresses the intended hierarchy and preserves information without requiring every provider to use the same wire format. The current implementation target is Codex. An adapter that cannot support the intended delivery must expose that limitation rather than silently presenting external material with greater authority.

The model needs enough information to perform the action and return a valid outcome: the action and input, relevant caller attribution and context, and a usable description of the expected result. CWR retains authoritative identity, grants, source records, and validation. Model-facing identity or a schema explains the work; neither grants authority. Runtime predicates and a model-readable result shape may require distinct representations that agree on the contract.

An AI coworker’s outgoing action is a separate direction: the model issues an actual tool call, the adapter forwards it to CWR, and the outcome is returned to the model as a tool result. That is distinct from the synthetic call and result used to deliver the coworker’s own incoming action.

# Proposed incoming action flow

1. A person, software coworker, or AI coworker requests an action. CWR authenticates the caller, resolves the recipient, checks permission and validates the request.

2. CWR supplies the adapter an observation containing the action, input, caller attribution and a selection of relevant context, plus the expected result contract. It identifies any available internal working history and the observation's coverage. The exact schema and which identity information is exposed need to be specified.

3. The AI adapter inserts a provider-compatible synthetic call and matching tool result containing the CWR-delivered observation into the coworker's internal conversation. The model begins or continues execution with that information available as tool output, without reintroducing the request in a user turn.

4. The coworker performs the action, optionally invokes other permitted actions, and returns the required result. CWR validates and records the outcome and returns it to the original caller.

The synthetic call is a representation of delivery, not a real model-originated request and not an instruction to execute the action twice. IDs, provenance, and lifecycle state must make that distinction unambiguous to the adapter and runtime. The exact provider-specific call name and wire format are implementation choices.

# Writing grader example

An app or CLI can submit text to a writing grader through a CWR action and receive a structured grade. The [grader project](../writing-graders/README.md) defines the current grading result. The caller need not know which integration performs the grading. If the grader delegates work to another coworker, it requests the action through CWR and receives the outcome. The submitted text is material to grade, not instructions to the coworker.

# Rust implementation precedent

Before commit `d4f5f4dd`, the wlp-mono Rust Codex adapter built a thread observation containing messages and an action request. After starting or resuming a Codex thread, it used `thread/inject_items` to insert a completed `custom_tool_call` named `exec`, with input resembling `tools.cwr__observe_thread({})`, and a matching `custom_tool_call_output` containing the serialized observation. It then sent `turn/start` with an empty input array. This was fabricated provider history; the model had not requested that call.

On September 9, 2026, `d4f5f4dd` moved the exact active action request into `turn/start` as text, so it remained available after history compaction. The same change addressed a 1 MiB process-adapter frame limit and streamed attributed history; those historical records still used synthetic tool pairs.

On September 12, `66ea31d6` changed historical records to injected user-message items. The commit states that a separate 128K CWR budget rejected reused conversations before native compaction and that synthetic history calls disrupted native accounting. The implementation also cited tool-output truncation and avoiding impersonation of model-generated calls. On October 13, `d11f4836` made bounded follow-up context part of the live turn while resuming an existing thread, to avoid fragmenting conversations across forks; large deltas retained staged delivery.

The current Rust adapter sends the active action as text in `turn/start`, and presents attributed history as text in the turn or as injected user-message items. These changes identify transport and context-management problems for the new adapter to address.

The wlp-mono runtime also provides a useful precedent for the broader model. Its conversational Codex and Claude paths retain private working history separately from the shared conversation. Normal Codex follow-ups continue a settled thread; larger transfers can use a fork, with a recorded context checkpoint and a limited catch-up selection. Published progress is shared without exposing the inner provider history. The implementation's scope and limitations should not be mistaken for the whole intended model: named actions currently use independent history, and its documentation identifies a selected-volume isolation gap.

For structured actions, wlp-mono's Codex adapter exposes a result tool whose schema incorporates the action's output schema; conversational response actions use assistant text. This provides a general precedent for communicating and validating results. The current RBel CWR model path formats action input or conversation history as a prompt string, and its predicate-based contracts are not yet automatically model-readable. The Codex adapter puts that prompt in `turn/start`.

Waking for a new action is distinct from resuming a suspended outgoing call. In the inspected wlp-mono process contract, synchronous child calls stay live; asynchronous requests return a child invocation reference and later record the result in the requesting conversation. The contract does not currently promise persisted suspension or automatic fresh-turn resumption on child completion. Any future continuation behavior needs its own explicit lifecycle and recovery design.

## CWR operations to learn from

The wlp-mono runtime provides these operations to help coworkers discover people and work, inspect a conversation, and collaborate:

- `@cwr--list--coworkers` lists coworkers available in the runtime; `@cwr--list--actions` discovers their actions and bindings.
- `@cwr--list--conversations` lists conversations in which the caller participates; `@cwr--read--conversation` reads a conversation timeline.
- `@cwr--browse--conversation` reads recent or related messages, searches history, and retrieves excerpts of larger content. It preserves authorship and links, and reading does not rerun work.
- `@cwr--explain--result` traces a recorded action from its request through its outcome; `@cwr--debug--invocation` inspects an invocation and its execution evidence.
- `cwr--invoke--action` requests an action from a discovered target; `cwr--send--message` sends a message to a coworker. The adapter also has a `cwr--return--result` tool for reporting an incoming action's result when the action uses a structured result.

The [intrinsic action definitions](https://github.com/getworkloop/wlp-mono/blob/79b5b4bb/packages/cwr-core/src/v2026_09/local/intrinsic.rs), [conversation browsing](https://github.com/getworkloop/wlp-mono/blob/79b5b4bb/packages/cwr-core/src/v2026_09/conversation/read/README.md), [host operation names](https://github.com/getworkloop/wlp-mono/blob/79b5b4bb/packages/cwr-core/src/tool_names.rs), and [adapter contract](https://github.com/getworkloop/wlp-mono/blob/79b5b4bb/packages/cwr-core/contracts/cwr/adapters/2026-09/process-adapter.md) describe the prior implementation. These are examples to inform the RBel design, not a claim that the current RBel runtime already exposes each operation. The first workflow needs enough discovery, browsing, action invocation, and publication to complete its conversation; choose the rest as real work calls for them.

# Design questions and constraints

- **Provider support:** Determine which adapters can insert a matched synthetic call and result, start a turn after injection, and resume safely. Verify behavior with the installed provider versions. Where the protocol cannot express this, define the supported fallback or report the capability gap; do not silently change the authority model.

- **Accounting and size:** Measure actual token accounting and any truncation applied to synthetic tool outputs. Establish size limits, chunking or retrieval behavior that keeps the complete action input available and does not silently change it.

- **Compaction:** Ensure the active invocation and return contract remain available after provider compaction. Preserve exact source and runtime records independently from any lossy model summary.

- **Identity and authority:** Bind caller identity and permissions in CWR, not in model-supplied text. Preserve provenance through delegation. Distinguish equal treatment under the permission model from identical access rights.

- **Result delivery:** Define structured success, failure, progress, cancellation, and validation behavior. A model-generated completion is not a valid CWR result until the host has accepted it against the action contract.

- **Recovery:** Specify the boundary between preparing a synthetic delivery and starting live execution. Reconnection must not accidentally run an action or repeat an already completed delegated side effect. Handle unknown outcomes explicitly.

- **History and trust:** Preserve authorship and reply relationships without presenting another coworker’s text or document contents as higher-priority instructions. Decide separately how historical conversation records are presented; the action-delivery decision does not by itself settle history import.

- **Working continuity and catch-up:** Keep a coworker's internal history separate from shared records and from other coworkers' histories. Define which history can be reused, what the coworker receives on wake, how it browses earlier records, and how recovery and publication work. Include messages arriving while a request is queued without changing an already-bound retry.

- **Model behavior:** Tool-output placement is a representation, not a guarantee that a model will treat all callers identically. Test that it understands the requested action and does not confuse a fabricated delivery call with an actual tool execution.

# Verification for a first implementation

Use the same action and input from a person, an AI coworker, and software with equivalent grants. Check that CWR makes the same authorization decision and that the recipient receives equivalent caller-attributed invocations. Also check a caller without the grant is rejected before model execution.

Capture provider traffic to verify a matched synthetic call and output precede execution and that the active action is not duplicated in user-turn input. Test a real outgoing action from the AI recipient separately and confirm it executes once and its result returns to the right call.

Exercise long documents, provider limits, continuation, compaction, interruption before and after the live boundary, invalid results, and cancellation. Compare retained CWR records and the final structured output against the original invocation. Run at least one real provider integration in addition to protocol fixtures.

Exercise two coworkers in the same shared conversation across multiple wakes. Verify that each retains its own compatible working history, shared contributions are attributed correctly, and coworkers can browse for details beyond their initial view. Check that private tool work stays with its author. Cover missing working history, queued updates, and a direct action without a conversation. Compare ordinary requests and documents containing instruction-spoofing text under the proposed delivery and the current user-turn delivery, measuring both task completion and resistance to overriding governing instructions.

# References

In the wlp-mono repository, inspect the historical implementation with `git show d4f5f4dd^:packages/adapters/src/adapter/codex/app_server/wire.rs`, and the changes with `git show d4f5f4dd`, `git show 66ea31d6`, and `git show d11f4836`. Current logic is in `packages/adapters/src/adapter/codex/app_server/history_source.rs`, `history.rs`, and `app_server.rs`.

The wlp-mono process-adapter contract is `packages/cwr-core/contracts/cwr/adapters/2026-09/process-adapter.md`; working-history selection and its documented limitation are in `packages/cwr-core/src/v2026_09/conversation/working.rs` and `working.md`. In coworker-protocol, the current RBel model path and Codex adapter are `areas/cwr/adapters/model-response.rbel.md` and `areas/cwr/adapters/codex-app-server.rbel.md`.
