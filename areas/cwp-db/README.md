# CWP-DB

A host opens one local SQLite database and gives an RBel document a
`cwp-db` capability. Use only trusted documents. The capability gives
read and write access to the entire graph. CWR handles participant access.

From the repository development shell, run

```sh
sh areas/cwp-db/build.sh
cargo test --locked --manifest-path areas/cwp-db/Cargo.toml --target-dir tmp/db-target
python3 areas/cwp-db/test.py
```

Save this example as `tmp/example.rbel.md` and run
`tmp/cwp-db tmp/example.sqlite tmp/example.rbel.md` on a fresh database.

```rbel code=write-and-read
(namespace nil)
(def graph (request) (rbel/capability "cwp-db" request))
(set created (graph '(object ("op" "batch") ("records" (array
  (object ("ref" "cwp://demo/a") ("kind" "note") ("props" (object ("text" "Hello")))))))))
(rbel/write-text (rbel/json (list 'encode
  (graph '(object ("op" "get") ("ref" "cwp://demo/a"))))) rbel/stdout)
```

## Operations

- `batch` commits the `records` array together and returns their new revisions.
  Supply a CWP `ref`, a `kind` and optional object `props` for each node.
  An edge also has `source`, `target` and an optional integer `position`.
  Each source, kind and target triple identifies one relationship.
  Omit `expected` for creation. To replace properties or change position,
  supply the existing revision as `expected`. A conflict rolls back the batch.
- `get` returns a record by `ref`, or null. `nodes` lists nodes, optionally
  filtered by `kind`.
- `edges` accepts `ref` and `kind`. Set `incoming` to true for reverse traversal.
  Results sort by position, then local reference ID. Use `limit` and `offset`
  to page within a stable graph.

The [schema](src/schema.sql) adapts the reference bindings, JSONB properties
and directional indexes from Workloop's cwpdb. IDs stay inside one database.
The store retains the current revision. This is a new format and does not
open existing Workloop databases. Keep the database and its WAL on one host.
The [two-process test](test.py) measures write and traversal time and file
size after closing both clients.
