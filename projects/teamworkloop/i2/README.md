# Desktop queries

Run `./build.sh` here to build the pinned i2 compiler with the RBEL
backend. Run `python3 generate.py` to update the marked sections in chat
and cwr, or add `--check` to detect drift. Commit both generated sections
so the host needs no compiler at runtime.

The backend accepts the single typed projection in src. The connection
supplies the authenticated member and the store resolves the authorized
source. Desktop sends a receipt and thread number. The response carries a
status and a JSON record string on success. Unsupported clients continue to
use history. Run `deno run -A test_thread_source.ts` from teamworkloop.

The same compiler also lowers the page selection in page/src. Generate
and check all operations together. See [Active conversation v1](live-queries.md)
for one-shot history and the opt-in live prototype.

For a fresh Desktop reset the background reader runs the parameterless
selection in sidebar/src. The host supplies the authenticated member and the
reader supplies its capabilities. The generated response shares one visible
directory across the catalog and history index at the pinned position.
The host checks that position again before publishing. Serial fallback and
attention reads retain their standalone operations.

## Graph-authored views

The [RBel frontend](views.rbel.md) compiles local view records against
a published CWP schema. Pass the resulting plan to `i2/read--view` or
`i2/subscribe--view` with the reader’s session and grants. Run the
[project and task examples](../../../areas/cwp/memos/task-views.rbel.md)
and compiler checks from the repository root.

```sh
coworkers/bin/rbel test --dir areas/cwp/memos task-views compiled-view-composition compiled-view-errors
```

## Entity queries

From the repository root, build the compiler and run the first example
against the [independent pack](../../cwp-launch/examples/projects/pack.rbel.md).

```sh
projects/teamworkloop/i2/build.sh
python3 projects/teamworkloop/i2/generate.py --check
coworkers/bin/rbel test --dir projects/teamworkloop/i2/planning i2-planning
coworkers/bin/rbel test --dir projects/teamworkloop/i2/managed i2-mutations
```

[Schema derivation](schema.rbel.md) writes disposable i2 types and root
fields in `planning/src`. The compiler checks [the selection](planning/src/query.ts)
and emits `src/__isograph/query.rbel` under that project. Generation embeds
the values as quoted data in [a shared library](planning/operations.rbel.md).
Run without `--check` to refresh it. A graph can supply the same value
directly to [CWR](../../../areas/cwr/entity-query.rbel.md). Keep the session
and grants outside the value.

This slice accepts one unaliased selection per root operation, integer keys,
direct scalar selections and nested links. Names must be ASCII identifiers.
The index decides visibility and ordering. The query depends on the selected
field kinds, exact definition refs and link shapes. Each generated pin
is a single `cwp://type-uuidv7@revision-uuidv7` symbol. Regenerate after
publishing a definition to target it. Previously compiled selections
continue to identify the earlier publication.

## Named mutations

The managed pack adds typed inputs to the generated i2 surface. The
[managed client](managed/src/operations.ts) selects the fields to return
from each change. A single operation produces a single value. Multiple
operations produce a record keyed by their root field names.

The [assignment example](managed/test-query.rbel.md) binds the caller's
`recipient` parameter to the declared `to` input. CWR checks the selected
type revision, mode and input signature before calling `cwr/mutate--entity`.
Only the graph determines the actor, current permissions, transition and
effects. The response includes the invocation reference and the visible
fields from a new view of the committed entity.

## Demand from RBel components

The [component compiler](demand.rbel.md) and [CWR writer](../../../areas/cwr/demand.rbel.md)
run the [task kitchen sink](../../../areas/cwp/memos/task-components.rbel.md)
directly. They are an opt-in local RBel path. Desktop's generated
operations, TypeScript transport and browser history are unchanged.

From the repository root, run the [integration checks](../../../areas/cwp/memos/test-demand.rbel.md)
and the [same-graph benchmark](../../../areas/cwp/memos/benchmark-demand.rbel.md).

```sh
coworkers/bin/rbel test --dir areas/cwp/memos static-plans static-unseen static-boundaries static-diagnostics static-typed-inputs
coworkers/bin/rbel test --dir areas/cwp/memos component-demand demand-layouts demand-window demand-authorization demand-stable-project demand-navigation
coworkers/bin/rbel --benchmark areas/cwp/memos/benchmark-demand.rbel.md
```

