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
For AI coworkers, a pending notice waits for an independently triggered turn.

## What people see in Workloop

Show the same authorized change as a quiet activity row in the conversation
when the update arrives. People can see it without waiting for a model turn.
For example, editing 1 shows “Lee updated the intent” in 1 and “Parent
intent updated” in 2. Conversation 3 stays unchanged. Center each notice
between horizontal rules. Selecting “Parent intent updated” navigates
directly to the parent conversation and selects it in the conversation
list. No preview opens. Selecting the local notice opens the current
conversation’s intent.

Show an editor only when visible to the viewer. Otherwise use “Intent
updated” locally. Hide inaccessible changes and recheck access on open.
Keep these rows separate from chat posts and attention alerts. Verify that
reconnecting shows each change once and opening a row never wakes a coworker.

## Make intent visible in the tool list

Expose one read tool alongside conversation browsing. Its name, description
and arguments explain the value of intent without adding instructions to
the coworker prompt or reminders to deliveries. The coworker chooses
whether to read and how far to look.

Proposed tool description for `cwr_read_intent`:

> Discover what this conversation is trying to achieve, who benefits,
> and which constraints and tradeoffs matter. Read current local intent
> or include inherited guidance. Set `ancestors` to a count for nearby
> guidance or `"all"` for the full intent chain through the root.

Both arguments are optional. `conversation_ref` defaults to the active
conversation. The starting conversation is always included. `ancestors`
defaults to 0 and accepts a nonnegative integer or `"all"`. Only the
selected conversation's direct line of ancestry is in scope.

| Call from conversation 3 | Levels returned, rootmost first |
| --- | --- |
| `cwr_read_intent({})` | 3 |
| `cwr_read_intent({"ancestors": 1})` | 2 → 3 |
| `cwr_read_intent({"ancestors": 2})` | 1 → 2 → 3 |
| `cwr_read_intent({"ancestors": "all"})` | 1 → 2 → 3, regardless of how many ancestors the caller knew about |

Stop at the root. Empty levels still count. Each level includes its
reference, revision and ordered bullets. Resolve the path at read time.
The one-level limit on notices does not limit reads. More distant
ancestors can change silently.

The [existing read action](conversation-metadata.md#edit-from-a-coworker-turn)
reads one conversation. Preserve its interface. Apply its
[participation and audience checks](cwr.rbel.md) at every requested level.
If a level is inaccessible, return a denial without exposing hidden
metadata or silently presenting an incomplete chain as complete.
A visible event grants no access.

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
4. Inspect the advertised tool schema with no intent-specific prompt.
   Exercise all four calls above, an empty parent, a count beyond the root,
   an invalid count and a denied ancestor. From 4 in a longer chain,
   verify that 2 ancestors returns 2 → 3 → 4 and `"all"` returns 1 → 2 → 3 → 4.
   A change in 1 remains readable from 3 even though 3 received no notice.
5. Compare [delivery roles and repeated bytes](../../memos/posts/2027-01-02-hosted-delivery.md)
   separately. Check that routine questions need no reads and a decision
   affected by an edit uses the latest guidance. Count bytes fetched by
   tools separately from automatic delivery. Zero injected bytes alone
   cannot establish that the coworker made a sound decision.
