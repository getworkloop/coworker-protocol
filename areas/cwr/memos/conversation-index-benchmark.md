# Conversation index performance

The [conversation index](../conversation-index.rbel.md) accepts integer and
UUIDv7 keys in the same graph. These measurements compare the cost of
building a reader’s view and answering queries once that view exists.

## Workload

The [driver](../benchmark_conversation_index.py) creates a deterministic
synthetic graph. One conversation gets about a third of the traffic.
A second reader can see every post. The measured reader cannot see every
tenth post. Messages have short text, an author and a parent conversation.
The graph root stays a UUID in both runs. Only the local conversation
and message keys change.

The UUID generator assigns four keys per millisecond and randomizes the
remaining bits outside the version and variant. The [collision check](../test-conversation-index.rbel.md#two-messages-share-a-uuid-branch)
also covers two UUIDs that differ only in the final digit.

Run both sizes from the repository root with a planner build that
supports the numeric date revisions in the CWP definitions.

```sh
RBEL_BUILD_MODE=planner python3 areas/cwr/benchmark_conversation_index.py --messages 256
RBEL_BUILD_MODE=planner python3 areas/cwr/benchmark_conversation_index.py --messages 1024
```

Each trial starts a fresh process. The driver times RBel progress markers
after graph initialization. The build includes authorization, finding
visible records and linking messages. The next two batches look up the
parent and then read the projected fields for the same 32 randomly
sampled visible messages. The driver checks every returned parent and
message text against the generated data. It alternates which key format
runs first.

These are local, in-memory timings on a synthetic checkpoint. Startup,
source parsing, log replay, network transport and Desktop rendering fall
outside the timed phases. The graph has one version per record. Production
graphs with longer histories can spend more time selecting versions.

## Results

Each cell is the median of three trials on an Apple M4 Max using the
planner interpreter from [#846 at afb0c348](https://github.com/getworkloop/coworker-protocol/pull/846/commits/afb0c34800d6c86a66e039766ffa29e9e550738d).
Other local benchmark and build processes ran concurrently, so small
differences may reflect machine load.

| Messages | Conversations | Local key | Build view | Find 32 parents | Read 32 messages |
| ---: | ---: | --- | ---: | ---: | ---: |
| 256 | 8 | Integer | 5.12 s | 134 ms | 228 ms |
| 256 | 8 | UUIDv7 | 9.35 s | 268 ms | 360 ms |
| 1,024 | 32 | Integer | 25.02 s | 150 ms | 240 ms |
| 1,024 | 32 | UUIDv7 | 39.22 s | 278 ms | 361 ms |

At 1,024 messages, UUIDs added 14.20 seconds to the build and 121 ms
to a batch of 32 reads. Quadrupling the message count barely changed
the time to read 32 UUID messages once the view existed. The cost of
building that view grew by a factor of 4.2.

## Where the extra time goes

Two experiments changed one thing at a time in temporary copies of
the RBel index. Each used the same 1,024 messages and 32 sampled keys.
The table shows medians of three trials per variant.

| UUIDv7 variant | Build view | Find 32 parents | Read 32 messages |
| --- | ---: | ---: | ---: |
| Four branch digits and validation | 39.22 s | 278 ms | 361 ms |
| Four branch digits, skipping syntax validation on generated keys | 36.97 s | 280 ms | 365 ms |
| Two branch digits and validation | 34.71 s | 227 ms | 319 ms |

Skipping the syntax check saved about 2.25 seconds during construction.
The lookup still used the complete UUID. This experiment only estimates
the cost of repeated validation. It leaves the cost of representing,
traversing and comparing text in place.

Changing the number of digits in `key-path` from four to two saved
4.51 seconds during construction. Both paths compare the complete UUID
at the final step. Two digits distribute records over at most 256
branches, compared with 65,536 for four digits. Keep four digits until
we measure the cost of searching more crowded branches on larger graphs.

## Should RBel have a native UUID value?

First, reuse the index across reads at a checkpoint and measure the cost
of updating changed branches after a commit. Preserve the session and
grant checks when reusing a view. Even integer keys took 25 seconds to
build the larger view.

Then compare UUID text with a compact key while keeping the tree shape,
access checks and workload fixed. Measure memory as well as read time.
The current runs show a cost for UUID text and its lookup path together.
They cannot predict how much a native UUID value would save.
