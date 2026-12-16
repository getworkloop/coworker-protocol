# Execution planner

Part of [RBel performance](../../INTENT.md).

## Purpose

Let programmers divide their work into functions that make the program
easy to understand. RBel should plan the computation across those boundaries.
Extracting a helper or writing a new abstraction should leave the same
efficient ways to run the program available.

See [Profile-guided execution in RBel](../../../../../memos/rbel-profile-guided-execution.md)
for how to measure the native planner alongside LLVM PGO.

## Moving planning decisions into RBel

The goal is to add useful optimizations by changing RBel alone. RBel
chooses a strategy. Rust supplies reusable operations, checks that the
plan is still valid and falls back to ordinary evaluation when needed.

For every phase, check [observable behavior](#when-a-plan-is-valid)
against ordinary evaluation. Confirm that the rule runs, then time the
unchanged application with diagnostics off and the same compiler profile.
Count planning time in the result. Look for a gain that exceeds run-to-run
variation across repeated comparisons. Include a case where the rule
should decline and check what that decision costs.

### 1. Discover what RBel needs

Start here. In the [four-way benchmark](FOUR-WAY.md), only the synthetic
control built an index. Count repeated scans in Echo record searches and
Text Adventuring assembly, including searches the current rule never sees.
Rank them by cells visited and check which inputs stay stable.

Prototype a promising rule in Rust. If it speeds up the application,
move the decision into RBel and measure again. Repeat until the native
operations are useful beyond the first rule.

**Exit when** an RBel rule retains a measurable application gain over
planning disabled, and a second, distinct opportunity can be expressed
using the same native operations. Compare the Rust and RBel versions
on the same inputs to show the cost of moving the decision.

### 2. Write new rules in RBel first

Implement the next rule directly in RBel. Extend Rust only when a
missing operation prevents the planner from using a useful strategy.

**Exit when** a new rule improves an unchanged application with no Rust
changes. Disable just that rule and verify that the gain disappears.

### 3. Let the planner optimize itself

Profile the RBel planner as an ordinary program. Start it with planning
disabled, then use an existing rule to reduce work in the planner itself.

**Exit when** the planner starts from ordinary evaluation, finishes
without recursively invoking itself indefinitely, and makes the same
decisions on the same inputs. Show lower planning time and a net
application gain compared with running the same planner unoptimized,
including startup.

## Native comparison

Run the [four-way benchmark](FOUR-WAY.md) to check activation and cost on unchanged programs.

The [native launcher](../../../../../coworkers/rbel-bootstrap/README.md#profile-guided-builds)
selects `combined` by default. Compare it with `pgo` to isolate the planner
in a profile-guided binary, or compare `planner` with `baseline` without
LLVM PGO. The native rule handles one captured symbol list per guarded
conjunction. Since the traversal stops at the first successful row, the
number of remaining probes is unknown. The initial heuristic waits until
scans have visited twice the 64-cell limit before building an index.
The Python experiments below explore a wider range of computations.

## First experiment

Find the first ten distinct email addresses of active employees who were
invited and have not declined. Keep the order in which those addresses
first appear among active employees.

```lisp
(pipeline employees
  (filter active?)
  (map email)
  (intersection invited)
  (difference declined)
  (take 10))
```

The last line changes how much work the earlier steps may need to do.
If ten qualifying addresses appear near the beginning, a single pass
could stop there without building intermediate lists. If matches are
rare, the same program might examine every employee. In that case,
indexing invitations and declines could pay for itself.

Write a second version with a user-defined eligibility predicate and
a recursive search. Can RBel discover the same opportunities in both
versions from how values are produced and used? Function names alone
cannot establish what a computation does.

## When a plan is valid

A later call to `email` might raise an error that ordinary evaluation
would report even after finding ten matches. A single pass might also
interleave effects that the original program performs in separate stages.
Only skip or reorder work when RBel can establish that the change
preserves observable behavior, including equality, identity, order and
termination. If mutation or redefinition breaks an assumption, fall back
to ordinary evaluation before behavior can diverge.

## Success

- Show both versions making the same work disappear across function
  boundaries. Compare each with its own ordinary evaluation, including
  duplicate addresses, fewer than ten matches, late errors and effects.
- Vary the workload while keeping the source fixed. Show when scanning
  wins and when indexing pays. Explain each choice with predicted and
  measured costs, including planning time, records visited, memory and
  index maintenance.
- Test how far the approach carries over to [Echo’s inbox search](../../../../../projects/rbel-performance/echo-performance.md)
  with Echo and CWR unchanged. Check whether the planner can avoid
  revisiting completed requests while still returning the oldest eligible
  request as completions and access change.

## Running the first experiment

[Three RBel programs](addresses.rbel.md) isolate the first part of the
problem. They read an ordered list of active flags and address symbols,
keep active rows, and return up to ten addresses including repeats.
This leaves membership and deduplication for a later experiment.

From this directory in the repository development shell, use Python 3.10
or newer to print the plans and run the checks.

```sh
RBEL_BUILD_MODE=baseline python3 experiment.py
RBEL_BUILD_MODE=baseline python3 test_experiment.py -v
```

The [analyzer](experiment.py) reads closed definitions from a fresh RBel
process. RBel expands the pipeline. The analyzer substitutes arguments
through helper calls and recognizes two recursive patterns by how they
consume a list and update the remaining count. It takes the meanings of
single-list `bel/map`, `bel/first`, arithmetic and pair operations as given.
Each program yields the same ordered plan.

```text
take 10
  project address
    select flag
      input
```

The [checks](test_experiment.py) run the original programs on four inputs
and separately vary the loaded forms to test recognition. The plan describes
the result for finite, well-formed rows and the fixed bindings in this example.
It cannot authorize skipping calls in arbitrary RBel programs. The interpreter
still executes the original source.

## Broader corpus

The [programs](corpus.rbel.md) and [behavior examples](test-corpus.rbel.md)
give the planner seven questions with three implementations apiece. Run
the examples from the repository root in the development shell.

```sh
RBEL_BUILD_MODE=baseline coworkers/bin/rbel test --dir areas/rbel/performance/projects/execution-planner
```

Each row has a case that distinguishes a valid shortcut from a change in
behavior. The examples check ordinary RBel results before any planner runs.

| Question | Implementations | What a plan must preserve |
| --- | --- | --- |
| First ten active addresses | Pipeline, helpers, recursive search | Count matches, including repeated addresses. |
| Shared members | Ordered intersection, filter then deduplicate, recursive scan | Keep the first left object even when an equal right object exists. |
| Department counts | Count per key, fold, recursive tally | Count repeats and emit groups in first-seen order. |
| Employee offices | Map and append, right fold, nested recursion | Keep every matching pair in employee then office order. Missing keys produce no pairs. |
| Top five | Full sort, bounded insertion, recursive ranking | A late high score displaces the last tied player. |
| Reachable nodes | Successive frontiers, queue, handwritten queue and lookup | Visit each node once in breadth-first order through cycles and shared paths. |
| Oldest open request | Find, filter then first, recursive search | The same list yields A, B, no result, then A as its rows change through aliases. |

### Ordered lookup

The [lookup analyzer](lookup.py) follows closed helpers and single-argument
callbacks through the corpus. It recognizes lookups in eleven definitions
across five workloads. Run it from this directory in the development shell.

```sh
RBEL_BUILD_MODE=baseline python3 lookup.py
RBEL_BUILD_MODE=baseline python3 -B -m unittest -v test_lookup test_experiment
```

A lookup describes which list to search, which part of each candidate to
compare, the comparison (`=` or `id`), the value sought, the result needed,
and how far the original predicate runs. Arguments and enclosing rows are
numbered from zero. For example, in the office join, the department of
the outer row supplies the key for the search in argument 1. Row 0
denotes the current employee and row 1 denotes the current office.

| Caller | Result needed | Original predicate visits |
| --- | --- | --- |
| Intersection | Whether a match exists in the right list. Emit the original left item. | Through the first match |
| Department counts | Number of matching employees, including repeated rows | All rows |
| Office join | Every matching office, in order, including duplicates | All rows per employee |
| Graph neighbors | First matching adjacency row, then read its tail | Through the first match |
| Oldest open request | First open row, then read its name | Through the first match for search and recursion, all rows for filter followed by first |

The graph search and its recursive counterpart yield the same plan.
The two intersection variants share a membership check but deduplicate at
different points. The surrounding operations retain that distinction.
Outside a truth test, `bel/mem` can expose the original list suffix.

The [recognition tests](test_lookup.py) check the derived structure.
The analyzer assumes fixed library operations and well-formed inputs.
It handles the neighbor lookup inside graph traversal and the query inside
a changing history. It does not plan the whole traversal, track mutations,
or modify the RBel interpreter. A list can change through an alias between calls.

### Competing physical plans

[The Python experiment](physical.py) takes a computation with one recognized
lookup over a fixed argument. It runs the surrounding maps, filters,
projections and deduplication with three strategies.

- A scan visits rows in source order for each probe. It honors the
  original stopping rule even when the caller only needs one match.
- An index reads the source on the first probe and serves subsequent
  probes during this call. It records membership, the first original row,
  an ordered bucket of every matching row, or a count. No probes means
  no build. Each new call starts fresh.
- The adaptive plan estimates the remaining work before each probe. It
  can switch from scanning to a single index for the rest of the call.
  It never repeats a completed probe.

Both indexing strategies require an explicit assumption that the lookup
is pure and total on this input. The examples use fixed definitions,
immutable proper lists and symbols. A general planner would have to
establish those conditions before skipping or adding visits. The Python
model keeps the original row objects but does not model shared list tails
or arbitrary Bel values.

From this directory run the comparison and [checks](test_physical.py).

```sh
RBEL_BUILD_MODE=baseline python3 -B physical.py
RBEL_BUILD_MODE=baseline python3 -B -m unittest -v test_physical
```

Times are medians of seven batches of five Python executions. Each call
includes index construction and the surrounding work. Recognition and
interpreter startup are outside the timing boundary. The counters show
probe count, source rows scanned or indexed, and distinct keys retained.

With 1,024 distinct keys, eight probes for the first eight keys visited
36 rows in total. Eight probes for the last eight keys visited 8,164.
Both index builds read 1,024 rows. Scanning won the first comparison and
indexing won the second. The input sizes alone cannot distinguish these
workloads. The adaptive plan uses the depth of recent searches to distinguish them.

### How the adaptive plan decides

For these computations each item left in the enclosing map or filter
means one more probe, including the current one. Count the actual items
after earlier operations such as deduplication. A standalone lookup has
one probe. Full scans have known depth. For searches that can stop early,
scan once, then give each new observation half the weight and the previous
estimate the other half.

Compare two estimates in units of work equivalent to visiting a row.

- Scanning costs estimated depth times remaining probes.
- Indexing costs 1.5 times the source length plus one per remaining probe.

These weights are experimental. They approximate the extra work of inserting
keys and probing the table. They do not model memory pressure or key size.
Keep scanning on ties. The report shows the last comparison and the
one-based probe where indexing began. No observations survive a call.

With eight early matches followed by eight late ones, the first late
match changes the estimate. Probe ten builds the index. The opposite
change can fool the estimate. A single late match followed by seven early
ones triggers a build on probe two that a scan would have avoided.
Gradually increasing depth can also fool it. For the first 64 consecutive
keys it keeps scanning, even though building an index at the beginning
would have been faster in the Python experiment.

### Independent checks

Keep these existing RBel programs out of rule development. Run them as
holdouts after choosing the representation. Check that a proposed plan
actually handles each case before counting it as coverage. A passing
fallback establishes behavior only.

```sh
RBEL_BUILD_MODE=baseline coworkers/bin/rbel test \
  gets-entry-identity \
  compact-equality-is-used-in-callbacks-and-collections \
  captured-callback-error-replays-public-handler-once
```
