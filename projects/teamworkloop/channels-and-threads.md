# Channels and threads in TeamWorkloop

**Connected Desktop · December 16, 2026**

Use a channel for an ongoing area of responsibility. Start a named thread
when a piece of work needs its own history and a place to finish. If the
team can say when the work is done, it probably belongs in a thread.

## Handling a Motherboard incident

Randall reports an outage in **#customer-success**. He chooses **Start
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
| Thread | A named conversation with its own stable reference and a `parent_conversation_ref` pointing to the channel |
| Starting report | An optional `source_message_ref` pointing to a message in that channel |
| Reply | A message linked to the message it answers through `reply_to_message_ref` |
| Archived thread | The same conversation with `archived` set to true |

A channel member can also start a thread directly by giving it a title.
The parent identifies where to find it. The optional report explains why
it started. Neither requires copying the channel timeline.

For the first version, keep one level of threads. Define a small set of
shared channels in the TeamWorkloop pack and create threads as work arises.
Preserve the existing launch conversation and its history as **#general**.
Use Slack’s internal channels as candidates, with individual projects and
incidents as potential threads. Leave private and external spaces out of
the shared defaults.

Threads follow channel access. CWR checks access for live delivery,
catch-up and direct links. Mentioning an assistant grants no additional
access.

## What the assistant remembers

Each thread has its own working conversation. Start with the linked
report and the thread’s history. Instructions in another thread apply
there. A decision can carry across threads through the shared record.

Use a shared file for the work as the canonical record for now. When
people clearly agree on a decision in a conversation the assistant is
part of, the assistant updates the file within its existing permissions
and links back to the source. Leave proposals in chat. If the assistant
cannot write the file, say what remains unrecorded.

For a settled decision, check the file first and cite it. When context
is missing, look in the current channel first, then across the workspace
without waiting for someone to supply a link. Only use sources the
assistant and everyone in the requesting conversation can read. Cite
the relevant messages. If a credible later report calls the record into
question, flag the discrepancy before relying on the disputed fact.
A newer message alone does not change the record.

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
the source channel. The [assistant](assistant.rbel.md) receives a bounded
selection of [records and history](memory.ts) on each mention.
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
