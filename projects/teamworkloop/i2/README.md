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
