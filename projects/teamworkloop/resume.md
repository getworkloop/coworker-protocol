# Resume a brief disconnect

Run this experiment with the [host build](README.md#start-the-host) and Deno 2.9 from the repository root.

```sh
deno run -A projects/teamworkloop/test_resume.ts
```

The test starts a disposable TLS host with a fake assistant and two ordinary Desktop v2 clients. A third connection acts as a returning client. It compares the messages by reference, conversation rows including thread links and a rename, and private read positions with a fresh join. It sends a real post and checks the receipt after reconnecting.

## Try the protocol

Hosts accept `resume-v1` by default. Existing clients on `desktop-v2` still receive full history. Start the host with `--no-resume-prototype` to disable resume, including when the old `--resume-prototype` flag is present. Use the opt-out if membership or message visibility can change without restarting the host. When an older or disabled host closes before welcome, reconnect with the ordinary Desktop greeting and rebuild from authorized history.

1. Send `resume-v1 <invitation-token> -` or replace the dash with the last committed cursor. The host checks the invitation before consulting that member’s window.
2. Read the usual Desktop v2 welcome. Subscribe to reads, stops and progress as usual. After the welcome, expect `["sync","reset"]` for a full rebuild or `["sync","delta"]` to keep the previous messages. Replace the conversation list and refresh subscriptions in either case.
3. Stage incoming messages by stable reference. Commit the messages and the `["cursor","…"]` boundary together in memory. Discard an unfinished batch on disconnect. Wait through `ready` and `stops-ready` on the assistant host before enabling send. Each subsequent live message gets a new cursor. Keep the last committed pair across a network change. Clear it on logout or access loss.
4. If the cursor is unknown, belongs to another member, or has expired, rebuild only from the newly authenticated full sync. Never merge a reset with prior messages.

## What the cursor covers

With resume enabled, ordinary Desktop v2 joins and resets receive the catalog first. The host alternates queued events with history pages and rotates between readers. Each page reads up to 32 visible messages from one conversation. A slow socket waits for its output buffer to drain. Closing a socket drops the rest of its replay after any store read in progress.

After `ready`, a `history-page-v1` read can pass a contiguous group of other connections’ queued subscriptions within the first 32 events. Each subscription yields once at most. A send, a control event, an earlier command from the same connection or an unknown command stops the scan. Work already running completes first. When a Desktop socket closes, the host skips its queued subscriptions and still processes its queued sends.

During replay, a new post in a pending conversation will appear in a later page. The final page switches that conversation to live delivery before another event can run. A new conversation uses live delivery immediately. The host holds incoming client commands until `ready` and sends the resume cursor only when every conversation is current. A page can still take time to find visible messages or encode a large attachment manifest. The page size bounds message count, not elapsed time.

Maintenance probes and hosts with resume disabled keep the original serialized replay. The host keeps the last 256 authorized message frames per participating member, capped at 1,048,576 UTF-16 code units each member. Replay omits sender receipts. A valid cursor skips every per-conversation history request. Catalog and subscription work still scales with the graph.

This assumes the launch host’s fixed membership and append-only messages. Its storage and grants are scoped to a single host process. Restarting to change invitations, grants, graph or format discards all windows. A host supporting live permission changes would need to invalidate affected windows and disconnect those clients before changing access. Message edits or deletes would also need replay or invalidation. No client writes a disk cache here.

## Local measurement

One run with the host sources based on 9bf70863, an existing rbel-log binary from the 89f56fbf checkout and Deno 2.9.4. Both paths used the same disposable room over loopback TLS on a busy machine. The timer starts before TCP connect and ends at the client's receipt of `stops-ready`. Bytes count incoming application lines including newlines. The retry row excludes the abandoned connection.

| Reconnect | Full join | Resume | Incoming bytes, full → resume | Message frames, full → resume |
|---|---:|---:|---:|---:|
| After 100 live messages | 418 ms | 243 ms | 8,695 → 621 | 100 → 0 |
| Interrupted replay, two missed posts | 493 ms | 226 ms | 8,978 → 904 | 102 → 2 |

Both full joins were already below two seconds in this small room. The test shows that the message payload scales with missed posts. A representative large catalog, real Wi-Fi, rendering and the Desktop and iPhone send controls remain unmeasured.
