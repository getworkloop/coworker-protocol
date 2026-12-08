# Codex working-context delivery Intent

## Purpose

Let a Codex coworker take part in a CWR conversation, keep its own working context, and continue its work as the shared conversation moves forward.

## Current State

RBel CWR currently builds a prompt string and its Codex adapter uses turn input; wlp-mono offers working-history and synthetic-delivery precedents. PR #130 reports a synthetic action-delivery prototype. Verify current repository and PR state before choosing changes.

Earlier wlp-mono changes addressed context transfer limits, synthetic history's effect on Codex accounting, compaction, and fragmented provider threads. The new implementation needs to establish how its smaller wake-up exchange behaves under those conditions.

## End State

On its first and second requests in a conversation, an AI coworker receives the complete current request and a limited selection of shared messages and updates, with their authors and links. Codex receives this information as a matched synthetic tool call and result. The coworker can browse earlier shared history when its permissions allow and continue its own working context after a normal CWR or provider restart. If CWR cannot restore that context, it makes the gap clear. Replies and published progress appear in the shared conversation without exposing private working history.

CWR records enough provenance to follow a shared reply to the request and coworker that produced it, and from there to a delegated action and its outcome. Authorized inspection of that trail does not require inserting the coworker's full working context into the shared conversation.

The caller requests work through CWR without starting or managing Codex. CWR selects the configured integration and supplies the executing coworker with operations supported by that integration and permitted for the invocation. The coworker requests actions and publishes replies or progress through CWR; CWR checks authority and handles delivery.

## Constraints

- Use Codex. Grader integration is separate work.
- On each request, provide the complete current request and a limited selection of shared messages and updates. Preserve authorship and links, and check permissions when the coworker browses earlier history.
- Retain or restore compatible private context across normal restart; do not claim missing context was retained or replay completed work.
- Keep the complete current request available through preparation and compaction. Do not silently truncate large requests; report capacity limits and retain the original.
- Do not use the tool-result role as the authority enforcement mechanism.
- Callers and coworker task logic do not need Codex-specific startup, delivery, result decoding, or shutdown code.

## Judgement Guidance

Build the smallest implementation that demonstrates the complete experience. Reuse existing work where suitable; let CWR prepare the shared information and the adapter format it for the provider.

Preserve the distinction between synthetic incoming delivery and genuine outgoing calls. Treat provider behavior and compaction as things to verify.

Let Codex manage its working context and keep original shared records in CWR for authorized browsing. Continue a compatible working conversation where possible. Measure how Codex accounts for synthetic exchanges rather than assuming a separate CWR budget matches its context use.

Use isolated fixtures for restart and failure tests. Preserve live shared work and existing permissions.

## Escalation Conditions

No additional escalation conditions.

## Verification Steps

### Two wakes with browsing {#verification_two_wakes}

In a real Codex integration, send the same coworker two requests in a shared conversation. Confirm it receives each complete request and a limited selection of shared messages and updates with their authors and links. Check that it can browse earlier history and give a coherent reply.

### Restart and isolation {#verification_restart}

Restart CWR or its provider between wakes and verify the coworker's own context is restored. Check separate coworker history, public versus private output, and an unavailable or incompatible history without replaying completed work.

### Inspect provenance {#verification_provenance}

Have the coworker perform a real delegated action and publish a reply. Follow the recorded links from the shared reply to its originating invocation, coworker, delegated action and outcome. Verify an authorized participant can inspect the records without re-executing the action or receiving the full private working conversation, and that existing access rules govern inspection.

Request and publish through CWR without provider-specific code in the caller or task. Check the coworker can use permitted operations and that CWR rejects an operation the invocation is not authorized to perform.

### Wire and authority {#verification_delivery}

Capture a matched synthetic tool call and result and verify the action is not duplicated in user-turn input. Check denied access and adversarial source text, and report model behavior without treating tool placement as a guarantee.

### Growth and compaction {#verification_compaction}

Run a longer real Codex conversation through compaction and observe how Codex accounts for and retains the synthetic exchanges. Confirm the coworker receives the complete current request and can browse earlier shared records. Test a large request, including behavior when it exceeds supported capacity: the original remains available and the limit is reported rather than silently truncating it. The access method for oversized requests remains an implementation question.

Interrupt delivery before and after execution begins. Confirm recovery does not repeat a completed delegated action, and report any unknown outcome rather than assuming it completed or retrying it.

## Activation / Revalidation

This intent is active. Recheck when the adapter, provider protocol, working-history scope, or shared observation changes.

## Appendix

### Parent intents

- [Coworker working context](../INTENT.md): the first end-to-end result for the shared model.

### Related intents

- [First writing grader](../../writing-graders/README.md) is a later consumer; inspect its PR for reusable delivery.
- [Motherboard](../../motherboard/INTENT.md) is the current workspace acceptance case.

### Related runbooks

[Intent policy](../../../memos/policies/intent.md) guides this work.

### Related policy

Existing CWR action and conversation permissions apply.

### Related code

Start with [model response](../../../areas/cwr/adapters/model-response.rbel.md), [Codex adapter](../../../areas/cwr/adapters/codex.rbel.md), and [runtime](../../../areas/cwr/runtime.rbel.md). The [analysis](../analysis.md) describes wlp-mono precedents.
