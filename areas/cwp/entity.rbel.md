# Entities

An entity is a resource with a stable identity. Its type declares the
fields an app can read from a record and the relationships it can follow
to other entities. The [conversation and message definitions](entities/conversation.rbel.md)
show how a type describes both.

```rbel code
(namespace cwp)
(unless (get 'cwp/entity-columns globe identical?)
  (require "pack-composition.rbel.md"))
```

## Which fields an app receives

A projection selects the fields declared by the type and returns them
in declaration order. The runtime checks access before projecting a
record. The result omits undeclared fields. An absent optional field in the selection returns a pair with
value `nil`. A missing required field or a value of the wrong type raises `invalid-entity-field`.

```rbel code
(define-function project--entity-fields (data definition)
  (with (result nil)
    (each field (record/get definition 'fields)
      (with ((key kind) field entry (get key data))
        (if entry
            (do (unless (and (= (length entry) 2) (cwp/valid-field? kind (second entry)))
                  (error 'invalid-entity-field))
                (bel/push entry result))
            (cwp/optional-field? kind) (bel/push (list key nil) result)
            (error 'invalid-entity-field))))
    (reverse result)))
(export project--entity-fields)
```

This calendar entry stores a title and a reminder. Its type declares
only the title, so the projection leaves out the reminder.

```rbel example=entity-field-projection
(cwp/project--entity-fields '((reminder "Noon") (title "Planning"))
                            '((fields ((title text)))))
=> ((title "Planning"))
```

A selection lists only authorized fields. A false flag and an unset
note both have a value of `nil`. The selection excludes the private tag.

```rbel example=entity-optional-selection
(cwp/project--entity-fields '((paid nil) (tag "internal"))
                            '((fields ((paid boolean) (note (optional text))))))
=> ((paid nil) (note nil))

(try reason (cwp/project--entity-fields nil '((fields ((paid boolean))))) reason 'unexpected)
=> invalid-entity-field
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
A type is an entity. Its current address is `cwp://<type-uuidv7>`. Its
immutable definition address is `cwp://<type-uuidv7>@<revision-uuidv7>`.
The planning pack checks these values
into source once. Installing the pack in a second graph or rebuilding
its i2 operations preserves both addresses.

```lisp
((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece)
 (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73a883f42ece@01a2c7e6-dd36-7683-8cbe-73a9647f760d))
```

The `type_ref` stays with the logical task. Each new publication gets
a fresh `definition_ref`. Graph-local authors supply the same two refs
when registering a declaration. The graph saves them in the log.
The publisher, alias and local storage kind are metadata.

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
becomes a list of exact definition refs. Hosted UUID refs remain identities. Loader
paths remain strings, as in `(require "~cwp")`. The resolver never loads a
module or evaluates a name.

A compiled schema exposes `bindings` as triples of publisher, alias and
`type_ref`. An alias defaults to the local kind. Use `unbind` with the
exact old triple and supply a new binding to rename a type. The resolver
follows the selected type to its current `pin`. The `definitions` table
indexes the immutable declarations by `definition_ref`.

Publish a revision by supplying a declaration under the same local kind
and a `replaces` entry mapping that kind to the expected old definition
ref. A stale selection or conflicting UUID reuse aborts the checkpoint.
A record keeps the same local reference, such as `(alpha task 9)`, and
a fifth storage field carries only `definition_ref`. CWR looks up the
immutable definition to derive `type_ref`, then checks the local storage
kind. Missing definitions and mismatched types fail before publication.
Edits preserve the record's definition. Newly created tasks use the selected publication. Changing an
installed policy or migrating records needs a separate migration.
The [planning checks](../../projects/cwp-launch/examples/projects/test-pins.rbel.md)
exercise both revisions together.

## Upgrade a date-based graph

The reader rejects dates, symbolic triples and standalone revision UUIDs
as definition pins. Keep the previous reader and original pack for an
existing log. For previous pairs, verify the type and revision against
the original declaration and combine them into one `cwp://type@revision`
ref per instance, endpoint and compiled dependency. Recover missing
declarations before import. Export under the original reader and map
each old type to a stable UUID and each revision to a distinct UUID, preserving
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

## Entity addresses

`cwp/parse--entity-ref` takes an address symbol. A bare UUIDv7 selects
the current entity. Adding `@<revision-uuidv7>` selects one revision.
A path names exposed fields, including hyphenated names like
`remaining-count`. Parsing grants no access. The caller must
resolve the address in its authorized graph.

The [TeamWorkloop graph parser](../../projects/teamworkloop/graph_ref.ts)
continues to handle `graph@checkpoint/collection/key` separately. This
parser rejects UUID path segments, empty segments and fragments. It
does not interpret a checkpoint as an entity revision.

```rbel code
(define-function path-field? (text)
  (and text (contains? "abcdefghijklmnopqrstuvwxyz" (first text))
       (not (and (= (length text) 36)
                 (= (map (bel/tokens text \-) length) '(8 4 4 4 12))))
       (all? text (function (c) (contains? "abcdefghijklmnopqrstuvwxyz_0123456789-" c)))))

(define-function parse--entity-ref (value)
  (unless (and value (symbol? value)) (error 'invalid-entity-ref))
  (with (text (symbol-to-text value)
         qualified (identical? (first (drop text 42)) \@)
         size (if qualified 79 42)
         root (text-to-symbol (take text size))
         suffix (drop text size) fields (bel/tokens suffix \/))
    (unless (and (if qualified (cwp/publication-ref? root)
                     (and (starts-with? text "cwp://") (cwp/uuidv7? (drop (take text 42) 6))))
                 (all? fields path-field?)
                 (= suffix (apply append (map fields (function (field) (append "/" field))))))
      (error 'invalid-entity-ref))
    (record/create 'entity_ref (if qualified (cwp/revision-owner root) root)
                   'revision_ref (when qualified root)
                   'path (map fields text-to-symbol))))
(export parse--entity-ref)
```
