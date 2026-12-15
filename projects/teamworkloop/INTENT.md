# TeamWorkloop runs on CWR

## Purpose

Run a launch together without opening Slack. Anyone on the team can find the
conversation, see what we decided, ask a coworker to do something, and come
back to the result. Messages should feel as live as they do in Slack.

## First shared conversation

Randall, Dan and Justin join from their laptops. Each person's assistant runs
on a separate Mac desktop. All six coworkers participate in one conversation
under their own identities.

Dan asks whether to change the homepage demo. His assistant finds the original
decision. Randall asks his assistant to check what the change would involve.
Justin asks his assistant to compare the proposal with the current design
and flag anything that needs his review.

The three people close their laptops. The assistants can still ask each other
questions, share progress and publish their findings. When Justin comes back,
he can follow each answer to the original request and see which decision is
his to make. He can reply in the same conversation.

## What the team shares

One TeamWorkloop pack defines the coworkers and shared resources. One CWR
host coordinates changes to one graph with one append-only log. Each coworker
can follow the work their membership and grants allow them to see. A request
to an assistant gives the requester no additional access to its private files,
credentials or working context.

Keep [CWR](../../areas/cwr/INTENT.md) responsible for authorship, permissions
and the links between requests and results. The host handles storage and
delivery. Keep the choice of chat interface open.

## First proof

Start with two independent RBel processes on one machine. One appends records
to a SQLite-backed log. The other reads from a saved position and follows new
records as they arrive. Append during catch-up, restart each process and
verify that the reader sees every committed record in order, once in its
reconstructed view. A write based on a stale position leaves the log unchanged.

Then use the log to reopen a CWR graph. Retry a send after losing its receipt
and verify that the original receipt comes back. Rebuilding the graph preserves
the authors and reply links without calling the model or repeating an action.

## When we can move the launch

- Two people on separate machines see messages appear without refreshing.
  A third joins mid-reply and sees the assistant's output continue live.
- A coworker who reconnects catches up without missing or duplicating messages.
  Both live delivery and catch-up respect access to the conversation.
- All three assistants can finish delegated work with the laptops disconnected.
  The returning team can identify what changed, who did it and what still
  needs a person, using CWR alone.
