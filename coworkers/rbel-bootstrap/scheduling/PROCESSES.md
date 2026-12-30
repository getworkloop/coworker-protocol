# A process model for RBEL

See [verification commands and results](VERIFICATION.md) for the native,
WASM, snapshot and Project/Task checks.

## Runtime contract

`Processes::tick()` advances one runnable continuation on HostScheduler.
The owner decides where to run that turn. `submit` accepts a parsed
evaluation with exactly its existing bindings. The project reader and the
disposable WASM adapter use this path. `spawn` and `register` retain the
original trusted host factory interface described below.

Use `launch(source, policy, deadline)` for managed native roots. Register
trusted child expressions with `program(name, source, policy)`. The owner
selects names, grants and per-process fuel. A child must be named in the
parent's child set. Both its grants and its own child set must be subsets
of the parent's, and its fuel ceiling cannot exceed the parent's. No
synchronous callbacks or parent globals are copied. Each child spends
its own fuel. There is no aggregate family CPU budget. A managed parent
returning or failing cancels its descendants. Explicit cancellation
revokes the subtree immediately. Disposal retains each slot until the
terminal event. A supervisor must continue pumping after the parent exits.

A quantum limits outer evaluator dispatches per turn. Total fuel charges
nested dispatches too. Parking, waking and returning a continuation at a
quantum boundary spend no extra dispatch. Mailboxes enforce both message
count and bytes. Managed native driver requests and replies also use the
byte ceiling per message. Deadlines are cooperative. Parsing, primitives,
native callbacks and destruction may outlast a turn.

`ReplyToken::is_live()` lets a driver abandon unnecessary work. Only the
owner can authorize a commit. Check `authorized(pid, &token)`, revalidate
application authority and the pinned version, then publish without yielding
on that owner. An external service still needs its own atomic check.
Cancelling a wait cannot undo a published effect. Successful replies
consume the token even when the continuation subsequently fails.

### Worker placement

One fresh WASM instance runs a single admitted child. Both registered
receivers and dynamic forms enter the same queue. JSPI transports a
typed capability exchange or a cooperative yield. Each worker has a
private message port. The launch signal identifies the parent-owned
lifetime outside the instance. Numeric process addresses have no meaning
across instances. TypeScript limits launches and concurrent instances,
owns timers and terminates workers. A deadline limits the parent's wait.
A synchronous primitive or document load can continue until it returns.
The existing instance counter includes loading. The dynamic form entry
still requires a bounded worker, no application grants and explicit
memory, time, input, output, step and launch ceilings.

The [Project/Task policy](../../../areas/cwp/memos/task-sandbox-parent.rbel.md)
keeps write authority in the graph owner. The child receives only copied
query and proposal data. Automatic restart, durable receipts, cross-worker
mailboxes, per-family heap accounting and OS-level containment remain open.
Use trusted programs only.

### Native snapshot lifetime

The native snapshot transports use the same revocable one-shot tokens.
Cancellation drops the pending callback immediately. Retired requests
still occupy capacity until the completion is pumped. Image jobs stop
their subprocess and join their I/O threads. Shutdown retires tokens
before joining the pool. A shared lane skips queued cancelled jobs and
can finish an in-flight immutable read under its existing deadline. Its
late result cannot enter the writer. Releasing a callback or dropping
a request's root handle does not compact the append-only block arena or
clear a warm replica's cache. The project pool owns a separate read-only
pipe from pin through result, checks the deadline before publication and
reaps a cancelled foreground pipe before warming a replacement. A shared
background read may finish for another subscriber at the same prefix.

## Original decision to test

Let an RBEL process issue an ordinary sequential call and give up its turn
while the host waits for I/O. Its local variables and return point belong
to that process. The next runnable process can make progress on the same
evaluator thread. This borrows process isolation, message passing and
failure handling from Erlang. It requires no BEAM dependency.

The immediate problem is a graph connection that queues a short page read
behind several seconds of unrelated work. The existing turn budget can
pause CPU work. It cannot preempt a blocking native callback. The current
project reader yields its OS thread, then resumes the same evaluation.
TeamWorkloop's store exchange writes a request and synchronously reads
the next reply on a shared pipe. These are separate bottlenecks.

## Original request and reply interface

One process is one trusted expression on its own RbelHost. The embedding
grants specific names with `bind_request` and submits expressions to one
bounded HostScheduler. A process can write a sequential expression such as

```lisp
(let result (rbel/capability "store/read" "value")
  (list 'read result))
```

The evaluator stops at the capability with its continuation intact.
The scheduler reports a Waiting event carrying an opaque reply token,
the capability name and a text request. The embedding dispatches that
operation to its own driver, then polls other work. Only text and a token
need to cross a thread boundary. No evaluator, closure or graph reference
crosses it. Inputs and replies are data. The driver chooses the operation
and permissions, and must never evaluate input as code or arbitrary SQL.

| From | Trigger | To |
| --- | --- | --- |
| Runnable | Evaluation budget exhausted | Back of runnable queue |
| Runnable | Request capability | Waiting for one reply |
| Waiting | First successful reply | Back of runnable queue with the call result |
| Waiting | Driver error | Resume through the RBEL error path or fail the native call |
| Waiting | Cancellation | Disposal, then cancelled |
| Runnable | Return or uncaught error | Completed or failed |

