# Taking turns in a Rust host

See the [cooperative scheduling roadmap](ROADMAP.md) for measured gaps and proposed next changes.

The Rust host includes scheduling by default. Existing synchronous calls still run to completion. Use the turn API when the host needs control between steps.

Run the public API tests from the repository root.

```sh
cargo test --manifest-path coworkers/rbel-host/Cargo.toml --test scheduling --release
```

To omit scheduling, set `default-features = false` on the `rbel-host` dependency or pass `--no-default-features` when building that crate directly. Native Rust libraries built with `coworkers/rbel-bootstrap/build.sh` also include scheduling by default. Set `RBEL_SCHEDULING=0` for that script to omit it. The TypeScript WASM embedding enables the same scheduler for disposable evaluations. The CLI keeps its existing build mode.

`start_evaluation` reads the complete expression before the scheduler can accept it. A short request already in the queue will wait if the same thread prepares a large expression first. Serve that request before preparing more work when possible.

With the standard reader, a plain quoted list such as `'(a b)` can use the same reader as `(quote (a b))`. The plain reader accepts at most 16,384 bytes including whitespace. Longer inputs, unsupported forms and changes to reader dependencies can still require the Bel reader.

A host can take one turn and then choose which request to serve next. The caller owns each suspended evaluation.

```rust
use rbel_host::{RbelHost, Turn};
use std::num::NonZeroUsize;

fn main() -> Result<(), String> {
    let mut bob = RbelHost::new()?;
    let mut alice = RbelHost::new()?.start_evaluation("(if 't 'alice 'other)")?;
    let mut waiting = true;
    loop {
        match alice.resume(NonZeroUsize::new(1).unwrap())? {
            Turn::Suspended(next) => {
                if waiting {
                    assert_eq!(bob.eval_value("'bob")?.as_symbol(), Some("bob"));
                    waiting = false;
                }
                alice = next;
            }
            Turn::Complete(_host, value) => {
                assert_eq!(value.as_symbol(), Some("alice"));
                break;
            }
        }
    }
    Ok(())
}
```

## Contract

- Supply trusted expressions on dedicated hosts. Parsing is synchronous. The first turn selects the same execution plan as a synchronous call. Synchronous calls run one unlimited turn. If a speculative plan declines, the reference evaluator uses the remaining dispatch budget.
- Planning and observer setup run outside the dispatch count. Trace spans cover the whole evaluation, including waits between turns. Function timers exclude those waits. Dropping a suspended evaluation aborts open spans and marks its environment profile as truncated.
- A budget counts outer evaluator dispatches. One dispatch may run a nested evaluator, an optimized operation or a synchronous callback to completion. No elapsed-time bound or sandbox is implied.
- Resuming consumes the handle. Completion gives back the host and result. A parse or evaluation error discards the host. Drop a pending handle to cancel it. Destruction is synchronous and previously executed effects remain.
- The host chooses which request runs next. The Bel scheduler still decides how threads within one evaluation run. The embedder owns snapshot consistency, authorization and ordering of replies.

## List traversal

Scheduled calls to the standard `length`, `list?`, `string?` and `reverse` can visit up to 256 list cells per dispatch. The cursor follows the tail without inspecting nested elements. For `string?`, each batch checks the character tags while following the list spine. For `reverse` and `length`, each batch builds the corresponding part of the reversed list or unary count. A 4,096-cell traversal takes 16 batches plus the surrounding evaluation.

For `(find items pair?)` and `(any? items pair?)`, the cursor checks up to 256 elements per dispatch. At the first match, `find` returns the pair itself. The underlying `bel/some` returns the original list tail starting at that pair, which `any?` converts to `t`. A miss on a proper list returns nil. For `(all? items pair?)`, the cursor uses the same batch size and returns nil at the first non-pair. A complete scan of a proper list of pairs returns `t`, as does empty input.

For `(filter items pair?)`, the cursor adds matching elements to a private list in input order. Each dispatch visits up to 256 input cells. The new list shares the original elements and needs no final reversal.

For `(remove items 'x)` on a list of non-nil symbols, the same cursor skips matching symbols. It verifies the comparison closure that `bel/rem` passes to `bel/keep`, including the captured equality primitive and the live negation function. Building the closure still takes separate dispatches. A non-symbol or nil element sends the original call back to Bel, which can repeat the scan in one turn.

