# RBel cooperative scheduling roadmap

**Goal.** A short request should be able to finish while a larger request is still running. The long request must then resume with the same result and without repeating effects.

**Next candidate — filtering visible messages.** [Workloop checks when a member joined](https://github.com/getworkloop/coworker-protocol/blob/4132aaa0a/projects/teamworkloop/cwr.rbel.md#L66-L72) before [taking a page of 32](https://github.com/getworkloop/coworker-protocol/blob/4132aaa0a/projects/teamworkloop/cwr.rbel.md#L328-L340). A short read can wait for that entire scan even with a one-dispatch budget.

## How to use this backlog

Pick one unchecked item and one caller. A single operation is enough for a PR. Link the merged PR beside the checkbox and record any paths still uncovered. Promote an item when a real graph read, authorization check or history scan shows it delaying a short request.

| Proposed order | First independently useful change | What to check before expanding |
|---|---|---|
| 1 | Filter with a join cutoff | Preserve the visible page and order. Serve a peer during the scan. Check cancellation and callback errors. |

### Reproduce the visibility scan

On [4132aaa0a](https://github.com/getworkloop/coworker-protocol/commit/4132aaa0acb9a262faf8c9897e1b65875f56bcd9), prebind `refs` to synthetic triples `(graph message id)` with consecutive integer IDs from 1 through N and `since` to 16. Compare these two expressions on separate hosts.

```lisp
(take refs 32)
(take (filter refs (function (ref) (> (third ref) since))) 32)
```

Resume one dispatch at a time. After each turn evaluate `(first '(bob next))` on a second host. Expect IDs 1–32 for the control and 17–48 for the filtered page. For 64, 256, 512 and 1,024 references the filtered read took 48 dispatches every time. Dispatch 36 took about 5, 17, 37 and 99 ms respectively in one exploratory M2 Max run. The control took 30 dispatches. This isolates the filter and first page. It excludes graph access, rendering and transport. Use increasing opportunities to yield inside the scan as the regression check. Dispatch numbers and elapsed times may change.

## What has shipped

- [#635](https://github.com/getworkloop/coworker-protocol/pull/635) and [#637](https://github.com/getworkloop/coworker-protocol/pull/637) give the host turns, admission limits and queue rotation. [#640](https://github.com/getworkloop/coworker-protocol/pull/640) shares the entry with synchronous evaluation.
- [#636](https://github.com/getworkloop/coworker-protocol/pull/636) batches text-to-symbol scans and standalone cleanup. [#646](https://github.com/getworkloop/coworker-protocol/pull/646) batches symbol-to-text construction. [#647](https://github.com/getworkloop/coworker-protocol/pull/647) batches eligible length, list? and reverse calls.
- These are specific paths. An unlimited synchronous call still runs to completion. The caller must use a finite turn budget and actually serve other requests between turns.

## List operations

- [x] [#653](https://github.com/getworkloop/coworker-protocol/pull/653) batches eligible `string?` checks. A 4,096-character input now takes 40 dispatches, including the surrounding evaluation. The original survey below measured 25.
- [x] [#654](https://github.com/getworkloop/coworker-protocol/pull/654) batches eligible `(find items pair?)` calls. For 4,096 items a miss or last match takes 45 dispatches and a first match takes 30. Other predicates keep their existing paths.
- [x] [#655](https://github.com/getworkloop/coworker-protocol/pull/655) batches eligible `(any? items pair?)` calls. At 4,096 items a miss or last match takes 45 dispatches and a first match takes 30. `bel/some` returns the original matching suffix.
- [x] [#657](https://github.com/getworkloop/coworker-protocol/pull/657) batches eligible `(all? items pair?)` calls. At 4,096 items a complete scan or last failure takes 45 dispatches and a first failure takes 30. The survey’s `symbol?` case remains separate.
- [x] [#658](https://github.com/getworkloop/coworker-protocol/pull/658) batches eligible `(filter items pair?)` calls. At 4,096 items, keeping none, half or all takes 45 dispatches. The cursor links the result in order. Other predicates retain their existing paths.
- [x] [#659](https://github.com/getworkloop/coworker-protocol/pull/659) batches eligible `(remove items 'x)` calls on non-nil symbols. At 4,096 items, removing none, half or all takes 1,049 dispatches including setup. Mixed lists, nil and custom comparisons still use ordinary evaluation.
- [x] [#668](https://github.com/getworkloop/coworker-protocol/pull/668) batches `(map items symbol?)` and aliases of the standard predicate. A 4,096-cell input takes 45 dispatches. Other callbacks and multi-list map remain separate.
- [x] [#660](https://github.com/getworkloop/coworker-protocol/pull/660) batches the compiled two-argument `bel/append` copy. A 2,048-cell prefix takes 16 dispatches including evaluation, up from nine. The final tail is shared.
- [x] [#661](https://github.com/getworkloop/coworker-protocol/pull/661) reuses unpublished cells on unchanged binary `bel/append` retries. A 2,112-cell prefix still takes 65 attempts. Native copies fell from 133,120 to 2,112.
- [ ] Investigate deep `bel/append` fallback separately. A 4,096-cell prefix still takes 107,171 dispatches. Check multi-argument calls separately.
- [x] [#663](https://github.com/getworkloop/coworker-protocol/pull/663) batches standard two-argument `bel/snoc` calls. A 2,048-cell prefix takes 31 dispatches and 2,049 takes 32. The final item stays a single element. Other arities retain their existing paths.
- [x] [#665](https://github.com/getworkloop/coworker-protocol/pull/665) batches `take` count validation and prefix copying. With a prebuilt count of 4,096, both empty and full inputs take 45 dispatches on a fresh host. The literal reader limit remains open.
- [x] [#666](https://github.com/getworkloop/coworker-protocol/pull/666) batches flat binary equality at the tagged primitive. For 32,768 symbols on a reused host, a first mismatch took 43 dispatches and a last mismatch took 170.
- [ ] Nested equality and late fallback can still run a complete comparison in one dispatch. Preserve compact values, comparison order and cycle behavior.

## Other computational work to investigate

- [ ] Prefix and membership searches including `starts-with?`, `contains?`, `bel/in`, `get` and association lists. Separate scanning from comparison cost.
- [ ] `drop`, `nth`, split and snap. Preserve shared tails and assignable locations.
- [ ] `duplicates`, `unique`, union, intersection, difference and subset checks. Split building an index from probing it. Check first-occurrence order.
- [ ] Sort and merge. Save merge position and comparison progress. Preserve stable ordering and comparator effects.
- [ ] General callbacks for find, map, filter, reduce and folds. Suspend the child evaluation and parent together. Never replay effects, exceptions or dynamic bindings.
- [ ] Arithmetic. Start with long unary scans and materialization, then comparison, addition, multiplication, division and exact or decimal conversion. Check shared constants and representation limits.
- [ ] Unicode and text. Tokenization, character-table searches, escaping, string building and the final contiguous symbol copy. Separate buffer growth from traversal.
- [ ] Data conversion. JSON parsing, printing and schema validation, nested records, wire encoding and native value conversion. Include large single strings and deeply nested inputs.

## Before, during and after evaluation

- [x] [#669](https://github.com/getworkloop/coworker-protocol/pull/669) restores a dispatch per 256 cells for `(length (quote (...)))` on a fresh host. The plain reader can leave the fold helpers cold.
- [x] Measured preparation on a local host. With a 4,096-symbol apostrophe-quoted list, a waiting read took about 71 ms when preparation ran first. Host creation separately took about 17 ms. The first turn including entry selection took 0.14 ms. The queue cannot run on the same thread during `start_evaluation`.
- [x] [#670](https://github.com/getworkloop/coworker-protocol/pull/670) lets the guarded plain reader handle apostrophe shorthand. Native and WASI checks covered depth 30–33 and 16,383–16,385 UTF-8 bytes.
- [ ] Reduce preparation time for quoted data outside the guarded reader. Larger inputs, startup image restoration and symbol input preparation remain open. The decimal literal `4096` failed before the first turn in that survey. The default planner now reads it by copying each repeated prefix separately.
- [ ] During planning, inspect macro expansion, form validation, dependency checks, binding lookups and cache rebuilds. Compare cold, warm and invalidated cases.
- [ ] During execution, inspect argument-list collection, pattern binding, nested machines, generated loops, compiled map/search shortcuts, row indexes and fallback after partial work. Start with a measured hot loop.
- [ ] At completion, inspect the REPL printer, error formatting, result serialization, trace output and profile refresh or flush. Time evaluation and delivery separately.
- [ ] On cancellation or failure, measure discarded output, long list drops, host teardown, cache cleanup and queue cancellation scans. Standalone symbol cleanup already has a model. General hosts have additional lifetime constraints.
- [ ] At the caller, check real graph reads, authorization and history scans. Verify that callers use the scheduler and poll for new work. Compare a large request beside a short one with the short request alone.

## External waits

- [ ] Streams, stdin and sockets. Park pending reads or writes and resume on readiness.
- [ ] File reads, document load, require and writes. Separate I/O from parsing and evaluation. Preserve atomic publication.
- [ ] Subprocess start, wait and output. Preserve exit status, cancellation and reaping.
- [ ] Host capabilities, remote services and embedding callbacks. Define how a pending operation completes once, fails or is cancelled. Keep evaluator ownership on its thread.

Smaller cell batches cannot interrupt a blocking OS call. Introduce a pending operation only for a demonstrated wait. Keep ready requests moving.

## Acceptance for each change

1. Reproduce the actual caller. Check whether the [planner](../README.md#who-reviews-changes) can already select a yielding path. Keep new VM mechanisms small and reusable.
2. Compare short and long inputs with one dispatch per turn. Test 255, 256, 257 and many batches where a 256-cell cursor makes sense. Use bytes, tokens or work units for other operations.
3. Submit a short request after the long operation starts. Require it to finish first. Resume the long job and verify the full result, errors, aliases, callback counts, and cancellation.
4. Check both planner and baseline modes, plus the synchronous path. Measure longest turn, short-request delay, total work and cleanup separately before making latency claims.
5. Record the PR and affected paths here. Leave other operations alone until they have evidence.

## Dispatch survey

Snapshot of [38d4174f9](https://github.com/getworkloop/coworker-protocol/commit/38d4174f95dcaf6358d41bc1fbb84bf01055d852) after #647. Each cell counts calls to `resume` with a one-dispatch budget on a fresh release host. Parsing and checking the result happen outside the count. Of 95 cases, 81 completed with the expected result, 11 reached the 50,000-dispatch probe limit and three failed during input preparation.

A flat count on a full scan is a reason to inspect the implementation. A flat count is expected for `first`. More dispatches alone tell us little about the longest turn. For example, `map` and `bel/append` both change behavior at larger sizes. Measure actual delay before setting priorities based on latency.

| Expression | 32 | 256 | 257 | 512 | 4,096 |
|---|---:|---:|---:|---:|---:|
| `(first XS)` | 15 | 15 | 15 | 15 | 15 |
| `(length XS)` | 30 | 30 | 31 | 31 | 45 |
| `(string? TXT)` | 25 | 25 | 25 | 25 | 25 |
| `(starts-with? XS XS)` | 24 | 29514 | 29628 | limit | limit |
| `(contains? XS 'z)` | 30 | 1034 | 1034 | 8227 | limit |
| `(find XS pair?)` | 30 | 30 | 30 | 30 | 30 |
| `(any? XS pair?)` | 30 | 30 | 30 | 30 | 30 |
| `(all? XS symbol?)` | 30 | 30 | 30 | 260 | limit |
| `(filter XS pair?)` | 30 | 30 | 30 | 30 | 30 |
| `(map XS symbol?)` | 30 | 30 | 30 | 30 | limit |
| `(bel/append XS '(z))` | 9 | 9 | 9 | 9 | limit |
| `(bel/snoc XS 'z)` | 24 | 24 | 24 | 24 | 35674 |
| `(= XS XS)` | 40 | 40 | 40 | 40 | 40 |
| `(unique XS)` | limit | limit | limit | limit | limit |
| `(remove XS 'x)` | 1034 | 1034 | 1034 | 1034 | 1034 |
| `(duplicates XS)` | 3736 | 3736 | 3736 | 3745 | 3745 |
| `(drop XS N)` | 30 | 30 | 30 | 1186 | input-error |
| `(nth XS N)` | 30 | 30 | 30 | 9821 | input-error |
| `(take XS N)` | 30 | 30 | 30 | 30 | input-error |

To repeat a case, use the [host turn API](README.md) with the expression above. Substitute each `XS` with a separate quoted list of N copies of the symbol `x`, `TXT` with a string of N lowercase x characters, and `N` with the decimal literal for the column. Count turns through completion, including the last turn. For example, the four-element version of the search is `(find '(x x x x) pair?)`. It should miss after checking every item.

In this survey, `input-error` means the reader reported `bootstrap evaluation depth exceeded` before the first turn for the literal `4096`. Retry with `(rbel/integer/from-text "4096")` to investigate index traversal separately. A `limit` entry has no verified result.

See the [library dispatch paths](../library.rs), [evaluation entry](../execution.rs) and [scheduling regression tests](../../rbel-host/tests/scheduling.rs).
