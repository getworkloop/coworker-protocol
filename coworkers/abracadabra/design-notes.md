# Abracadabra graph: design and prototype notes

The executable graph is in [abracadabra-graph.rbel.md](abracadabra-graph.rbel.md). The earlier
[prototype](proposal-prototype.rbel.md) remains as a reference.

## Responsibilities to move

- CWR resolves a compatible authorized integration per invocation,
  honors required selections and host policy, and records the selection.
- CWR supplies authorized conversation context, admits the response request,
  validates the outcome and records the reply. Context limits and what gets
  retained need design.
- The selected adapter handles provider-specific model sessions, prompts and
  response delivery. The coworker may express integration-specific preferences;
  the host provides and governs available adapters and their configuration.
- Diagnostics belong to runtime and adapter instrumentation rather than the
  coworker's behavior definition.

The local host selects a graph default. The shared model provider reads conversation
history through the requested message, builds the prompt, invokes the selected
model, and submits the reply.
The Codex adapter applies the declared model and reasoning-effort preferences;
the host may supply a different model function. General policy and preference
matching remain open.

## Integrations and adapters

A coworker describes its identity and behavior. An integration binds it to an
adapter and can include provider-specific configuration. The adapter declares
the operations it supports and implements their contracts. It can support
execution, communication, or both; those are not separate adapter types in
this design. An adapter's operations do not grant authorization.

Coworker integration choices, defaults, and settings are preferences. The host
provides adapters and credentials, enforces policy, and can override preferences.
CWR selects an eligible integration for each invocation and records the selected
integration and effective configuration. Callers may prefer or require an
integration; an unavailable or disallowed required choice is rejected, while
fallback from a preference is subject to host policy. Authorized conversation
context follows a later invocation to a different adapter within access and
context limits.

The current CWP/CWR implementation requires adapter modes and validates them
when binding. Removing modes, discovering adapter operations, and preserving
correct dispatch and authorization are proposed changes, not current behavior.

## Conversation members and CWR participants

The graph declares a user coworker, separate local mic and system mic software
coworkers, and the proposer. The mic coworkers remain unbound placeholders.
The user controls the session; audio capture integrations still need to submit
turns from each source. Source and speaker attribution are distinct: a
speaker may be unidentified and a source does not establish a person's identity.
Conversation `members` describes membership, while a CWR participant is an
addressable resource that can receive action requests. A software participant
need not be a conversation member. The runtime accepts `members` at conversation creation while retaining
`participants` for existing runtime records. Other shared-contract uses still
need review. A separate Abracadabra software
participant remains to be designed. Capture integrations, transcript shape, and
which coworker requests a proposal remain to be designed.

## Actions

Conversation responses use a shared `respond_to--message` contract. Coworkers
may also define custom actions with their own input and output contracts. An
integration selects the adapter that carries out an action; the adapter receives
the coworker's action and contract directly. This follows the wlp-mono CWR
shape and does not require a separate adapter-action catalog or mapping layer.
CWR checks authority and validates the action's inputs and results. Integration
opt-outs remain deferred.

The runtime supplies the shared response contract and routes custom actions
to the same provider entry point. A separate fixture exercises custom actions;
the Abracadabra graph itself declares conversation responses. The adapter receives the contract, but its
predicates are not yet a model-readable schema. Provider mode remains an internal
implementation detail; the coworker can use named declarations without a mode.

## Design still needed

Named integration settings are retained; the current graph applies Codex model
and reasoning effort. The general action schema and adapter matching remain open. Coworker integration choices and settings are
preferences; the host may override them and enforces its own policy. CWR should
record the effective configuration. CWR does not yet implement their proposed
matching, policy-based fallback or automatic context transfer. Caller
preference versus host preference, tie-breaking and context truncation remain
open implementation judgments. The integration configuration is illustrative.

The Apple prototype remains experimental: request correlation and host cleanup
were exercised with a fake host; model output was inconsistent on a follow-up.
The graph resends full history, so its test does not isolate retained model
session context. App integration, tools and restart recovery remain unverified.
The first measured CWR formatting path was slow; separate performance work is
underway.
