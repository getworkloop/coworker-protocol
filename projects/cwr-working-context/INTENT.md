# Coworker working context Intent

## Purpose

Let coworkers continue coherent work while people and other coworkers collaborate in a shared conversation. Preserve the provenance of what each coworker did, so authorized participants can inspect how a result came about without sending every coworker's full working context to everyone in the conversation.

## Current State

The [analysis](analysis.md) describes the model, wlp-mono precedent and RBel implementation gaps. The grader project reports a synthetic-delivery prototype in PR #130; its current status and applicability need verification. The current work focuses on Codex and supports the Motherboard milestone.

CWR currently stores records in memory. The first Codex result covers two requests and their delegated work in one graph during a runtime session; durable storage and continuity after restart are the next result.

The current runtime checks fixture grants as operation allowlists. The fuller CWP authority model, including target-scoped grants, is separate work.

## End State

When CWR calls on a coworker, it supplies the current request and a limited selection of shared messages and updates, with their authors and links. The coworker can browse earlier shared history when its permissions allow. It keeps its own working context separate from the shared conversation and other coworkers' histories. CWR records published replies and progress in the shared conversation with their origin and links.

When the coworker is called on again, it continues its own prior working conversation and can use the work it did there to carry on.

The Codex adapter delivers the request and context as a synthetic tool exchange. CWR owns identity, grants, action lifecycle and results; the adapter presents the information to Codex. Direct actions also work without an external conversation.

A caller requests a coworker's action through CWR without managing the recipient's integration. CWR selects the configured integration, checks authority, dispatches the action, and returns its outcome. The executing coworker can discover and use operations supported by its integration and permitted for that invocation. CWR enforces authority when those operations run.

The coworker publishes replies and progress through CWR without needing to know how the shared conversation is delivered. CWR records and routes those contributions under the applicable permissions.

CWR retains a trail linking a request, the responsible coworker, its actions and their outcomes, and the resulting shared contribution. People with appropriate access can follow those links to examine the work. The shared conversation carries contributions and references; each coworker keeps its own working context. Existing access and retention rules govern the trail.

Codex manages the coworker's working context, including compaction. CWR retains the original shared records and makes them available for authorized browsing when the coworker needs details. The current request remains available to the coworker through preparation and execution.

## Constraints

- CWR checks identity and permissions independently of model instructions. External text remains lower priority than governing instructions.
- Coworker task logic does not have to select, start, or manage the recipient's integration to request an action or publish communication.
- Preserve current action input, source attribution, and accessible original shared records. Link requests, actions, outcomes and shared contributions so authorized inspection does not replay work or require broadcasting full working context.
- Do not silently truncate a request or lose it during context preparation. If a request exceeds supported capacity, make that clear and retain the original.
- Keep each coworker's working context separated by its applicable identity and conversation. Make missing history apparent.

## Judgement Guidance

Give coworkers enough context to start and let them browse for more, instead of automatically copying the entire shared history. Continue the coworker's existing Codex conversation within the runtime session. Use wlp-mono as a precedent and adapt its approaches to the current runtime.

Let adapters fit provider behavior. Measure how tool-output placement affects the model's adherence to its instructions.

Experiment freely in isolated pre-release work; protect shared records, authority, and completed effects when testing recovery.

## Escalation Conditions

No additional escalation conditions.

## Verification Steps

### First complete conversation {#verification_conversation}

Create one CWR graph. In one runtime session, use it for both requests, the coworker's delegated action, and their outcomes. Verify that the coworker retains its working context and can browse shared history. Check that each request includes a limited selection of shared messages and updates, with their authors and links. Follow a shared reply back through its invocation and delegated action to its outcome under applicable access rules.

### Continuity after restart {#verification_restart_continuity}

Once durable storage is available, restart CWR and verify that the shared records, provenance, and coworker's working context can be restored without repeating completed work.

### Growing conversations {#verification_growth}

Check a longer conversation through Codex compaction. Verify the coworker can still act on the complete current request and retrieve earlier shared records without repeating completed work.

### Direct action use {#verification_follow_on}

Exercise direct structured actions through CWR.

Verify a caller can request an action and receive its outcome without provider-specific code. Check that CWR's existing fixture grant checks allow a permitted operation and reject an operation without the required grant.

## Activation / Revalidation

This intent is active. Recheck when adapter behavior, authority, or history ownership changes. Retire when replaced by a published successor.

## Appendix

### Parent intents

- [Coworker Runtime intent](../../areas/cwr/INTENT.protected.rbel.md): enable useful, inspectable collaboration within appropriate authority.

### Related intents

- [Codex working-context delivery](codex/INTENT.md) establishes the first conversational result.
- [Writing graders](../writing-graders/README.md) uses a related direct action.
- [Motherboard](../motherboard/INTENT.md) supplies the current workspace acceptance case.

### Related runbooks

[Intent policy](../../memos/policies/intent.md) guides this project.

### Related policy

Existing CWR authorization, source attribution and conversation access apply.

### Related code

[CWR model response](../../areas/cwr/adapters/model-response.rbel.md) and [Codex adapter](../../areas/cwr/adapters/codex-app-server.rbel.md) are starting points; inspect current main before implementation.
