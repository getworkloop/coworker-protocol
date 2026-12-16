# Execution planner

Part of [RBel performance](../../INTENT.md).

## Purpose

Let programmers divide their work into functions that make the program
easy to understand. RBel should plan the computation across those boundaries.
Extracting a helper or writing a new abstraction should leave the same
efficient ways to run the program available.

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
RBEL_BUILD_MODE=no-pgo python3 experiment.py
RBEL_BUILD_MODE=no-pgo python3 test_experiment.py -v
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
