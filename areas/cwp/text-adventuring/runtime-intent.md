# Text Adventuring runtime intent

## Purpose

Provide the host behavior that makes a Text Adventuring pack executable, with trustworthy attribution, authority checks, and inspectable outcomes.

## Current State

The [shared in-memory runtime](../../cwr/runtime.rbel.md), loaded through the [adventure entry point](./runtime-demo.rbel.md), supplies in-memory records, participant-bound sessions, grant checks, and checkpoint reads for Pocket Monsters. It records the integration selected for each @gm response, stores Roller’s invocation and outcome, and uses the same reply action for live Codex turns. The [runtime design notes](./runtime-scratchpad.rbel.md) describe the broader host behavior, including pack assembly and adapter sessions.

The [Roller lifecycle](./invocation-roller.rbel.md) now exercises configured software
execution with admission recorded before validation and authority checks, required
integration selection, retained failures, and request-ID recovery. Pocket Monsters
uses that same dispatcher for its child dice invocation. These grants are fixture
operation allowlists; full CWP policy composition remains unimplemented.
The [person-backed lifecycle](./invocation-person.rbel.md) demonstrates pending
admission and separately authorized executor receipt and result submission.
Software uses those same operations through an explicit local runner. Blocking
waits, background workers, persistence, and native adapter integration remain
unimplemented.

Graph creation now accepts a pack, setup, and installed adapters. It checks
parameter shapes, references, ownership, grants, contracts, and execution bindings
before constructing fresh graph resources at checkpoint zero. The [assembly
checks](../../../projects/cwp-launch/tests/pack-assembly.rbel.md) cover separate
adventures and rejection without adapter calls or session registration. This is
in-memory pack inclusion with native refs; durable pack resolution and full schema/policy resolution
remain separate work.

## End State

The RBel REPL uses ordinary RBel function calls to create graphs, open participant-bound sessions, submit requests, and read outcomes. One runtime can host multiple isolated graphs.

## Constraints

- Inherit the [Text Adventuring root intent](./INTENT.md).
- The runtime is the final authority for authentication, authorization, decisions, and graph changes. Hosts and adapters submit requests; the runtime checks and applies accepted changes.
- The host binds each local session to a participant when opening it. Requests derive authorship from that identity, rather than a separately asserted participant ref. Production login is deferred.
- Keep each graph’s namespace separate; `~@` resolves to its graph root. State is in memory and is lost when the runtime stops.
- Supply a fixed set of adapter implementations. Packs name required bindings; each integration gets a separate session, configuration, and working state, including AI history.
- Assemble graphs all-or-nothing: validate the pack, resolve bindings, and construct adapter sessions before accepting work. Clean up on failure. Local readiness need not contact an AI provider before its first invocation.
- Check action inputs and authority before dispatch and validate output before success, equally for people, software, and AI.
- Resolve one executor before execution using the coworker’s configurable routing. A caller’s integration selection is a preference unless explicitly required; honor a requirement or reject the request. Record the requested and selected integrations and settings. Delivery and execution integrations may differ. Changing integrations after execution starts uses explicit self-redirection into new linked work.
- Supply a participant-owned inbox accessed through authorized sessions. Items reference their source, triggering version or checkpoint, delivery metadata, and arrival reason. Reading does not consume them; acknowledgement and dismissal are explicit and do not complete underlying work. Polling, notification, and triage behavior belong to the adapter.
- Let @gm voluntarily start a response invocation linked to a stored message, optionally acknowledging the matching inbox item in the same admission commit. Check authority for both effects. Commit the proposed reply and completing outcome together; the opening changes no game-state resources.
- Apply proposals atomically with explicit version preconditions and declared dependencies. A rejected proposal applies none of its edits and records a non-final outcome for the authorized executor, leaving the invocation pending by default. Prior committed work remains recorded.
- Plain send completes when the message is stored and returns its message ref, posting invocation ref, and committed checkpoint. It does not promise a response. Return invocation refs independently of completion; retain intermediate and final outcomes. Explicit retries after final failure create new linked invocations; revising a rejected proposal remains work within the pending invocation.
- Apply visibility policies to reads, discovery, and notifications, including delivery activity and checkpoint metadata. Conversation membership alone does not expose another participant’s notification activity. Protocol requirements do not by themselves guarantee enforcement by every host or adapter.

## Tradeoffs

Prefer simple local execution over persistence, dynamic adapter loading, or additional UI. Keep submission separate from completion while allowing host conveniences to wait or combine posting with requesting a response.

## Judgement Guidance

Choose internal storage, session handles, and execution mechanics freely within these guarantees. Use the proposed complete REPL interaction to judge the host interface before committing to function names.

## Escalation Conditions

Raise changes to attribution, authority, graph isolation, action contracts, or retry behavior. Revisit persistence and core runtime/graph definitions when their deferred work becomes necessary.

## Verification Steps

- Create two graphs using the same relative refs and adapter implementation; verify separate resources and integration working state.
- Reject invalid packs, missing bindings, and invalid local configuration without leaving a partially ready graph or abandoned adapter sessions.
- Verify session-derived authorship and rejection of unauthorized changes before dispatch.
- Reject invalid inputs before dispatch and invalid results before recording success.
- Demonstrate immediate and delayed completion, retained failures, and separately linked explicit retries.
- Verify posting alone does not start a response invocation; inbox reads do not acknowledge items; starting a response can atomically acknowledge its matching item. Inspection must not replay work.
- Verify required integration selection, preference-based routing, non-final proposal rejection, and explicit redirect-following. Verify that delivery records are visible only under applicable policies and that stopping discards graph state.

## Activation / Revalidation

Applies to the demo runtime and REPL interface. Revalidate when another host, persistence, authentication, or adapter requirements exceed the local demo’s scope.

## Appendix

- [Parent Text Adventuring intent](./INTENT.md)
- [Runtime design notes](./runtime-scratchpad.rbel.md)
- [Graph intent](./instance-intent.md)
- [Invocation intent](./invocation-intent.md)