For `(map items symbol?)`, the walker verifies the live single-list `bel/map` and standard symbol predicate. It reads only the type of each element and builds a fresh list of answers in order, up to 256 elements per dispatch. A nil element produces `t`. Nested lists produce nil without inspecting their contents. Aliases of the same predicate qualify. Other transforms and multi-list calls keep their existing paths.

If any of these operations reaches an improper tail, it falls back to Bel for error handling. Other predicates keep their existing evaluation paths.

These batches apply when the evaluator can verify the standard library definitions and execution context. Redefinitions, tracing through selected function profiles, nested evaluation and other execution paths may use ordinary evaluation. Parsing, releasing lists and cancelling the owning host remain synchronous.

## Comparing flat lists

When a binary `=` call reaches the tagged equality primitive, the walker compares up to 256 pairs of list cells per dispatch. It compares elements in order, stops at the first mismatch and checks the final tails. Shared tails still need checking because they may be cyclic. A short read can finish between batches of a long comparison.

In builds with scheduling and startup images, synchronous evaluation also uses this primitive path and runs through all batches. Nested elements, possible numeric descriptors beginning with `lit`, repeated cells and invalidated dependencies defer to the full comparator. That fallback may repeat the scan in one dispatch. It reuses the evaluated operands, so their effects run only once. Other arities and calls that bypass this primitive retain their existing paths.

## Inspecting a map callback

Before specializing a single-list `map`, the VM may need to check the callback and its captured environment for compact numbers. In a scheduled, compiled library call it can pause this check after 256 pair visits. The suspended evaluation retains its position and private cycle detection state. A write to a watched cell on the same thread invalidates the check and sends the call to ordinary evaluation. This can include cells watched by earlier calls.

After a complete check finds no compact tag, the planner can reuse one list tail on a later scheduled call. The VM remembers a weak reference to the tail reached after the first 256 visits. It skips that tail only if the next check reaches the same pair and no watched cell has changed. If a new link precedes the saved tail, the VM charges that link to the next dispatch and checks its head before the callback. On a hit, the VM yields so a queued peer can run before the callback. It still checks branches from the new prefix and rechecks writes when the call resumes.

The check happens before the first callback. Resuming it does not replay any callback effects. The input element checks, callback bodies and multi-list calls can still do work within one dispatch.

With startup images and the planner enabled, synchronous single-list `map` can skip scanning a literal closure’s captures for compact numbers. The VM still checks the input rows. It requires a pure compiled callback and checks operands when the callback uses them. If those checks fail, ordinary Bel evaluation handles the call.

## Taking a prefix

For standard `(take items count)`, the scheduled `bel/first` call checks at most 256 unary count digits per dispatch. Each digit copies one input cell if available. The walker stops reading input when the count runs out. It checks remaining digits even after a short list ends, so an invalid count cannot return a partial result.

A compact nonnegative decimal count up to 4,096 is validated in full before the walk. The walker then copies up to 256 cells per dispatch, stopping at the count or the end of the input. This also bounds cyclic input. Larger counts and malformed descriptors retain the ordinary evaluation path.

The walker checks the standard typed definition and its live dependencies. It keeps the typed traversal limit of 4,096 digits. Unrecognized calls use ordinary evaluation. A malformed count or an improper tail encountered during copying returns control to Bel with the original arguments.

To isolate count handling, bind `size` to the length of a quoted list before starting the evaluation, then run `(take items size)`. With a prebuilt count of 4,096, empty and full lists each take 45 dispatches on a fresh host. With the default planner, `(first (take '(x y) 4096))` now reaches the first turn and returns `x`. With the planner disabled, the reader can still hit the depth limit.

## Adding a final item

The standard two-argument `(bel/snoc prefix item)` normally runs its nested append inside a single library call. For scheduled calls, the list walker checks the same private helper and live dependencies used by the reverse plan. It copies up to 256 prefix cells per dispatch and adds one fresh cell containing the item. A list-valued item stays a single element.

A 2,048-cell prefix takes 31 dispatches including evaluation. At 2,049 cells the walker continues for one more batch. The private compiled append limit below applies to a separate path. Other arities, empty prefixes and unrecognized helpers keep their ordinary paths. Improper lists return to Bel for error handling.

## Compiled append

For a scheduled two-argument `(bel/append prefix tail)`, the compiled routine copies up to 256 prefix cells per dispatch. It shares each element and links the last fresh cell directly to the original tail. A 2,048-cell prefix takes eight copying dispatches.

