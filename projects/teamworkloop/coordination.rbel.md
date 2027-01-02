# Coordinate across branches

In #coworkers, ask Assistant to check five branches for blockers. It can
navigate to each branch, send an update or request work, and report the
replies in #coworkers. A branch can open a sub-branch on the request,
ask Reviewer to investigate, and return the finding. The requester
doesn't have to relay any messages.

## Start an Assistant room

[Rebuild the host](README.md#start-the-host) to include the CWP grant
evaluator. Keep the room outside the coworker's writable workspace.

    deno run -A projects/teamworkloop/io.ts chat host "$ROOM" --assistant

New Assistant rooms write a policy in `$ROOM/coordination.rbel.md` at
creation. Its seven grants use scope `"tree"`, the top-level conversation
containing the active turn and all its branches. A request still has to
go to a descendant, and both audiences must match. Use numeric scopes
to narrow the policy or deny individual operations.

Start with `--no-coordination` to withhold the tools and reject calls
for that run. Restart without the flag to restore them. Removing the
policy from an initialized room also stops new work. Restart never
recreates a missing policy. The older `--coordination` flag retains the
prototype's operator-supplied policy mode.

Existing rooms retain their stored graph profile, including through a
member upgrade. A room predating coordination needs a profile migration
before it can send. Adding a policy file alone cannot grant access.

## Example policy

After the room opens, make a copy of this document. Replace 7 with the
parent conversation ID and 42 with the restricted branch ID. Update the
prose to explain who can do what and why, then save the edited copy as
`$ROOM/coordination.rbel.md`.

Assistant can ask for work in conversation 7 and its branches. Branch 42
can receive updates, but Assistant cannot request work or create a branch
there. These restrictions also apply to descendants of 42.

```rbel code=grants
'(("allow" "assistant" 7 "send")
  ("allow" "assistant" 7 "invoke")
  ("allow" "assistant" 7 "branch")
  ("allow" "assistant" 7 "include")
  ("deny" "assistant" 42 "invoke")
  ("deny" "assistant" 42 "branch"))
```

Keep the grants in one `rbel code=grants` block containing a quoted list.
Extra fenced blocks invalidate the policy. Indent shell commands by four
spaces as shown in this guide.

Each row names the effect, grantee, conversation and operation. The host
reads the file as data on each call. It never evaluates code.
Replace the file atomically to change policy.
Missing or malformed policy disables coordination. Removing an allow
withdraws that grant throughout the subtree. Independent grants remain.
An explicit denial wins over every applicable allow. Revocation prevents
new actions. It neither cancels admitted work nor erases earlier messages.

This host equips Assistant to initiate work. Other registered responders
can answer when invited. Invitations and mentions never copy Assistant's
authority. The room operator is the only issuer in this prototype.
The host looks up the active conversation and the destination in the
[current directory](directory.rbel.md). For each one it passes the
conversation and its ancestors to [`cwp/grants/permits?`](../../areas/cwp/grants.rbel.md).
Both checks must pass. The usual CWR session grants still apply.
The [executable example](../../areas/cwp/conversation-grants.rbel.md)
shows how a denial on one branch leaves a sibling’s grants intact.

## Use the tools

- `cwr_permissions` with `conversation_id` 18 lists operations allowed by
  both scopes and the relationship between the conversations. It omits
  `invoke` outside descendants or without `send`, and omits `branch` if
  required inclusion is denied. The host checks the recipient, source,
  worker availability and current permissions on the actual request.
  Both conversations must have the same readers. The active conversation
  must be open. An archived destination offers only an authorized restore.
  Scheduler only delivers messages. Its first delivery in a parent leaves direct
  delegation to existing branches available. Inviting another reader to
  just the parent blocks that delegation.
  The tool is available during mentions, including delegated turns.
  During a running scheduled turn, Assistant can create a branch in the
  scheduling conversation and archive an idle, open direct child. For
  example, a daily standup can branch from today’s delivery and archive
  yesterday’s discussion. Each call rechecks the scheduling member’s
  access and the grants above, including any required inclusion grant.
  Permissions show only these eligible operations. Scheduled turns cannot
  send, delegate, stop work, rename or restore branches.
- To manage a descendant branch, the operator can grant `rename`,
  `archive` and `restore` independently. For example, add
  `("allow" "assistant" 7 "restore")` to the policy list to let Assistant
  in conversation 7 reopen its archived descendants. New Assistant rooms
  grant all three by default. Existing rooms keep their saved policy.
  Assistant cannot edit channels or the current conversation.
- Hosted tools use the branch’s `conversation_ref` from navigation for
  rename, archive and restore. The numeric examples below use the legacy
  adapter.
- Call `cwr_rename_branch` with `conversation_id` 18, `text` “Launch review”
  and `request_id` “title”. Use the same title limits as branch creation.
  Call `cwr_archive_branch` with `conversation_id` 18 and `request_id` “close”
  once all responses there finish. Both require an open branch.
  From the parent, find branch 18 in `cwr_navigate_conversation` and call
  `cwr_restore_branch` with its ID and `request_id` “reopen”. The ID,
  origin and history stay intact. Each tool returns the ID and a status
  of `renamed`, `archived` or `restored`. Retrying the same operation and
  inputs in the same turn returns the receipt without repeating the edit.
  Use navigation to check the current state after intervening changes.
- `cwr_create_branch` with `conversation_id` 7, `message_id` 23, `text`
  “Check build” and `request_id` “build” returns the new conversation ID.
  The message must belong to that conversation and be visible to the
  audience. Use a public title.
  With additional responders in the parent, creation requires `include`
  to bring them into the child. Invite Reviewer to the parent before
  starting the work. The child starts with no copied history.
- `cwr_send_message` with `conversation_id` 18, `text` “Build is green”
  and `request_id` “update” returns the posted message ID. A leading
  mention such as `@reviewer check the build` also requires `invoke`.
  By default the tool waits for the named participant and returns the committed reply ID, author
  and text. A mention later in the message is a plain post. Its receipt
  confirms that nobody was asked to work. A failed tool call gives no assurance about delivery.
  Reuse the same request ID and input to recover a receipt.

## Return when a branch goes idle

After sending a descendant a request with `"return_on":"post"`, use
`cwr_invoke_action` from the same Assistant turn. Substitute the branch
reference returned by the send.

    {"address":"@notifications--register--watch","input":{"conversation_ref":"<branch ref>","request_id":"standup-42","instruction":"Review the result and report back."}}

Once the receipt says `pending`, finish the turn. When the branch has
no queued or running responses, Scheduler posts the instruction in the
original conversation and starts one Assistant turn. The invocation
includes `watched_conversation_ref`. Browse that conversation before
reporting. A stop or failure also leaves the branch idle. The watch
covers that conversation alone, including work queued behind the first
request. If it already finished, the watch can fire as soon as the
registering turn ends.

Use a fresh request ID per watch (1–64 letters, digits, underscores or
hyphens). Retrying the same ID and input returns the saved status for
this requester here. Changed input conflicts. Use
`@notifications--list--watches` with `{}` for pending watches and
`@notifications--cancel--watch` with `{"request_id":"standup-42"}`
to cancel one. Use Stop once the follow-up has been queued.

Only member mentions can register watches. Both conversations must be
open with matching audiences and current send and invoke grants.
The host rechecks access before posting and before starting the turn.
Choose an instruction everyone here can read. The host never copies
the branch result into the wake message.

After [building the host](README.md#start-the-host), try the disposable
graph with a scripted provider from the repository root.

    (cd projects/teamworkloop && python3 -B -m unittest -v test_notifications)

## Withdraw a delegated request

To keep working while Reviewer checks the build, call `cwr_send_message`
with this input.

    {"conversation_id":18,"request_id":"check","text":"@reviewer check the build","return_on":"post"}

If the result says `pending` with `message_id` 27, a later Assistant turn
in the parent can withdraw the request with `cwr_stop_invocation`.

    {"conversation_id":18,"message_id":27,"request_id":"withdraw"}

The store checks current `send` and `invoke` grants and audience.
Assistant can stop another participant’s visible request in a descendant. The source
message ID identifies one request even when the branch has several.
A `stopped` receipt means the graph will accept no reply for that request.
Queued work stays cancelled across restarts. A running worker may take
time to exit and earlier effects remain. A committed reply wins over a
later stop. Retry a lost receipt within the same turn with the same inputs.

## Request identity and limits

The worker derives the sender and parent response from the active job.
Send receipts are scoped to that response, operation and request ID.
The post records its parent invocation. A reply links to the post.
A retry with changed text or destination fails. Creation uses the same
key scheme in the directory, retaining the original title across renames.

A request for independent work must go strictly down the conversation
tree. That prevents a waiting descendant from calling back into an
ancestor. Plain messages do not trigger work. Busy destinations and a
full worker pool reject new invocations before posting. This limits
simultaneous calls. It does not impose a lifetime spending limit or
prevent repeated sequential requests. Budget accounting is separate.

## Verify

From the repository root run the executable proposal, then the host tests.

    projects/rbel-log/target/debug/rbel-log :memory: areas/cwp/conversation-grants.rbel.md
    deno run -A projects/teamworkloop/io.ts test_coordination_input
    (cd projects/teamworkloop && python3 -B -m unittest test_coordination)

The [round trip](test_coordination.py) uses a real TLS room, CWR store
and hosted workers with a [scripted provider](fake_coordination.ts).
One human request starts the five-branch round trip. Under the default
policy, Assistant renames, archives and restores a nested branch. It then
delegates a review, returns its source ID and interrupts that review on
a later turn. A separate request checks what happens when the operator
withdraws permission while Reviewer is working. Reviewer can finish, but the waiting tool receives no reply.
A fresh turn in the sub-branch checks that withdrawal still applies.
The store tests reopen the graph around admission and completion and
check that a second writer inviting Reviewer to the destination alone
blocks even the first post from the original writer.

### Live release drill

On December 23, 2026 we ran the hosted stack with main at `8ca7cafe`.
In a fresh room with Reviewer invited and the parent grants
`send`, `invoke`, `branch` and `include`,
we sent one message to the live Codex provider.

> @assistant Check your permissions and coordinate a fictional release drill in this room only. Start five separate branches from this message for build, docs, design, QA and launch. Ask @assistant in each branch for an independent status based on its fact. Build passed, docs published, design approved, QA has 1 failing test, launch requires zero failing tests. Have the QA assistant open a sub-branch and ask @reviewer there for a go or no-go decision based on that rule. Collect all five replies and report the blocker and reviewer verdict here. Use only this graph, no outside tools or real actions.

Check the parent and source IDs in the graph events. A correct summary alone
can hide missing delegations. In an earlier run the parent posted its own
statuses after placing mentions mid-message.

In the final run all five branches originated at message 10 in conversation 6.
The host recorded these requests and linked replies. IDs are local to the
disposable room.

| Track | Conversation | Request | Reply |
| --- | --- | --- | --- |
| Build | 13 | 35 | 40 |
| Docs | 16 | 28 | 33 |
| Design | 19 | 42 | 47 |
| QA | 22 | 49 | 62 |
| Launch | 25 | 64 | 69 |
| Reviewer | 54, from QA message 52 | 57 | 60 |
| Parent report | 6 | 10 | 76 |

The report identified one failing test and Reviewer's no-go decision.
Build, docs, design and launch each posted an extra note repeating their
answer. The parent requested a second review in conversation 54 (71 → 74).
Both reviews agreed. These were separate posts and requests, so retry
protection did not combine them.

## Authorize a move

Moves are off by default. In a coordination-enabled room, the operator
can grant a member authority over both sides using numeric scopes.
For example, add these rows inside the existing grants list to let Dan
move work between the subtrees rooted at 7 and 12.

    ("allow" "dan" 7 "move")
    ("allow" "dan" 12 "move")

A denial anywhere on either parent path or on any affected branch wins.
Use a numeric scope for this human operation. The special Assistant
`"tree"` scope does not authorize moves. The old parent, destination
and moved subtree must have matching participants. The branch and both
parents must be open, the subtree idle and the destination outside it.
The [preview](conversation-intent.md#move-a-branch-under-a-different-intent)
shows the current and proposed intent chains. Actions still check both
endpoints, descendant relationships, participation and session grants.
