# The demo runtime

A runtime is a software program that manages Coworker Protocol's connection to a host app.

## Purpose and lifetime

A runtime defines how a host uses Coworker Protocol. One runtime can host
multiple graph instances; this demo starts with one adventure instance.

The RBel REPL is the host for this demo. From the REPL, we create the runtime,
assemble an adventure instance, submit requests, and inspect outcomes.

This demo keeps instance state entirely in memory. When the runtime stops,
that state is lost. Restarting creates a fresh adventure; saving and restoring
instances is deferred.

The runtime is the final authority for authentication, authorization, decisions,
and changes to the graph. Other participants, including adapters, submit
requests; the runtime determines whether to accept them and applies accepted
changes. For example, a GM™ adapter submits a reply message, and the runtime
checks authority, stores the message, and connects it to the conversation.

## Graph storage and resolution

Each graph instance has its own resource namespace. Within an instance, `~@`
resolves to that instance's graph root. Two adventures can both refer to
`~@/coworkers/gm` while keeping their resources and game state separate.

## Supported adapters

This demo runtime supplies a fixed set of adapter implementations. A pack names
the adapter bindings it requires, and the runtime supplies their implementations.
If a required binding is unavailable, instance creation fails with an error
identifying the missing binding.

## Adapter construction

Each integration gets its own adapter session, with its own configuration and
working state. The runtime shares adapter implementations across integrations,
while keeping their sessions separate. Two adventures can use the same AI
adapter implementation without sharing conversation history.

Adapter sessions are created when the instance starts so configuration problems
can be caught before the adventure begins. Creating an AI adapter session does
not require contacting the provider; that can wait until its first invocation.

## Instance assembly

Instance creation is all-or-nothing. The runtime validates the pack, resolves
required adapter bindings, and creates adapter sessions before the instance
accepts work. If any step fails, it cleans up sessions already created and
reports the problem. The host receives either a ready instance or a failure.
Readiness covers local assembly and configuration; provider contact may still
wait until the first invocation.

For this local demo, the host binds each session to a participant when creating it.
The runtime attributes requests to that established session identity rather
than trusting a participant ref supplied with each request. This demonstrates the
authentication boundary without introducing a login system.

## Invocation execution

Invoking an action returns an invocation ref without requiring the caller to
wait for completion. The caller can follow that ref to inspect intermediate
outcomes and the final outcome that completes the work. A person replying later
and a software dice roller finishing immediately use the same invocation and
outcome model. The host may offer
waiting for the result as a convenience.

The runtime checks action inputs and authority under applicable policies and
grants before dispatching work to an adapter. It checks the returned result
against the action's output contract before recording success. These checks
apply equally to people, software, and AI.

Storing a message does not automatically invoke its recipient. Requesting
`respond_to--message` is a separate operation that starts work against the stored
message. Plain send completes once the message is stored and returns the message
ref, posting invocation ref, and committed checkpoint. An unaddressed message
does not promise a response. A combined post-and-request convenience remains
open design work.

The participant owns its inbox across integrations. An item references its source
and triggering version or checkpoint, with delivery metadata and arrival reason.
Reads do not consume items; acknowledgement and dismissal are explicit. The adapter
chooses polling, notifications, and triage. Reading the source still requires
authority, and delivery activity is visible only under applicable policies.

GM™ can choose to start a response invocation linked to the source message,
optionally acknowledging its matching inbox item in the same admission commit.
It reads scenario and game state before proposing the opening reply. The runtime
commits the reply and final outcome together without changing game-state resources.

Coworker routing selects one executor before execution. A caller selection is a
preference unless explicitly required; a requirement must be honored or rejected.
Record the requested and selected integrations separately from delivery. Changing
integrations after execution starts uses explicit self-redirection into linked
work, carrying references to the original request and committed results.

Proposals can commit intermediate work or complete an invocation. Rejection applies
none of the proposed edits and records a non-final outcome for the authorized
executor, leaving the invocation pending by default. Outcomes are resources and
follow ordinary commit and checkpoint rules; prior commits remain recorded.

The demo runtime does not automatically retry failed invocations. A failed
invocation retains its outcome. An explicit retry creates a new invocation
linked to the original, keeping each attempt visible.

## Runtime assembly

The REPL interacts with the runtime through ordinary RBel function calls. The
host interface provides operations to create an instance, open a participant-bound
session, submit a request, and read an outcome. Worked examples use these same
operations.

## What's next

Look at [instance.rbel.md](./instance.rbel.md) for how to create and run a graph instance from this pack.
