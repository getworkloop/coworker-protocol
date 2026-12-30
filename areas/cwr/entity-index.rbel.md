# Entity indexes

Entity indexes follow the [types and relationships](../cwp/entity.rbel.md#entity-schemas)
that a pack supplies in `entity_schema`. An authorized graph member can
also register definitions with `(cwr/define--entities session schema grants)`.
A trusted fixture can pass the same schema to `cwr/initialize--graph`. Each type owns a tree of current versions.
A relationship names an ordered field on the source and a single
parent on the target. Use the first element of its pin as the name.

```rbel code
(namespace cwr)
(require "~cwr")
(require "~@/areas/cwp/entity.rbel.md")
```

## Read a page

The trusted writer calls `(cwr/commit--entities graph rows)` with
`(ref data readers)` triples. A complete list replaces an ordered field.
The value `(append-link ref)` adds one reference to the previous list.

Open a view with `(cwr/open--entity-index session grants)`. Call
`(view 'read ref)` for projected fields, `(view 'incoming ref name)`
for the parent or `(view 'outgoing ref name)` for all children.
`(view 'latest ref name 32)` returns up to 32 visible children in
posting order. A commit expires earlier views.

## Register a type

A graph can start without any entity declarations. Lee uses the
`define-entities` grant to add a local type. Sam would need the same
grant to add another type. The [registration checks](test-entity-index.rbel.md#define-a-type-in-one-graph)
exercise both roles and replay the saved definition.

```rbel example=entity-label
(do
  (set labels (cwr/initialize--graph
    '((ref local) (runtime_ref here) (bindings ((lee app)))
      (grants ((register lee (define-entities)))))))
  (cwr/define--entities (cwr/open--session labels 'lee)
    '((types ((label ((pin (label 20270101)) (fields ((title text)))))))
      (relationships nil)) '(register)))
=> 1
```

## Write a batch

The `write-entities` grant allows creation and updates to readable rows.
Validate the entire batch before publishing a checkpoint. A caller can
remove their own read access.

```rbel code
(define-function write--entities (session rows grants)
  (with ((actor graph) (cwr/authorize--operation session 'write-entities grants)
         plan (cwr/entity-plan (cwr/get--graph-state graph))
         pending rows)
    (while pending
      (with ((ref data readers) (bel/pop pending)
             prior (first (cwr/latest-entry graph ref))
             definition (and (cwr/local-reference? ref (record/get (first graph) 'ref))
                             (record/get (first plan) (second ref))))
        (unless definition (error 'unknown-entity-type))
        (unless (and (record? data) (list? readers)) (error 'invalid-entity-row))
        (when (and prior (not (contains? (third prior) actor))) (error 'permission-denied))
        (cwp/project--entity-fields data definition)))
    (cwr/commit--entities graph rows)))
(export write--entities)
```

## Check both ends

A newer version can remove access. The identity tree selects it before
the reader check so an older visible version cannot reappear. A parent
must list the child and the child must point to that parent.

```rbel code
(define-function visible-entry (graph actor ref kind)
  (when (and (cwr/local-reference? ref (record/get (first graph) 'ref))
             (identical? (second ref) kind))
    (let entry (cwr/latest-entry graph ref)
      (when (and entry (contains? (third (first entry)) actor)) entry))))

(define-function find--parent (graph actor ref entry link)
  (when (identical? (second ref) (first (record/get link 'to)))
    (with (parent (record/get (third entry) (record/get link 'inverse-one))
           source (visible-entry graph actor parent (first (record/get link 'from)))
           links (record/get (second source) (record/get link 'ordered-many)))
      (when (and source (cwr/find--entry (second links) (cwr/key-path (third ref))))
        parent))))
```

An ordered page starts at the newest child. Each readable reference
goes to the front of the answer. A hidden child consumes no page slot.

```rbel code
(define-function collect--children (graph actor ref entry link remaining)
  (when (identical? (second ref) (first (record/get link 'from)))
    (with (pending (first (record/get (second entry) (record/get link 'ordered-many)))
           target (first (record/get link 'to)) inverse (record/get link 'inverse-one)
           results nil)
      (while (and pending (or (not remaining) (> remaining 0)))
        (with (key (bel/pop pending) child (visible-entry graph actor key target))
          (when (and child (= ref (record/get (third child) inverse)))
            (bel/push key results)
            (when remaining (set remaining (- remaining 1))))))
      results)))

(define-function query--entity (graph actor state operation ref name limit)
  (when (cwr/local-reference? ref (record/get (first graph) 'ref))
    (with (plan (cwr/entity-plan state) kind (second ref)
           definition (record/get (first plan) kind)
           entry (and definition (visible-entry graph actor ref kind)))
      (when entry
        (if (identical? operation 'read)
            (let (key version readers data) (first entry)
              (record/create 'checkpoint_ref (first state) 'version_ref version
                             'type (record/get definition 'pin)
                             'data (cwp/project--entity-fields data definition)))
            (let link (or (record/get (second plan) name) (error 'unknown-relationship))
              (if (identical? operation 'incoming) (find--parent graph actor ref entry link)
                  (identical? operation 'outgoing) (collect--children graph actor ref entry link nil)
                  (identical? operation 'latest)
                  (if (and (integer? limit) (>= limit 0))
                      (collect--children graph actor ref entry link limit)
                      (error 'invalid-page-size))
                  (error 'unknown-index-operation))))))))
```

## Open a view

Every operation checks the captured checkpoint, configuration, session
and read grant before resolving a reference.

```rbel code
(define-function open--entity-index (session grants)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         config (first graph) state (cwr/get--graph-state graph))
    (function (operation ref (optional name) (optional limit))
      (unless (and (identical? state (cwr/get--graph-state graph))
                   (identical? config (first graph)))
        (error 'stale-entity-index))
      (let (reader instance) (cwr/authorize--operation session 'read-resource grants)
        (unless (and (identical? reader actor) (identical? instance graph))
          (error 'invalid-session))
        (query--entity graph actor state operation ref name limit)))))
(export open--entity-index)
```