Compile once from component syntax and a published schema. The
[discovery pass](discovery.rbel.md) inspects already loaded lexical
closures. It never calls the input component or requires example rows.
A parameter such as `(task ~task)` identifies the expected entity.
The compiler checks it against the published relationship target.
Passing a component as a value specializes the selection at each call.
Scalar annotations document the input contract. Module loading itself
still executes ordinary top-level RBel.

Pass schema, scope, entity, collection bindings and component to
`i2/compile--demand`, `i2/compile--disclosures` or `i2/compile--mapped`.
These calls replace the old signatures that took samples and state.
A navigation detail uses the additional symbol `'detail`. Each binding
is `(alias (ordered-many row-predicate owner-guard))`. A positive
owner equality in the component can supply the guard directly.

The [plan checks](../../../areas/cwp/memos/test-discovery.rbel.md)
vary the row body with the same typed input and reject a project row
used for tasks. The page selects project name,
standard backlog (summary, assignee, status, available), compact
completed rows (summary, status), and independent expansion gates
on the disclosure page. Pending is local. The Release example could
never reveal a branch guarded by the name Acme Labs. The live
authorization check watches just the owner until that rename.

Bind an authorized session
and a root identity at activation. Retain the returned lease while its
consumer exists. Local events change the requested windows. A deferred
continuation can run after the first paint and becomes inert on a later
activation or release. All demanded branches read one writer checkpoint.
One slot per active root handles both the header and its branch watches.
Shared consumers use the same session scope. An unchanged projection
suppresses delivery while the lease exposes current revision metadata.

### What the measurements mean

On the shared eight-task graph, the named page supplies the potential
branches. Both paths render the same mounted disclosure tree. The eager
case walks both partitions completely before slicing. Each partition
checks the same ordered relationship, so eight tasks cost sixteen
candidate checks. The mounted case stops after finding two open tasks
behind a completed task. Counts include the root lookup and every
physical child lookup. An authorized entry doubles as projection input.
Policy checks on the stored row can inspect roles including assignee
even for compact rows. Only standard rows project that field and compute
action hints. No participant directory is read.

| Work per activation | Eager | Mounted |
| --- | ---: | ---: |
| Root lookups | 1 | 1 |
| Relationship walks | 2 | 1 |
| Candidate lookups / predicate evaluations | 16 / 16 | 3 / 3 |
| Rows projected | 8 | 2 |
| Assignee / action projections | 7 / 7 | 2 / 2 |
| Writer slots opened / released | 1 / 1 | 1 / 1 |
| Seconds per call in one baseline run | 1.176 | 0.380 |

With `RBEL_BUILD_MODE=baseline`, the native benchmark averages three calls after a correctness check.
The timed region includes registration, delivery, drawing, assertions
and cancellation. Compilation and graph creation are outside it.
Times vary with machine load. The counters measure CWR operations in
memory, excluding mutation validation, index maintenance and static compilation.

### Boundaries

- The analyzer handles lexical functions, simple parameters, let and
  with, record/get, quoted and quasiquoted configs, if and when,
  map, named renderables, positional children and the reader's expanded
  disclosure declaration. Scalar alternatives are unioned per active
  row. CWR currently projects one field list per branch. A branch can
  require one positive owner equality and independent expansion keys.
  Unsupported conditions, conflicting paths, computed field names
  without a static value, dynamic callbacks, recursion and effectful
  forms fail compilation. The analyzer assumes the standard library
  vocabulary and reader closure format. Nested splicing, arbitrary
  macros and dynamic global lookup are outside this subset.
- The host supplies deferral and window sizes at activation. Syntax
  determines which collections may be requested. CWR still checks
  session, grants, row and column visibility and relationship pins.
  Aggregate dependencies still use ordinary entity queries.
- The local layout pass handles independent boolean disclosures, one
  collection level and single-row detail. Ordered windows count visible
  matches from the newest end. Selective predicates or deep offsets may
  inspect every candidate. Equal windows share work. Partially overlapping
  windows can repeat checks.
- The host provides the ordered root identities and schedules deferred
  continuations. History retains presentation state. The test drives
  in-process Back and Forward, without a browser. The writer rechecks
  authorization on activation and commits. An external grant change
  alone does not schedule a commit. Snapshot worker batches fall back
  to the serial writer while a demand slot is present.
- A participant label uses the visible local identifier. Pending state
  belongs to the caller. Action hints support the example's role and
  transition guards. CWR still authorizes the actual mutation and inputs.
