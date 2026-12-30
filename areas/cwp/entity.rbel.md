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
Each pin pairs a name with a numeric revision in YYYYMMDD form.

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
