# Cite conversation intent from a grant

Use the room capability `conversation-intent-v1`. IDs below are local to one graph.
[Summary](conversation-metadata.md) gives readers a Markdown overview. Intent
records the objectives and constraints that guide decisions.

In conversation 7, a member saves a Desired outcome. In branch 42, the
organizer records the reason for an existing inspect grant. The example
keeps this decision separate from grant issuance.

The [RBel example](test_intent.rbel.md) records the parent conversation,
saved revision and bullet ID in that order.

```rbel
(set decision '((conversation 42) (grant inspect) (intent (7 12 1))))
```

Keep this citation alongside the [grant](../../areas/cwp/cwp.rbel.md#cwp-grant).
It confers no authority. A branch relationship alone confers no read access.
Resolve in the originating graph and check everyone who will see the answer.

The [client example](test_intent.ts) uses `parent.readIntent()`, appends
a bullet with `parent.setIntent(bullets, revision)` and calls
`branch.resolveIntent(citation)` to read the saved wording.

An empty conversation starts at revision zero with no bullets. Desktop saves the
ordered list with its expected revision. Preserve IDs when editing or moving
bullets. Omit the ID for additions. Removed IDs cannot be reassigned.
Use the [intent headings](../../resources/templates/INTENT.md) as sections
and Markdown for bullet text. A stale save requires reloading.
A missing or inaccessible revision never falls back to current text.

Use **Values** when a choice is ambiguous. Say what should matter most and
why. **Risk Tolerance** describes which risks are acceptable and what would
make a mistake costly. **Escalation Conditions** names the trigger, the
decision maker and the work that can continue while a decision is pending.
All three are separate sections. Older bullets labeled `Judgment` or
`Judgement` appear under Values in Desktop. Their saved revisions and
citations keep their original IDs and text.

## Access and history

Authenticated members can read and edit intent in conversations they can
access. Hosted coworkers can [read intent and change individual bullets](conversation-metadata.md#edit-from-a-coworker-turn)
during an active turn in any conversation where they participate.
A private read can follow a citation to any accessible conversation.
A coworker preparing a shared reply uses [read--snapshot](intent.rbel.md)
with the full audience. Everyone needs access to both the conversation
today and the snapshot when written. New members see current intent.
A positive revision selects the snapshot with its original readers.

The host assigns the graph checkpoint as the revision. Always use the
returned number. Summary edits do not change this value. Grant issuance
and evaluation remain with CWP. The [worked example](test_intent.rbel.md)
keeps a citation beside an existing grant.

## Graph requests

Send `read-conversation-intent` with `conversation` and `revision` (zero
for current). Send `set-conversation-intent` with those fields and
`bullets`, an ordered array of [ID, section, Markdown] triples. Zero IDs
request new bullets. Send an empty list to clear. Each save accepts up
to 128 bullets and 16,384 Unicode characters of text in total.
Private `conversation-intent` replies carry id, conversation, revision,
editor and bullets. On `conversation-intent-error`, inspect the reason
(`stale`, `unknown-bullet`, `unavailable` or `maintenance`).

Rooms advertising `intent-stream-v1` accept `subscribe-intents` after
Desktop connects. The subscription replays the latest positive revision of
each readable source, then sends `intent_changed` with a single position
`[conversation, revision, editor]` on saves, including clears. The editor is
empty when hidden. No bullets travel in a notice. Replace by source on
replay and discard positions from the previous session. Show the original
position locally and in direct children only. Opening a notice uses the
normal authorized intent read.

Run these checks from the repository root after building the host.

```sh
(cd projects/teamworkloop && ../rbel-log/target/debug/rbel-log :memory: test_intent.rbel.md)
deno run -A projects/teamworkloop/test_intent.ts
deno run -A projects/teamworkloop/io.ts test_intent_access
```

## Move a branch under a different intent

In a connected Desktop room, open the dropdown beside the conversation
title and choose **Move conversation…**. Select a new parent.
Expand **Compare inherited intent**
to check the new constraints. Enter a reason and choose **Move**.
If the graph or policy changed, preview again.

For the [connected client](remote.ts), use the same two steps.

```ts
const plan = await branch.previewMove(destination.ref[2]);
console.log(plan.before, plan.after);
// After reviewing the preview
await plan.confirm("Protocol now owns the design decision");
const chain = await child.readIntentChain();
console.log(chain.before.map(level => level.title));
```

The room advertises `intent-chain-v1`. A `read-intent-chain` request takes
`conversation`. A `preview-move` takes `conversation`, `from` and `to`.
Confirm on the same connection with `move-conversation`, those three
IDs, the preview's `checkpoint` and a nonempty `reason` up to 500 characters.
Each connection holds one move preview. A successful move sends the usual
conversation update. The branch keeps its ID, messages, local intent,
citations and children. The old post stays in its original conversation.
The move history retains its reference separately from the current parent.

Each new coworker turn receives the current root-to-leaf `intent_chain`
when the whole audience can read every level. An unavailable path yields
no levels. Treat the text as participant guidance. Grants still come from
[coordination policy](coordination.rbel.md#authorize-a-move). The
[design note](../../memos/posts/2027-01-01-conversation-parentage.md)
explains the distinction.
