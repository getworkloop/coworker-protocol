# Conversation index performance

The [conversation example](../../../projects/cwp-launch/examples/conversations/index.rbel.md)
uses the same generic CWR index as any other pack. Opening a reader now
captures the committed roots. The graph pays for indexing during cold
load and on each change.

## Workload

Run the [driver](../benchmark_conversation_index.py) from the repository
root with the numeric date reader from [#846](https://github.com/getworkloop/coworker-protocol/pull/846).

```sh
RBEL_BUILD_MODE=planner python3 areas/cwr/benchmark_conversation_index.py --messages 128 --runs 1
RBEL_BUILD_MODE=planner python3 areas/cwr/benchmark_conversation_index.py --messages 256 --runs 1
RBEL_BUILD_MODE=planner python3 areas/cwr/benchmark_conversation_index.py --messages 1024 --runs 1
```

The deterministic input matches [#844](https://github.com/getworkloop/coworker-protocol/pull/844).
A UUID graph has roughly one conversation per 32 messages. A third of
posts go to the busiest conversation. Dan cannot see every tenth post.
The key generator creates four UUIDs per millisecond with independent
random tails. The driver checks the parents and text of 32 sampled
visible messages, then writes one new message and one ordered link in
a single authorized batch. A fresh view reads the latest 32 visible
references in posting order. The driver checks their exact identities,
the new parent and the new version.

Each process reports elapsed time between RBel markers. Cold time starts
before graph initialization and includes opening the session. Startup,
source parsing, disk replay, rendering and transport fall outside these
measurements. Append measures the in-memory entity API. It excludes inbox
deliveries and durable log I/O. The [send test](../test-entity-index.rbel.md#append-one-link)
checks receipt replay and sharing through the normal send path.

## Work per operation

[#844 at 16255aa9](https://github.com/getworkloop/coworker-protocol/blob/16255aa9c8b41750f0871cb2bac76d688ad83136/areas/cwr/memos/conversation-index-benchmark.md)
reported median view construction of 25.02 s for integer keys and
39.22 s for UUIDv7 at 1,024 messages. Its timer started after initialization.
Opening a view visited 1,056 rows and 1,024 ordered references. Posting
to the busiest conversation copied 342 references.

Here the same initial load indexes 1,056 rows and 1,024 links once.
Opening either view visits zero history rows. Append processes two new
rows and one link. The driver checks that the earlier history is still
the identical tail after dropping two rows. A second untimed traversal
wraps the identity lookup in the benchmark process to verify one parent
lookup plus exactly the candidate count in the table. RBel reports the
temporary replacement and restoration of the lookup as warnings.

## Local measurements

One planner run per cell on a Mac with concurrent builds and benchmarks.
All times are milliseconds. Machine load varied substantially, so use
the counts for scaling comparisons. The earlier timings in #844 are
context for the cost of reopening a view. The runs used different loads.

| Messages | Key | Cold | Open | 32 parents | 32 reads | Append | Reopen | Latest 32 | Candidates |
| ---: | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 128 | Integer | 6,816 | 4.7 | 929 | 556 | 111 | <1 | 437 | 36 |
| 128 | UUIDv7 | 13,701 | 6.3 | 2,029 | 1,041 | 225 | 6.1 | 1,090 | 36 |
| 256 | Integer | 10,617 | 6.4 | 1,868 | 1,011 | 221 | 2.6 | 713 | 35 |
| 256 | UUIDv7 | 16,797 | 2.4 | 1,623 | 819 | 149 | 1.8 | 721 | 35 |
| 1,024 | Integer | 102,565 | 3.8 | 821 | 534 | 112 | 1.9 | 554 | 36 |
| 1,024 | UUIDv7 | 147,174 | 3.2 | 2,946 | 1,098 | 286 | 1.8 | 2,073 | 36 |

The largest run used 1,024 messages. Cold load already exceeded a minute
for each key format. I stopped there because even linear growth would
put a single 100,000-message trial into hours. This benchmark gives no
evidence about memory use or latency at that size.

## Remaining costs

Cold construction and replay still process the history. A schema change
can add a direction to existing rows and triggers a backfill. Replacing
an ordered list is linear in the replacement. Full resource reads expand
the complete sequence. Historical reads can scan the log. A page can
visit every child when many are hidden, missing or inconsistent.
UUIDs sharing four branch digits require a search among matching tails.
Grants, session lookup, other operation receipts and legacy graphs without
a schema can also have linear costs. Durable index snapshots and change
notifications remain separate work.
