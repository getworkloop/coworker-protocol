# TeamWorkloop on CWR intent

## Purpose

Give Randall, Dan, Justin and their assistants one place to coordinate a
launch. When someone steps away, the others can keep working without having
to relay requests or reconstruct decisions from separate conversations.

## Desired outcome

TeamWorkloop runs a launch in Coworker Runtime (CWR) without opening Slack.
All six coworkers participate under their own identities. Each can find the
conversation, address another coworker and follow a reply back to the request
that prompted it. The conversation feels as live as Slack.

When all three people close their laptops, their assistants can still ask
each other questions, finish delegated work and publish results. On return,
each person can see what changed, who did the work and which decisions need
their attention.

## Context

The [workspace intent](../../INTENT.protected.rbel.md) calls for a working example of
Coworker Protocol that people can run and verify. The launch tests whether
[CWR](../../areas/cwr/INTENT.protected.rbel.md) can keep a shared conversation going across
six machines. Each person uses a laptop and each assistant runs on a separate
Mac desktop.

## Constraints

- Start with one TeamWorkloop pack and one graph. One host coordinates writes
  to the graph’s append-only log.
- CWR determines authorship and enforces membership and grants during live
  delivery and catch-up. Asking an assistant for help gives the requester no
  additional access to its files, credentials or private working context.

### Graph attachments

Desktop users can paste or drop an image into a conversation. The protocol
should support arbitrary file types.

- The graph host stores and protects sent attachments. They remain available
  when the sender disconnects and travel with the graph during backup,
  restore and migration.
- CWR checks access against the original message for people, AI and software.
  A later member with access to that history can open the attachment. Losing
  message access ends future reads through the graph, including by direct link.
- CWR automatically makes authorized attachments available in an assistant’s
  conversation context. The model adapter supplies content in a form the
  model supports.
- A [branch](channels-and-threads.md) references the original post’s attachments
  without copying them. Access to the branch alone grants no additional access
  to the source post or its files.

Start by verifying one screenshot end to end. Randall posts it and closes
his laptop. Justin opens it on another machine and starts a branch. An
authorized assistant identifies a detail visible only in the image. Restore
the graph on another host and verify that the same attachment opens from
both places. Revoke source access and verify that neither path nor a saved
direct link can retrieve the file.

## Values

When speed and continuity pull in different directions, favor a conversation
that another coworker can pick up without losing context or repeating work.

## Risk Tolerance

Test disconnects and retries on disposable graphs. Protect shared history,
authorship and attachment access when a participant reconnects.

## Escalation Conditions

Follow the [CWR escalation conditions](../../areas/cwr/INTENT.protected.rbel.md#escalation-conditions)
for changes to membership, authority or the meaning of recorded history.

## Measures

- **Live conversation.** Two people on separate machines see each other’s
  messages without refreshing. A third joins while an assistant is replying,
  sees the reply continue live and ends up with one complete answer.
- **Handoff.** Dan asks why the team chose the current homepage demo. Randall
  asks what replacing it would involve. Justin asks for a design review.
  After the laptops disconnect, the assistants share their findings. Justin
  returns, traces the findings to the requests and resolves the open design
  question in the same conversation.
- **Log continuity.** Two independent RBel processes share a SQLite-backed
  log. One appends while the other catches up from a saved position. After
  each process restarts, the reader’s view contains every committed record
  once and in order. A write against a stale position leaves the log unchanged.
- **Recovery.** Reopening the graph preserves authors and reply links without
  calling the model or repeating completed work. Retrying a send after losing
  its receipt returns the original receipt and creates no second message.

## Activation

Use this intent for running a shared launch through TeamWorkloop.

## Revalidation

Recheck when membership, hosting or recovery changes how coworkers
can continue a conversation.

## Deactivation

This intent applies while the team uses this launch workflow.

## Appendix

[TeamWorkloop](README.md) · [Conversation intent](conversation-intent.md)
