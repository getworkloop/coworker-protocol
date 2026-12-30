# Entities

An entity is a resource with a stable identity. Its type declares the
fields an app can read from a record and the relationships it can follow
to other entities. The [conversation and message definitions](entities/conversation.rbel.md)
show how a type describes both.

```rbel code
(namespace cwp)
```

## Which fields an app receives

A projection selects the fields declared by the type and returns them
in declaration order. The runtime checks access before projecting a
record. The result omits undeclared fields. A missing declared field
or a value of the wrong type raises `invalid-entity-field`.

```rbel code
(define-function project--entity-fields (data definition)
  (map (record/get definition 'fields)
    (function ((key kind))
      (with (entry (get key data) value (and entry (second entry)))
        (unless (and entry (= (length entry) 2)
                     (if (identical? kind 'symbol) (and value (symbol? value))
                         (identical? kind 'text) (string? value)))
          (error 'invalid-entity-field))
        (list key value)))))
(export project--entity-fields)
```

This calendar entry stores a title and a reminder. Its type declares
only the title, so the projection leaves out the reminder.

```rbel example=entity-field-projection
(cwp/project--entity-fields '((reminder "Noon") (title "Planning"))
                            '((fields ((title text)))))
=> ((title "Planning"))
```

## How entities connect

The [planning example](entity-path.rbel.md) follows links from a meeting
request to the team objective. It checks that everyone who will see
the path can read every entity and link along it.

## Entity schemas

CWP defines how to declare types. Independent packs and individual graphs
own their definitions. A pack supplies an optional `entity_schema` through
[composition](pack-composition.rbel.md#entity-definitions). An authorized
graph member can also declare a schema directly in a running graph.
That declaration belongs to the graph and travels with its checkpoints.
It requires no change to the pack or the protocol.

An entity schema groups the declarations a runtime uses to index a graph.
A pin such as `(task (planning task original))` pairs a permanent resource
kind with a definition ref. The publisher and logical key `(planning task)`
identify the type across revisions. The publisher assigns a symbolic
revision once and checks it into the pack. A graph-local author uses the
graph ref as publisher and saves the declaration in a checkpoint.
Each graph reserves the kind for that ref forever. A second publication
could use `(task_next (planning task expanded))`. A different publisher
can expose the same short name using `(ticket (support task original))`.
The kind in a record ref such as `(alpha task 9)` selects its exact
definition through this immutable mapping.

- `types` is a record keyed by type name. Each definition has a `pin` and
  a `fields` record mapping projected field names to value kinds.
- `relationships` is a list of declarations. Each has its own `pin`.
  Its `from` and `to` pins identify definitions in `types`. The field named
  by `ordered-many` holds an ordered list of target references on the source.
  The field named by `inverse-one` holds one source reference on each target.

The [project schema](../../projects/cwp-launch/examples/projects/pack.rbel.md) and
[conversation schema](entities/conversation.rbel.md#conversation-schema)
use the same contract. The declarations supply the names of both link
fields, which are separate from the fields an app receives in a projection.

## Resolve names before publication

Quote a standalone namespace symbol such as `'~task`. Inside quoted
data, write `'(ref ~coworker)`. A relationship can say
`'from '~project 'to '~task`. An optional `depends` list on a type can
name other types the same way. The publisher supplies the local scope.
`'~planning/task` selects a publisher, and `'~@/types/task` searches
the graph root. A missing name or multiple candidates fail resolution.
A dependency such as `(depends ((ref ~project)))` in a quoted declaration
becomes a list of exact pins. Hosted UUID refs remain identities. Loader
paths remain strings, as in `(require "~cwp")`. The resolver never loads a
module or evaluates a name.

A compiled schema exposes `bindings` as triples of publisher, alias and
pin. By default the alias is the logical key. Supply explicit bindings
to rename it. A registration's `unbind` list must match existing triples
exactly. A stale removal aborts publication. The [planning checks](../../projects/cwp-launch/examples/projects/test-pins.rbel.md)
show a new revision, a rename and a query that still uses the original
pins. New code can pass the resolved kind to `cwr/create--ref`.
Each kind has its own record key space. Moving a record to another
publication requires an explicit migration.

## Upgrade a date-based graph

This experimental format rejects numeric pins. Keep the previous reader
and original pack for an existing log. Export under that reader and map
each old pack, kind and date to a reviewed definition ref, preserving
the old kind for its records. Rewrite endpoints and dependencies with
the same table and regenerate i2 operations. Import into a fresh log and
compare projections and access checks before switching. If two definitions
shared a date, recover their source declarations before assigning refs.
There is no automatic date conversion. New graph logs include the initial
compiled schema in their header and frozen registrations in the changes.

## Read and write policies

A type can include a `policy` record. Its presence closes generic writes,
including creation, changes to readers and relationship moves. Omit it
for the original audience-based behavior. Both endpoints of a link must
use the same policy mode.

* `read` is required. The rule `readers` accepts the stored audience.
  A nonempty list of symbol fields accepts readers whose session actor
  matches at least one field. Both rules still require a read grant.
* `fields` maps scalar names to additional rules. Other declared fields
  inherit the row rule. Undeclared data stays private.
* `links` maps relationship names to additional rules. Both endpoints
  must allow the link. Missing rules deny traversal. Historical reads
  require access at the selected checkpoint and today.
* `mutations` maps action names to the contracts below. Omit it for
  a read-only type.

### Named mutations

[Planning](../../projects/cwp-launch/examples/projects/pack.rbel.md#shared-assignments)
defines the following update inside the task policy.

```lisp
(assign ((mode update) (allow (manager)) (input ((to participant)))
         (require ((status ready)))
         (set ((assignee (input to)) (status (constant assigned))))))
```

The caller needs the named capability in addition to `write-entities`
and `read-resource`. CWR uses the current session and checks `allow`
against the original row. Each `require` entry tests a scalar for equality.
The exact input record can contain `text`, `symbol` and `participant`
values. A participant must be bound to this graph and in the row audience.

Each `set` entry assigns one declared field from `(input key)`,
`(constant value)` or `(session actor)`. The schema accepts no executable
predicates or handlers. A `create` mutation uses `(allow readers)`, has no
preconditions, supplies every field and creates a private row for the
caller. Neither mode can edit links or readers. Hosts can seed shared
rows with the trusted writer. See the [runtime API](../cwr/entity-index.rbel.md#invoke-a-mutation)
and [session tests](../../projects/cwp-launch/examples/projects/test-policy.rbel.md).