The compiled routine keeps the synchronous evaluator’s 2,048-cell limit. An improper or longer prefix enters the original closure body. When the limit interrupts a copy with more pairs left, the evaluation keeps the last 2,047 unpublished cells. If the same closure retries with the exact next suffix and no watched pair has changed, it copies one more cell to reach the limit again. The retry uses its own tail. A mismatch discards the saved copy.

The ordinary recursive calls still count toward the depth limit. Very long inputs can still take many turns. Other arities and synchronous evaluation keep their existing paths.

## Native symbol conversions

In a scheduled expression, `(symbol-to-text 'alice)` uses `bel/nom`. Its native step builds up to 256 Unicode scalar values per dispatch, prepending batches from the end of the name. A 4,096-character name takes 16 conversion dispatches plus the surrounding evaluation. No final reversal is needed. This applies to ordinary primitive dispatch. Nested calls and optimized operations can still run within a single outer dispatch.

### Standalone text-to-symbol reads

A `SymbolRead` owns a private character list. A host may interleave these reads with other requests because conversion uses no program code, callbacks or global bindings. This narrow interface keeps the evaluator alive across requests. General expressions still require exclusive ownership.

```rust
use rbel_host::{RbelHost, SymbolRead, SymbolTurn};
use std::num::NonZeroUsize;

fn main() -> Result<(), String> {
    let mut host = RbelHost::new()?;
    let read = SymbolRead::new(&"x".repeat(4096));
    let SymbolTurn::Suspended(next) = host.resume_symbol(read, NonZeroUsize::MIN)? else {
        panic!("expected more work")
    };
    let mut cleanup = next.cancel();
    assert_eq!(host.eval_value("'bob")?.as_symbol(), Some("bob"));
    while !cleanup.drain_batch() {
        // The host can serve another request here.
    }
    Ok(())
}
```

Preparing the list is synchronous. Each scan dispatch visits up to 256 characters. A final dispatch returns the value. Buffer growth and creating a contiguous symbol can still take time proportional to the output. Normal Bel primitive dispatch also uses this scan in builds with scheduling enabled. Nested evaluation and compiled shortcuts can still finish within one outer dispatch.

Cancellation transfers the remaining private list to a cleanup handle. Each batch releases up to 256 cells. Drain the handle to completion to avoid a synchronous drop of its remaining list. Cancellation of general expressions still discards the whole host.

## Serving a queue

`HostScheduler` is an optional single-threaded round-robin policy. Choose a maximum number of outstanding jobs and the number of outer dispatches per active turn. Poll the host's sockets or other event sources between calls to `run_one`.

```rust
use rbel_host::{Event, HostScheduler, RbelHost, Request, SymbolRead};
use std::num::NonZeroUsize;

fn main() -> Result<(), String> {
    let mut reader = RbelHost::new()?;
    let two = NonZeroUsize::new(2).unwrap();
    let mut queue = HostScheduler::new(two, two);
    let alice = queue.submit(Request::Symbol(SymbolRead::new(&"a".repeat(4096))))
        .map_err(|_| "busy")?;
    let bob = queue.submit(Request::Symbol(SymbolRead::new("bob")))
        .map_err(|_| "busy")?;
    assert!(matches!(queue.run_one(&mut reader), Some((id, Event::Suspended)) if id == alice));
    assert!(queue.cancel(alice));
    assert!(matches!(queue.run_one(&mut reader), Some((id, Event::SymbolComplete(_))) if id == bob));
    while let Some((id, event)) = queue.run_one(&mut reader) {
        assert_eq!(id, alice);
        if matches!(event, Event::Cancelled) { break; }
    }
    Ok(())
}
```

- Submit a prepared `Request::Expression` or `Request::Symbol`. A rejected submission returns ownership to the caller. Check capacity before preparing large inputs. The limit counts jobs, not bytes.
- Track the returned ID within this queue. A pending cancellation retains its slot until `Cancelled`. Cancelling a parked wait puts disposal at the back of the runnable queue. Repeated cancellation returns false. Cancelling scans the queue, so choose a modest capacity.
- New work goes to the back. A suspended job or an unfinished cleanup batch also goes to the back. With capacity N, each runnable job gets another turn within N calls to `run_one`. A turn can still block on a callback, a native operation or destruction of an isolated evaluator.
- Handle each terminal event once. An expression returns its host on success. After a disconnect, keep driving the queue so cancellation can finish. Dropping the queue releases everything synchronously.

## Waiting for host operations

See the [process model and acceptance test](PROCESSES.md) for opt-in text requests that park a scheduled evaluation until its driver replies.
