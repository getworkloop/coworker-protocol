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

```rbel
(request "a" (read-conversation-metadata (conversation 42)))
(conversation-metadata (id "a") (conversation 42) (title "Review invitations") (parent 7) (source 21) (summary "") (revision 0) (editor "") (canEdit t))
(request "b" (set-conversation-summary (conversation 42) (summary "Evaluate invitations. See [results](projects/runtime-coworkers/STATUS.md).") (revision 0)))
(conversation-metadata (id "b") (conversation 42) (title "Review invitations") (parent 7) (source 21) (summary "Evaluate invitations. See [results](projects/runtime-coworkers/STATUS.md).") (revision 1) (editor "dan") (canEdit t))
(request "c" (set-conversation-summary (conversation 42) (summary "") (revision 1)))
(conversation-metadata (id "c") (conversation 42) (title "Review invitations") (parent 7) (source 21) (summary "") (revision 2) (editor "dan") (canEdit t))
```

The [Desktop client](remote.ts) uses `chat.readMetadata()` on open and
reconnect. Pass the returned revision to `chat.setSummary(markdown, revision)`.

An empty string means unspecified. Revision tracks Summary alone. On `conversation-metadata-error` with id and reason `stale`, reload before retrying. Members with conversation access can edit. Observers and responders cannot. Markdown is member content, up to 4096 Unicode characters. Links grant no access. No broadcasts or automatic link fetching.

Invocation and discovery can use `(cwr/read--conversation-metadata session audience row)` with the required list of audience actors and the host directory row (number, title, parent, source, …). It returns a record with symbol keys conversation, title, parent, source, summary, revision and editor, or nil if inaccessible. Check the entire receiving audience. Zero means absent or inaccessible for parent and source. Never send raw directory rows, including creation receipts, to the model. Use the same helper for each visible child before filtering on parent. The host adds canEdit for Desktop.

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
