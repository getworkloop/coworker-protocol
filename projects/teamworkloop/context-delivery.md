# What a hosted coworker receives

Proposed hosted implementation of the [Codex adapter contract](../cwr-working-context/codex/INTENT.md#adapter-contract).
[Today's hosted worker](../../areas/cwr/adapters/codex-hosted.rbel.md)
still sends the current request as text. This proposal covers incoming
delivery only. Hosted final-answer publication stays unchanged.

## A continuing conversation

Each row shows the new information in one synthetic `cwr_deliver` result.
The example abbreviates references and omits the common fields below.

| Turn | Request | Conversation context |
| --- | --- | --- |
| 1 | Jo asks “Review this draft.” | Replace with Studio at revision 7 and Review at revision 2, including the bullets |
| 2 | Jo asks “Which paragraph?” | No context field. Continue with the same snapshot |
| 3 | Jo asks “Check the new audience.” | Replace with Studio 7 and Review 3, including the new audience |
| 4 | Jo asks “Ready?” after compaction | Restore Studio 7 and Review 3 in full |

A replacement supersedes every previous level, including removed ancestors.
Start with complete replacements on change. This deliberately resends Studio
on turn 3 so the coworker never needs to merge patches.

## Who supplies what

- **Stable instructions.** Keep identity, operating rules, privacy, authority
  boundaries and how to interpret deliveries in the coworker's instructions.
  Move duplicated mission and working preferences from the
  [TeamWorkloop prompt](assistant.rbel.md) to organizational intent once
  its delivery and recovery work. Intent is participant guidance. Only CWR
  grants access.
- **Every request.** Preserve the complete text and authorized attachments,
  author or scheduled requester, trigger, graph, coworker, conversation,
  invocation and source message references, and applicable reply, watch
  and scheduling links. Attribute any newly selected shared posts separately.
  Deliver missed posts once, in order. Silent updates start no inference.
- **First delivery and replacements.** Include current title, parent and
  branch source, summary and the ordered root-to-leaf intent chain with
  references, titles, revisions and bullets. Keep empty levels. An explicit
  empty chain clears inherited guidance. Omission means unchanged.
- **On demand.** Browse older shared messages and resolve references with
  the current grants. Use the [intent read action](conversation-metadata.md#edit-from-a-coworker-turn)
  where available for inspection. Correct delivery cannot depend on the
  coworker discovering that action.

## When omission is safe

Recheck audience access and resolve the current path on every request.
Keep the last acknowledged snapshot local to this graph, conversation,
coworker and provider thread. Compare the ordered level references and
revisions plus the other snapshot fields. A move between two parents at
the same revision still changes the path. When the [audience check](conversation-intent.md)
fails, withhold the entire chain and any inaccessible metadata. If prior
private context could reach a newly unauthorized audience, isolate the
thread and rebuild from authorized records before answering. A clear
instruction cannot erase provider history.

Omit the snapshot only when CWR can establish that the same snapshot is
still available. Invalidate on thread replacement, compaction or uncertain
continuity, including restarts with missing state. Resend when in doubt.
A saved thread ID alone proves neither retention nor delivery.

## Wire checks before rollout

1. Capture the hosted worker's outgoing requests as in [the input test](test_hosted_input.ts).
   Inject a matched `function_call` named `cwr_deliver` and
   `function_call_output` through `thread/inject_items`. Wait for acknowledgement,
   then start inference with `input: []`. The pair executes no action.
   Check both current and replayed participant content for zero user-role copies.
   Preserve the coworker's own replies as assistant history.
2. Exercise the four turns above, a rename, a move, lost access, an empty
   level and a replacement thread. Never advance snapshot state on failed
   injection. On uncertain acknowledgement recover from a known checkpoint
   or rebuild. Reuse the invocation identity and verify one published reply.
3. Verify images, scheduled requests and a long request through real Codex
   compaction. Restore the active request and guidance before continuing.
   If the provider cannot preserve them, report the limit and retain the
   original. Do not silently truncate or fall back to user input.
4. Compare the hosted baseline with each change separately. First verify
   delivery roles, then zero repeated intent bytes on confirmed unchanged
   turns, then remove prompt duplication. Check recall and reply success
   alongside bytes. [Why measure both?](../../memos/posts/2027-01-02-hosted-delivery.md)
