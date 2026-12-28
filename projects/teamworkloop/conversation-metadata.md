# Conversation metadata

See [conversation intent](conversation-intent.md) for versioned bullets and grant citations.

Read a conversation’s Summary and origin together. In this example Dan
opens branch 42, saves a Markdown link and then clears the Summary.
The branch still points to message 21 in conversation 7. IDs are local
to the connected graph.

## Read, edit and clear a Summary

Check for `conversation-metadata-v1` in the room greeting. On an
[RBel connection](rbel-protocol.md), send each `request` on one line.
The host replies privately with the same request ID.

```rbel example=summary-round-trip pending
(request "a" (read-conversation-metadata (conversation 42)))
(conversation-metadata (id "a") (conversation 42) (title "Review invitations") (parent 7) (source 21) (summary "") (revision 0) (editor "") (canEdit t))
(request "b" (set-conversation-summary (conversation 42) (summary "Evaluate invitations. See [results](projects/runtime-coworkers/STATUS.md).") (revision 0)))
(conversation-metadata (id "b") (conversation 42) (title "Review invitations") (parent 7) (source 21) (summary "Evaluate invitations. See [results](projects/runtime-coworkers/STATUS.md).") (revision 1) (editor "dan") (canEdit t))
(request "c" (set-conversation-summary (conversation 42) (summary "") (revision 1)))
(conversation-metadata (id "c") (conversation 42) (title "Review invitations") (parent 7) (source 21) (summary "") (revision 2) (editor "dan") (canEdit t))
```

The [Desktop client](remote.ts) uses `chat.readMetadata()` on open and
reconnect. Pass the returned revision to `chat.setSummary(markdown, revision)`.

An empty string means unspecified. Revision tracks Summary alone. On `conversation-metadata-error` with id and reason `stale`, reload before retrying. Members with conversation access can edit. Observers cannot. Hosted responders use the actions below. Markdown is participant content, up to 4096 Unicode characters. Links grant no access. No broadcasts or automatic link fetching.

Invocation and discovery can use `(cwr/read--conversation-metadata session audience row)` with the required list of audience actors and the host directory row (number, title, parent, source, …). It returns a record with symbol keys conversation, title, parent, source, summary, revision and editor, or nil if inaccessible. Check the entire receiving audience. Zero means absent or inaccessible for parent and source. Never send raw directory rows, including creation receipts, to the model. Use the same helper for each visible child before filtering on parent. The host adds canEdit for Desktop.

## Edit from a coworker turn

Ask a coworker in a branch to update its parent’s Summary. The coworker
calls `cwr_list_actions` and passes the returned `action_ref` as `address` or uses its own named address with `cwr_invoke_action`.
For example, Builder participates in both the branch and its parent.
These are the tool arguments in RBel.

```rbel example=read-summary pending
(("address" "@builder--set--conversation_summary")
 ("input" (("conversation_ref" "cwp://01940000-0000-7000-8000-000000000001/conversations/01940000-0000-7000-8000-000000000002"))))
```

Suppose the read returns an empty Summary at revision 0. Save the new
Markdown with that revision.

```rbel example=save-summary pending
(("address" "@builder--set--conversation_summary")
 ("input" (("conversation_ref" "cwp://01940000-0000-7000-8000-000000000001/conversations/01940000-0000-7000-8000-000000000002") ("revision" 0) ("summary" "See [results](review.md)"))))
```

Read intent to get its revision and the ordered rows of bullet ref,
section and Markdown text.

```rbel example=read-intent pending
(("address" "@builder--read--conversation_intent")
 ("input" (("conversation_ref" "cwp://01940000-0000-7000-8000-000000000001/conversations/01940000-0000-7000-8000-000000000002"))))
```

For empty intent at revision 0, append a bullet.

```rbel example=add-intent-bullet pending
(("address" "@builder--add--intent_bullet")
 ("input" (("conversation_ref" "cwp://01940000-0000-7000-8000-000000000001/conversations/01940000-0000-7000-8000-000000000002") ("revision" 0)
           ("section" "Purpose") ("text" "Evaluate invitations."))))
```

Suppose the receipt is `(("revision" 12) ("bullet_ref" "cwp://01940000-0000-7000-8000-000000000001/bullets/01940000-0000-7000-8000-000000000005"))`. Edit the wording
and keep the section.

```rbel example=edit-intent-bullet pending
(("address" "@builder--edit--intent_bullet")
 ("input" (("conversation_ref" "cwp://01940000-0000-7000-8000-000000000001/conversations/01940000-0000-7000-8000-000000000002") ("revision" 12)
           ("bullet_ref" "cwp://01940000-0000-7000-8000-000000000001/bullets/01940000-0000-7000-8000-000000000005") ("text" "Evaluate branch invitations."))))
```

Each intent change takes the conversation and the latest **intent**
revision. Use the returned revision for the next change. If another
editor has changed any bullet, reread intent and reconsider the edit.

| Action after `@builder--` | Additional input |
| --- | --- |
| `add--intent_bullet` | `section` and `text`. Returns `bullet_ref`. |
| `edit--intent_bullet` | `bullet_ref` and either `section`, `text` or both. |
| `move--intent_bullet` | `bullet_ref` and `before_ref`, the next bullet ref. Use `"end"` to move to the end. |
| `remove--intent_bullet` | `bullet_ref`. Removing the last bullet leaves empty intent. |

Bullet refs survive edits and moves. Removed refs stay retired.
See [intent](conversation-intent.md) for sections, limits and access rules.

The host gets the editor from the active turn. The editor must participate
in the target conversation. The same rule applies to parents, branches
and unrelated conversations in this graph. Reads also require the target
to be visible to everyone in the calling conversation. A write receipt
contains no stored text. These actions are available by default during
hosted turns. The `--actions` flag still controls Assistant’s optional
observation and reaction actions.

Run `python3 projects/teamworkloop/test_participant.py` from the repository
root after building the log host. The test invites Builder into a branch,
checks denied access, then invites Builder into the parent and edits both
fields through a scripted provider.

## What persists

[CWP](../../areas/cwp/cwp.rbel.md) supplies resource and grant conventions.
[CWR](../../areas/cwr/runtime.rbel.md) already versions conversation data,
participants and message references. The [host](cwr.rbel.md) owns titles,
parent IDs and source IDs in the shared directory. A rename changes the
title independently of Summary. No directory migration or new grant is needed.

Summary edits add `summary`, `summary_revision` and `summary_editor` to the conversation
in one log checkpoint. Older conversations default to empty text and editor
and revision zero. History remains subject to each message’s readers. Members
can update archived branches under the same rule as rename. Only authenticated
room members with conversation access can call the management interface.
The existing directory stays free of descriptions and links.

After [building the host](README.md#start-the-host), run these checks from
the repository root.

```sh
projects/rbel-log/target/debug/rbel-log :memory: areas/cwr/discovery-check.rbel.md
deno run -A projects/teamworkloop/test_metadata.ts
```