Waiting uses one admission slot and zero evaluator turns. When no work
is runnable, block the embedding on an event source. A nonzero outstanding
count can include only sleepers. Handle the new Waiting variant in exhaustive Event matches. Route completions to the owning scheduler
on its thread. The first accepted reply consumes that wait. A duplicate,
foreign or late reply cannot wake another call, including a later call by
the same process. Cancellation drops interest in the result. A driver
must still cancel or reap its own operation. Completion, failure or
cancellation cannot roll back a committed effect.

Use request bindings only on scheduled expressions and where the evaluator
can return a continuation. Existing synchronous bindings retain precedence.
Nested unbudgeted execution, arbitrary native callbacks, parsing, host
creation, text conversion and destruction can still block. Keep messages
small and bound driver work independently. There is no general mailbox or
production graph driver in this slice.

## Acceptance

Run the normal deterministic lock test and the explicit 30-second trial
from the repository root.

```sh
cargo test --locked --manifest-path coworkers/rbel-host/Cargo.toml --test process_wait
cargo test --locked --manifest-path projects/rbel-log/Cargo.toml --test process_wait -- --include-ignored --nocapture
```

Two processes run on one scheduler. An independent SQLite connection
holds a write reservation. The first process asks a worker to increment a
stored counter. SQLite's busy handler confirms lock contention before the
second process is admitted. Its read driver adds 10 ms of service time
and reads the committed counter on another connection. The read and its
RBEL continuation must finish while the writer remains blocked. A generous
test timeout accommodates CI. The timed variant holds the lock for at least
30 seconds. Release it, resume the writer once and verify one increment.
This establishes isolation of a pending I/O wait. It does not predict graph
latency when all readers are occupied or when a query itself consumes CPU.

## Original roadmap

1. **Run an actual graph read.** Give a trusted graph driver a bounded set
   of independent readers. A single writer serializes graph mutations.
   Pin an authorized immutable checkpoint with the existing position
   check. Associate each reply with a capability wait and a connection
   generation. Start with one in-flight read per reader pipe. Never let two
   tasks consume uncorrelated replies from one pipe. Preserve read-after-write
   order and the session's visibility cutoff. Recheck authorization before
   publishing, and drop stale replies after disconnect or revoke.
2. **Schedule runnable work.** Separate ready socket handling, query
   evaluation and writer admission. Rotate runnable evaluations, including
   interrupted read CPU work. Reserve capacity for interactive reads, limit
   per-session concurrency and coalesce redundant background refreshes.
   Parking a process cannot create a free reader. Measure dispatch gaps,
   longest native call, queue time, service time and time to render under
   the four-reconnect snapshot benchmark. Verify identical records and
   cursor boundaries. Track reconnect time and writer progress as well.
3. **Introduce process identity and messaging.** Define opaque PIDs that
   cannot address a replacement generation. Expose spawn, self, send and
   receive in RBEL with explicit capability delegation. Bound mailbox bytes
   and message counts. Guarantee FIFO per sender and receiver, make full
   mailboxes observable and specify timeout versus delivery races. Reuse
   the one-shot wakeup rule for receive, timers and driver completions.
   Keep process heaps isolated. Share only immutable snapshot state.
4. **Supervise and recover.** Add monitors, exit reasons, restart budgets
   and durable command receipts. Restart disposable projections from
   checkpoints. Reconcile writes by receipt before retry. Verify that a
   crashed reader, a slow subscriber or a cancelled task cannot leave a
   writer blocked or deliver data to a new session.
5. **Move policy to RBEL.** Rust owns continuations, capacity enforcement,
   driver plumbing and timers. RBEL owns process topology, supervision
   policy, graph permissions and query invalidation. Keep the current
   Desktop protocol available while comparing outputs and rollout metrics.
   Migrate live projections only after bounded refresh and grant changes
   are covered.

Start with dedicated hosts for correctness. Measure resident memory and
startup cost before introducing a host per connection. Reusing immutable
code and graph data is essential before treating these as cheap processes.

## Scheduled mailboxes

The opt-in `rbel_host::processes::Processes` driver adds process messaging
to the expression scheduler. An embedding registers named factories, spawns
a trusted root and polls one turn at a time. Each factory explicitly grants
its child's capabilities on a fresh host. The registration list applies to
every process in that driver. Use separate drivers for different trust
domains. Never register a factory accepting arbitrary source.

| RBEL request capability | Text argument | Reply |
| --- | --- | --- |
| `process/self` | ignored | Local process address |
| `process/parent` | ignored | Parent address, empty for root |
| `process/spawn` | Registered name | Child address |
| `process/send` | Address, one space, then text | sent, full or closed |
| `process/receive` | ignored | Next text, parking on an empty mailbox |

Only self and direct parent–child pairs can exchange messages. Addresses
are local to a driver, monotonically assigned and never recycled. Rust
handles also carry a scope ID. Mailboxes count UTF-8 bytes and messages.
Delivery is FIFO in scheduler admission order. A successful send means
accepted, with no guarantee a recipient will finish processing the text.
A cancelled or exited recipient rejects new messages.

Children inherit the parent's absolute deadline. The embedding waits until
the next event or the earliest `deadline()`, then calls `run_one` even on
timeout. Expiration wins at the next turn, including over a queued reply.
An embedding must reap driver operations on cancellation. The legacy factory interface leaves children running after normal parent
exit. Managed roots use the stricter ownership rule above.
