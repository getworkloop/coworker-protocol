# Channels and threads in TeamWorkloop

**Connected Desktop · December 16, 2026**

Use a channel for an ongoing area of responsibility. Start a named thread
when a piece of work needs its own history and a place to finish. If the
team can say when the work is done, it probably belongs in a thread.

## Handling a Motherboard incident

The team creates **#customer-success** and **#engineering** alongside
**#general**. Randall reports an outage in **#customer-success**. He chooses **Start
thread** on the report and names it **Motherboard SEV**. Dan sees a link
on the report and the new thread under the channel without refreshing.

```text
# general
# customer-success
    Motherboard SEV
    PWV onboarding
# engineering
    Desktop startup performance
```

Dan opens the thread, records the mitigation and asks @assistant to
summarize what still needs checking. The assistant uses the linked report
and thread history. Other customer discussions stay out of its context.
Its answer links to Dan’s request inside the thread.

Once service recovers, Randall posts a short resolution in the channel
with a link to the thread. He archives the thread. It leaves the active
list, and the link still opens the full incident history.

## One graph, two uses of a conversation

| What people see | What the graph stores |
| --- | --- |
| Channel | A named root conversation with no parent |
| Thread | A named conversation with its own stable reference and a `parent_conversation_ref` pointing to the immediate parent |
| Starting report | An optional `source_message_ref` pointing to a message in that parent |
| Reply | A message linked to the message it answers through `reply_to_message_ref` |
| Archived thread | The same conversation with `archived` set to true |

A channel member can also start a thread directly by giving it a title.
The parent identifies where to find it. The optional report explains why
it started. Neither requires copying the channel timeline.

An open thread can itself have child threads. Define a small set of
shared channels in the TeamWorkloop pack and create threads as work arises.
Preserve the existing launch conversation and its history as **#general**.
Use Slack’s internal channels as candidates, with individual projects and
incidents as potential threads. Leave private and external spaces out of
the shared defaults.

Threads follow channel access. CWR checks access for live delivery,
catch-up and direct links. Mentioning an assistant grants no additional
access.

## What the assistant remembers

Each conversation keeps its Codex thread across restarts and membership
changes. New members can ask about earlier messages in that conversation. Bring
relevant details from another conversation into the thread explicitly.

## Choosing a coworker’s integration

We agreed on the following behavior for threads. Implementation is pending.

Each coworker declares its available integrations and preferred default.
Coworker Runtime (CWR) runs the response process and uses that default
until someone chooses another integration for the coworker in a thread.

Anyone authorized to ask the coworker and use the new integration can
switch it. Show the selection and who changed it in the thread so everyone
knows how CWR will handle follow-ups. The choice applies to future
requests to that coworker from everyone in the thread. Work in progress,
other coworkers and other threads keep their existing settings.

A shared choice grants no additional access. If the selected integration
is unavailable or the requester lacks permission, CWR explains why and
offers the choices available to that person. Keep the selection until
someone explicitly changes it. Never silently route the request elsewhere.

## Local implementation

The [pack](pack.rbel.md) defines the team. [CWR](cwr.rbel.md) stores the channel and thread directory on the
original conversation. The [host](chat.rbel.md) and [client](remote.ts)
route messages by conversation. Desktop posts a linked announcement in
the source channel. The [assistant](assistant.rbel.md) receives [new posts](worker.rbel.md) silently and answers mentions.
See [setup and limits](README.md#workloop-desktop).

## How to verify it

Open two Desktop sessions. Start **Motherboard SEV** from a report in one
and reply in the other. Check that both see the same thread immediately.
Retry creation with the same request ID after losing the receipt and
verify there is still one thread. Ask the assistant about the incident
while a separate thread is active and check the context and reply link.
Archive the incident, restart the host and reopen both sessions. The
original report should still lead to the same archived history, with
authors and reply links intact.

Have Dan and Randall agree on a mitigation with the assistant present.
Check that the shared incident file records it with a source link. In
another channel, ask what the team decided without providing a link.
Verify that the answer cites the file and ignores unrelated instructions.
Then post a credible report that the mitigation failed. Check that the
assistant flags the conflict before claiming recovery and leaves the
record unchanged until there is clear agreement. Repeat with a report
one participant cannot read and verify it stays out of the answer.
