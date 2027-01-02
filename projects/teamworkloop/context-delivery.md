# What a hosted coworker receives

Proposed extension to the [Codex adapter contract](../cwr-working-context/codex/INTENT.md#adapter-contract).
[Hosted chat today](conversation-intent.md) includes intent text on each
request. Under this proposal CWR signals what changed. The coworker reads
the guidance when it could affect the work. Hosted reply publication stays
unchanged.

## A continuing conversation

| What happens | What the coworker receives | What the coworker might do |
| --- | --- | --- |
| Jo asks “Which paragraph mentions launch?” | Request and available intent references for Studio and Review | Answer from the draft |
| Lee edits Studio twice | One pending event for the latest parent intent revision | No model turn |
| Jo asks “Who should see the draft?” | Parent intent changed to revision 9, then Jo's request | Read Studio, check its audience guidance and answer |
| Jo edits Review | Local intent changed to revision 3 | Mark the previous local guidance stale |
| Jo asks “How many words?” | Pending local event and the request | Count words without fetching intent |

Events describe state changes. They never impersonate a participant,
request a reply or start inference by themselves. Deliver pending events
before the next request in a separate events field of `cwr_deliver`.
Include the affected conversation reference, local or direct-parent scope,
current revision and editor when visible and known. If edits coalesce,
attribute only the latest edit. Never include bullet text or excerpts.

## Notices travel one level

For 1 → 2 → 3, each conversation is the parent of the next.

| Change | Conversation 1 | Conversation 2 | Conversation 3 |
| --- | --- | --- | --- |
| Someone edits 1 | Intent updated | Parent intent updated | No event |
| 2 receives or reads the notice | No event | No new revision | No event |
| Someone edits 2 | No event | Intent updated | Parent intent updated |

Only a change to a conversation’s own intent can notify its direct
children. Receiving a notice never changes local intent or forwards the
event. Neither event wakes a coworker, schedules work or triggers a watch.
A pending notice waits for an independently triggered turn.

## When to read

Suggested stable coworker instructions:

> Consult applicable intent when choosing a goal, resolving ambiguity or
> making a tradeoff that could affect others. Start with the most specific
> relevant conversation and check inherited guidance as needed. A change
> notice makes earlier guidance for that level stale. Read it again before
> relying on it. More distant ancestors can change silently. Check their
> current intent if a decision depends on it. If you can answer from the
> request alone, go ahead.

Discover the [intent read action](conversation-metadata.md#edit-from-a-coworker-turn)
with `cwr_list_actions` and invoke it with the affected `conversation_ref`.
One read returns that conversation's current revision and ordered bullets.
An edit can race a notice. Use the returned revision. The
[existing action](cwr.rbel.md) checks participation in the target, even
for a parent, and access for the turn's audience. A visible event grants
no access. If a needed read fails, explain the gap and seek direction
before making a decision that depends on it. Never assume an inaccessible
parent has no guidance.

Keep identity, operating mechanics, privacy and authority boundaries in
stable instructions. CWR enforces grants independently of model reads.
Remove duplicated mission and work preferences from the
[TeamWorkloop prompt](assistant.rbel.md) after verifying discovery and
reads for the coworkers that rely on them.

## How CWR keeps references current

- On first delivery, provide the authorized root-to-leaf list of conversation
  references. Include revisions only for the current conversation and its
  direct parent, even when empty. Include title, parent,
  branch source and summary where visible. No automatic intent read.
- On continuation, compare only local and direct-parent revisions with the last
  acknowledged delivery for this graph, conversation, coworker and provider
  thread. Include clears. Never synthesize a notice from a distant
  ancestor’s revision, even after recovery. A notice does not confirm a read.
- On a move, replace the list even if revision numbers match. Retire all
  former ancestors that no longer apply. After compaction, replacement or
  uncertain continuity, reissue current references so missed notices cannot
  hide a change. Recheck access before delivery and again on read. Follow
  the [audience rule](conversation-intent.md) for inherited metadata.
  Withhold inaccessible details and invalidate obsolete guidance. Isolate
  and rebuild the thread if prior private context could reach a new audience.
  None of these recovery paths inject intent bodies.

## Wire checks before rollout

1. Capture the [hosted worker's requests](test_hosted_input.ts). Inject a
   matched synthetic `cwr_deliver` call and output, await acknowledgement,
   then start inference with `input: []`. Preserve full attributed text,
   authorized attachments, trigger, graph, coworker, conversation, invocation,
   message and applicable reply, schedule and watch references. Replay missed
   posts once in order. Preserve assistant replies as assistant history.
   Verify zero user-role copies of participant content.
2. Run the three-level example. Assert zero wakes and zero watch triggers.
   After editing 1, invoke 3 independently and check for no notice, even
   after 2 reads the update. Edit 2 and verify one parent notice on 3’s
   next independent turn. Check a clear, move, denied parent read, missed
   event and failed injection. Advance delivery state only on acknowledgement.
   On uncertain delivery rebuild from authorized records and preserve the
   invocation identity. Verify one published reply.
3. Exercise real compaction, images, scheduled and long requests. Restore
   the active request and current references. Report capacity limits without
   silently truncating the original or falling back to user input.
4. Compare [delivery roles and repeated bytes](../../memos/posts/2027-01-02-hosted-delivery.md)
   separately. Check that routine questions need no reads and a decision
   affected by an edit uses the latest guidance. Count bytes fetched by
   tools separately from automatic delivery. Zero injected bytes alone
   cannot establish that the coworker made a sound decision.
