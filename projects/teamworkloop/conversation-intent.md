# Cite conversation intent from a grant

Use the room capability `conversation-intent-v1`. IDs below are local to one graph.
[Summary](conversation-metadata.md) gives readers a Markdown overview. Intent
records the objectives and constraints that guide decisions.

In conversation 7, a member saves a Desired outcome. In branch 42, the
organizer records the reason for an existing inspect grant. The example
keeps this decision separate from grant issuance.

```json
{
  "conversation": 42,
  "grant": "inspect",
  "intent": {"conversation": 7, "revision": 12, "bullet": 1}
}
```

Keep this citation alongside the [grant](../../areas/cwp/cwp.rbel.md#cwp-grant).
It confers no authority. A branch relationship alone confers no read access.
Resolve in the originating graph and check everyone who will see the answer.

```ts
const current = await parent.readIntent()
const saved = await parent.setIntent([
  ...current.bullets,
  { section: "Desired outcome", text: "Coworkers can find the source of a branch." }
], current.revision)
const citation = { conversation: parent.ref[2], revision: saved.revision, bullet: saved.bullets.at(-1)!.id }
const cited = await branch.resolveIntent(citation)
```

An empty conversation starts at revision zero with no bullets. Save the
ordered list with its expected revision. Preserve IDs when editing or moving
bullets. Omit the ID for additions. Removed IDs cannot be reassigned.
Use the [intent headings](../../resources/templates/INTENT.md) as sections
and Markdown for bullet text. A stale save requires reloading.
A missing or inaccessible revision never falls back to current text.

## Access and history

Authenticated members can read and edit intent in conversations they can
access. A private read can follow a citation to any accessible conversation.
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

Run these checks from the repository root after building the host.

```sh
(cd projects/teamworkloop && ../rbel-log/target/debug/rbel-log :memory: test_intent.rbel.md)
deno run -A projects/teamworkloop/test_intent.ts
deno run -A projects/teamworkloop/io.ts test_intent_access
```
