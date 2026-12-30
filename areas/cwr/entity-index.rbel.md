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
posting order. A commit expires earlier views. The query executor uses
`(view 'link-visible ref name)` to distinguish a restricted field from
an empty collection. Traversal checks the opposite endpoint separately.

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

For types without a policy, the `write-entities` grant allows creation
and updates to readable rows. For a protected type the whole batch fails,
even when the caller also holds a mutation grant.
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
        (when (record/get definition 'policy) (error 'permission-denied))
        (unless (and (record? data) (list? readers)) (error 'invalid-entity-row))
        (when (and prior (not (contains? (third prior) actor))) (error 'permission-denied))
        (cwp/project--entity-fields data definition)))
    (cwr/commit--entities graph rows)))
(export write--entities)
```

## Invoke a mutation

Call `(cwr/mutate--entity session ref name input grants)`. Supply
`read-resource`, `write-entities` and the named capability together.
The return value is a completed invocation reference. Resolve it with
`cwr/await--outcome` and open a fresh view for the current projection.

A contract accepts exactly the declared inputs. A participant must be
a bound actor in this graph and already in the audience. The output
must still satisfy the entire field declaration.

```rbel code
(define-function accepts? (inputs input bindings readers)
  (and (record? input) (= (length input) (length inputs))
       (all? inputs
         (function ((key kind))
           (with (entry (get key input) value (second entry))
             (and entry (= 2 (length entry))
                  (if (identical? kind 'text) (string? value)
                      (and value (symbol? value)
                           (or (identical? kind 'symbol)
                               (and (get value bindings) (contains? readers value)))))))))))

(define-function apply--effects (spec actor input data)
  (each effect (record/get spec 'set)
    (let (key (op value)) effect
      (set data (record/with data key
                  (if (identical? op 'input) (record/get input value)
                      (identical? op 'session) actor value)))))
  data)
```

Updates use the current row for both the actor test and the transition
guard. Creation starts with a private audience. Effects can only replace
declared scalar fields. The existing relationship lists and audience
remain under host control.

```rbel code
(define-function mutate--entity (session ref name input grants)
  (with ((actor graph) (cwr/authorize--operation session 'write-entities grants)
         config (first graph) state (cwr/get--graph-state graph)
         definition (and (cwr/local-reference? ref (record/get config 'ref))
                         (record/get (first (cwr/entity-plan state)) (second ref)))
         policy (record/get definition 'policy)
         spec (record/get (record/get policy 'mutations) name))
    (cwr/authorize--operation session 'read-resource grants)
    (unless (and spec (cwr/indexed-reference? ref (record/get config 'ref) (cwr/entity-plan state)))
      (error 'permission-denied))
    ; Expand a stored append before copying the row. Reusing the
    ; append instruction would apply the same link a second time.
    (with (prior (cwr/find--record graph ref (first state))
           readers (if prior (third prior) (list actor))
           data (third (rest prior))
           contract (cwp/define--action-contract name
                      (function (args)
                        (accepts? (record/get spec 'input) args (record/get config 'bindings) readers))
                      (function (args result)
                        (and (record? result) (cwp/project--entity-fields result definition)
                             (= result (apply--effects spec actor args data))))))
      (cwr/authorize--operation session (record/get contract 'capability) grants)
      (unless (if (identical? (record/get spec 'mode) 'create) (not prior)
                  (and (cwr/row-visible? actor prior definition)
                       (cwr/admitted? actor data (record/get spec 'allow))))
        (error 'permission-denied))
      (unless ((record/get contract 'input_valid) input) (error 'invalid-action-input))
      (unless (all? (record/get spec 'require)
                (function ((key value)) (= value (record/get data key))))
        (error 'invalid-transition))
      (let result (apply--effects spec actor input data)
        (unless ((record/get contract 'output_valid) input result) (error 'invalid-action-result))
        (unless (identical? config (first graph)) (error 'stale-graph))
        (cwr/publish--mutation graph state actor ref name result readers)))))
(export mutate--entity)
```

## Host boundary

Only expose the session operations to clients. The host authenticates the
participant before opening a session. Graph values, session construction,
`commit--entities`, `publish--mutation` and raw record access belong to
trusted runtime code. A pack author supplies data to the policy interpreter.
Running arbitrary RBel in the host process would give it host privileges.

The named action runs synchronously with the graph's configured operation
grants. A one-use issued grant for a pending child invocation does not
authorize this separate operation. The log writer compares its expected
position before publication. A stale graph must reopen and check the
mutation again.

## Check both ends

A newer version can remove access. The identity tree selects it before
the reader check so an older visible version cannot reappear. A parent
must list the child and the child must point to that parent.

```rbel code
(define-function visible-entry (graph actor ref kind (optional link))
  (when (and (cwr/local-reference? ref (record/get (first graph) 'ref))
             (identical? (second ref) kind))
    (let entry (cwr/latest-entry graph ref)
      (when (and entry (cwr/row-visible? actor (first entry)
                          (record/get (first (cwr/entity-plan (cwr/get--graph-state graph))) kind) link)) entry))))

(define-function find--parent (graph actor ref entry link)
  (when (identical? (second ref) (first (record/get link 'to)))
    (with (parent (record/get (third entry) (record/get link 'inverse-one))
           source (visible-entry graph actor parent (first (record/get link 'from)) link)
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
        (with (key (bel/pop pending) child (visible-entry graph actor key target link))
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
                             'data (cwp/project--entity-fields data
                                     (record/with definition 'fields
                                       (cwr/select--columns actor definition data data)))))
            (let link (or (record/get (second plan) name) (error 'unknown-relationship))
              (when (cwr/row-visible? actor (first entry) definition link)
                (if (identical? operation 'link-visible) t
                  (identical? operation 'incoming) (find--parent graph actor ref entry link)
                  (identical? operation 'outgoing) (collect--children graph actor ref entry link nil)
                  (identical? operation 'latest)
                  (if (and (integer? limit) (>= limit 0))
                      (collect--children graph actor ref entry link limit)
                      (error 'invalid-page-size))
                  (error 'unknown-index-operation)))))))))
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
