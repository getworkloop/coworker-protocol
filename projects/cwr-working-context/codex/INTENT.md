# Codex working-context delivery Intent

## Purpose

Let a Codex coworker take part in a CWR conversation, keep its own working context, and continue its work as the shared conversation moves forward.

## Adapter contract

The coworker writes stable instructions, usually an RBel string block. Pass
them unchanged as base instructions. Keep names, messages, resource contents
and invocation data out of that string. CWR authorizes the information and
operations for each invocation. The adapter composes provider turns.

1. Deliver the current request as a synthetic `cwr_deliver` function call
   and matching output. Include the invocation, action, source, attribution,
   reply links and selected context. This pair records delivery only. It
   executes no action. Start inference with empty input. Never send a CWR
   request or history as a user message, including on retry or compaction.
   Inspect provider-added environment messages separately.
2. Bind real calls to the active session, thread, turn and invocation.
   The model supplies operation arguments. CWR supplies authority, validates
   the call and records its effects. Acknowledge the actual outcome to the
   matching call. Keep working notes and uncopied tool results private.
3. For a conversation, `reply_to--message` publishes the reply and fulfills
   `respond_to--message` in one checkpoint. Progress via `publish--progress`
   leaves it pending. For a standalone action use `submit--result` under
   its output contract. Offer only applicable operations. Read status and
   completion independently. An invalid submission can be corrected while
   the parent is pending. A completed invocation cannot publish twice.
4. Assistant prose and provider turn completion have no publication effect.
   Fail unfinished work if the turn ends without an accepted operation.
   A lost acknowledgement after commit cannot undo or repeat the reply.

Verify the wire and the graph together. Include a fake successful turn with
only prose, a mismatched call, a denied operation, progress followed by a
reply, duplicate delivery and disconnect after commit. Confirm one attributed
reply with its source link, and zero CWR-authored user messages. Verify that
a second request can use prior work without receiving the full transcript.

## Current State

[Hello Assistant](../../../areas/cwr/scenarios/hello-assistant.rbel.md) uses the
[operation runner](../../../areas/cwr/adapters/codex-model.rbel.md) and
[response provider](../../../areas/cwr/adapters/model-response.rbel.md).
One conversation keeps one Codex thread while its server lives. Each delivery
includes the source and up to four preceding messages. The model can call
`cwr_progress` and `cwr_reply`. Other providers still use the text adapter.
Standalone result submission, delegation and browsing are future tool work.

The [live check](../../../areas/rbel/integrations/typescript/live.ts) verifies
paired deliveries and empty turn inputs. Codex CLI 0.177.4 also inserted
its own environment context under the user role in the observed rollout.
CWR sends zero user messages. A provider transcript with zero user roles
remains unverified.

The runtime keeps its records in memory. The first result covers a conversation during one runtime session. Durable storage and continuity after restart follow as separate work.

The runtime's fixture grants check a coworker and permitted operations. The fuller CWP authority model, including target-scoped grants, is outside this work.

Earlier wlp-mono changes addressed context transfer limits, synthetic history's effect on Codex accounting, compaction, and fragmented provider threads. The new implementation needs to establish how its smaller wake-up exchange behaves under those conditions.

## End State

CWR creates a graph containing the coworkers, conversation, integrations, and grants for the work. During one runtime session, both requests, the coworker's delegated actions, and the resulting replies and outcomes run through that same graph. On each request, the AI coworker receives the complete request and a limited selection of shared messages and updates, with their authors and links. Codex receives this information as a matched synthetic tool call and result. The coworker can browse earlier shared history when its permissions allow and continue its own working context across requests. Replies and published progress appear in the shared conversation without exposing private working history.

On the second request, the adapter continues the same coworker's prior Codex working conversation. The coworker can use its earlier private work and tool results alongside the new shared context, so it can pick up where it left off.

CWR records enough provenance to follow a shared reply to the request and coworker that produced it, and from there to a delegated action and its outcome. Authorized inspection of that trail does not require inserting the coworker's full working context into the shared conversation.

The caller requests work through CWR without starting or managing Codex. CWR selects the configured integration and supplies the executing coworker with operations supported by that integration and permitted for the invocation. The coworker requests actions and publishes replies or progress through CWR; CWR checks authority and handles delivery.

