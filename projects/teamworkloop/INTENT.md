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
