# Text Adventuring runtime intent

## Purpose

Provide the host behavior that makes a Text Adventuring pack executable, with trustworthy attribution, authority checks, and inspectable outcomes.

## Current State

The [runtime design notes](./runtime-scratchpad.rbel.md) records the agreed behavior. Its host functions and execution machinery remain to be implemented.

## End State

The RBel REPL uses ordinary RBel function calls to create instances, open participant-bound sessions, submit requests, and read outcomes. One runtime can host multiple isolated graph instances.

## Constraints

- Inherit the [Text Adventuring root intent](./INTENT.md).
- The runtime is the final authority for authentication, authorization, decisions, and graph changes. Hosts and adapters submit requests; the runtime checks and applies accepted changes.
- The host binds each local session to a participant when opening it. Requests derive authorship from that identity, rather than a separately asserted participant ref. Production login is deferred.
- Keep each instance’s namespace separate; `~@` resolves to its graph root. State is in memory and is lost when the runtime stops.
- Supply a fixed set of adapter implementations. Packs name required bindings; each integration gets a separate session, configuration, and working state, including AI history.
- Assemble instances all-or-nothing: validate the pack, resolve bindings, and construct adapter sessions before accepting work. Clean up on failure. Local readiness need not contact an AI provider before its first invocation.
- Check action inputs and authority before dispatch and validate output before success, equally for people, software, and AI.
- Resolve the execution integration at invocation time: use an explicit selection when supplied, otherwise the coworker’s default. Retain the resolved integration and settings with the invocation. Execution adapters run work; communication adapters deliver messages.
- Let the person GM™ inspect pending invocations and fulfill one with a direct reply. Store the reply and complete its invocation together after the applicable checks.
- Return an invocation ref independently of completion. Posting a message and invoking its recipient are distinct operations. Retain failed outcomes; retry only explicitly, creating a new invocation linked to the original.

## Tradeoffs

Prefer simple local execution over persistence, dynamic adapter loading, or additional UI. Keep submission separate from completion while allowing host conveniences to wait or combine posting with requesting a response.

## Judgement Guidance

Choose internal storage, session handles, and execution mechanics freely within these guarantees. Use the proposed complete REPL interaction to judge the host interface before committing to function names.

## Escalation Conditions

Raise changes to attribution, authority, instance isolation, action contracts, or retry behavior. Revisit persistence and core runtime/instance definitions when their deferred work becomes necessary.

## Verification Steps

- Create two instances using the same relative refs and adapter implementation; verify separate resources and integration working state.
- Reject invalid packs, missing bindings, and invalid local configuration without leaving a partially ready instance or abandoned adapter sessions.
- Verify session-derived authorship and rejection of unauthorized changes before dispatch.
- Reject invalid inputs before dispatch and invalid results before recording success.
- Demonstrate immediate and delayed completion, retained failures, and separately linked explicit retries.
- Verify posting alone does not dispatch work, inspection does not replay it, and stopping discards instance state.

## Activation / Revalidation

Applies to the demo runtime and REPL interface. Revalidate when another host, persistence, authentication, or adapter requirements exceed the local demo’s scope.

## Appendix

- [Parent Text Adventuring intent](./INTENT.md)
- [Runtime design notes](./runtime-scratchpad.rbel.md)
- [Instance intent](./instance-intent.md)
- [Invocation intent](./invocation-intent.md)