## Constraints

- Use Codex for the coworker's execution.
- Create one CWR graph and use it for the conversation, both requests, delegated actions, and their outcomes during the runtime session.
- On each request, provide the complete current request and a limited selection of shared messages and updates. Preserve authorship and links, and check permissions when the coworker browses earlier history.
- Continue the coworker's prior Codex working conversation across requests in the same runtime session. Keep it separate from other coworkers' histories, and do not replay completed work.
- Keep the complete current request available through preparation and compaction. Do not silently truncate large requests; report capacity limits and retain the original.
- Route coworker requests through CWR's existing grant checks.
- CWR manages Codex startup, delivery, result decoding, and shutdown for callers and coworker task logic.

## Judgement Guidance

Build the smallest implementation that supports the complete experience. Reuse existing work where suitable; let CWR prepare the shared information and the adapter format it for Codex.

Preserve the distinction between synthetic incoming delivery and genuine outgoing calls. Treat provider behavior and compaction as things to verify.

Let Codex manage its working context and keep original shared records in CWR for authorized browsing. Measure how Codex accounts for synthetic exchanges rather than assuming a separate CWR budget matches its context use.

Use isolated fixtures for failure tests. Preserve live shared work and existing permissions.

## Escalation Conditions

No additional escalation conditions.

## Verification Steps

### Two wakes with browsing {#verification_two_wakes}

Create one CWR graph and send the same coworker two requests in a shared conversation through that graph using a real Codex integration. Confirm it receives each complete request and a limited selection of shared messages and updates with their authors and links. Check that it can browse earlier history and give a coherent reply.

During the first request, give the coworker a tool result in its private working conversation without publishing that result to the shared conversation. On the second request, verify that it can use that result from its continued Codex thread. Confirm that the result is neither reissued nor supplied in the second shared-history observation.

### Working-context isolation {#verification_restart}

During the runtime session, check separate coworker histories and public versus private output. Verify that reading completed work does not repeat it.

### Inspect provenance {#verification_provenance}

Have the coworker perform a real delegated action and publish a reply through the same graph. Follow the recorded links from the shared reply to its originating invocation, coworker, delegated action and outcome. Verify an authorized participant can inspect the records without re-executing the action or receiving the full private working conversation, and that existing access rules govern inspection.

Request and publish through CWR without provider-specific code in the caller or task. Check that the existing fixture grant checks allow a permitted operation and reject an operation without the required grant.

### Wire and authority {#verification_delivery}

Capture a matched synthetic tool call and result and verify the action is not duplicated in user-turn input. Check denied access and adversarial source text, and report model behavior without treating tool placement as a guarantee.

### Growth and compaction {#verification_compaction}

Run a longer real Codex conversation through compaction and observe how Codex accounts for and retains the synthetic exchanges. Confirm the coworker receives the complete current request and can browse earlier shared records. Test a large request, including behavior when it exceeds supported capacity: the original remains available and the limit is reported rather than silently truncating it. The access method for oversized requests remains an implementation question.

Interrupt delivery before and after execution begins. Confirm the runtime does not repeat a completed delegated action, and report any unknown outcome rather than assuming it completed or retrying it.

## Activation / Revalidation

This intent is active. Recheck when the adapter, provider protocol, working-history scope, or shared observation changes.

## Appendix

### Parent intents

- [Coworker working context](../INTENT.md): the first end-to-end result for the shared model.

### Related intents

- [Writing grader](../../writing-graders/README.md) uses a related action and may provide reusable delivery code.
- [Motherboard](../../motherboard/INTENT.md) is the current workspace acceptance case.

### Related runbooks

[Intent policy](../../../memos/policies/intent.md) guides this work.

### Related policy

Existing CWR action and conversation permissions apply.

### Related code

Start with [model response](../../../areas/cwr/adapters/model-response.rbel.md), [Codex adapter](../../../areas/cwr/adapters/codex-app-server.rbel.md), and [runtime](../../../areas/cwr/runtime.rbel.md). The [analysis](../analysis.md) describes wlp-mono precedents.
