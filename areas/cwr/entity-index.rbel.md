# Entity indexes

Entity indexes follow the [types and relationships](../cwp/entity.rbel.md#entity-schemas)
that a pack supplies in `entity_schema`. An authorized graph member can
also register definitions with `(cwr/define--entities session schema grants)`.
A trusted fixture can pass the same schema to `cwr/initialize--graph`. Each type owns a tree of current versions.
A relationship names an ordered field on the source and a single
parent on the target. Use its local name for a direct lookup.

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
    '((types ((label ((publisher local) (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0))) (fields ((title text)))))))
      (relationships nil)) '(register)))
=> 1
```

## Write a batch

For types without a policy, the `write-entities` grant allows creation
and updates to readable rows. For a protected type the whole batch fails,
even when the caller also holds a mutation grant.
Validate the entire batch before publishing a checkpoint. A caller can
remove their own read access. Conversations and messages use the runtime’s
dedicated operations so a writer cannot forge an author or change delivery
routing through an entity update.

```rbel code
(define-function write--batch (session rows grants revisions)
  (with ((actor graph) (cwr/authorize--operation session 'write-entities grants)
         plan (cwr/entity-plan (cwr/get--graph-state graph))
         pending rows)
    (while pending
      (unless (and (list? (first pending)) (= 3 (length (first pending))))
        (error 'invalid-entity-row))
      (with ((ref data readers) (bel/pop pending)
             prior (first (cwr/latest-entry graph ref))
             definition (and (cwr/local-reference? ref (record/get (first graph) 'ref))
                             (cwr/row-definition plan (second ref) prior)))
        (unless definition (error 'unknown-entity-type))
        (when (or (contains? '(conversation message) (second ref))
                  (record/get definition 'policy))
          (error 'permission-denied))
        (unless (and (record? data) (list? readers)) (error 'invalid-entity-row))
        (when (and prior (not (contains? (third prior) actor))) (error 'permission-denied))
        (cwp/project--entity-fields data definition)))
    (cwr/commit--entities graph rows revisions)))

(define-function write--entities (session rows grants)
  (write--batch session rows grants nil))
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
    (unless (and spec (not (contains? '(conversation message) (second ref)))
                 (cwr/indexed-reference? ref (record/get config 'ref) (cwr/entity-plan state)))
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
      (when (and prior (not (= (cwr/row-pin prior) (cwp/revision-ref definition))))
        (error 'incompatible-mutation))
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
must list the child and the child must point to that parent. A live
query records each candidate before checking visibility or agreement.
A missing child can appear and a hidden parent can become readable.
The dependency cell stays inside the trusted runtime.

```rbel code
(define-function visible-entry (graph actor ref kind (optional link) (optional dependencies) (optional cached))
  (when (and (cwr/local-reference? ref (record/get (first graph) 'ref))
             (identical? (second ref) kind))
    (when dependencies (bel/xar dependencies (prepend (first dependencies) ref)))
    (let entry (or cached (cwr/latest-entry graph ref))
      (when (and entry
                 (or (not link) (= (cwr/row-pin (first entry))
                                   (record/get link (if (= kind (record/get link 'source)) 'from 'to))))
                 (cwr/row-visible? actor (first entry)
                          (record/get (first (cwr/entity-plan (cwr/get--graph-state graph))) kind) link)) entry))))

(define-function find--parent (graph actor ref entry link dependencies)
  (when (identical? (second ref) (record/get link 'target))
    (with (parent (record/get (third entry) (record/get link 'inverse-one))
           source (visible-entry graph actor parent (record/get link 'source) link dependencies)
           links (record/get (second source) (record/get link 'ordered-many)))
      (when (and source (cwr/find--entry (second links) (cwr/key-path (third ref))))
        parent))))
```

An ordered page starts at the newest child. Each readable reference
goes to the front of the answer. A hidden child consumes no page slot.

```rbel code
(define-function collect--children (graph actor ref entry link remaining dependencies)
  (when (identical? (second ref) (record/get link 'source))
    (with (pending (first (record/get (second entry) (record/get link 'ordered-many)))
           target (record/get link 'target) inverse (record/get link 'inverse-one)
           results nil)
      (while (and pending (or (not remaining) (> remaining 0)))
        (with (key (bel/pop pending) child (visible-entry graph actor key target link dependencies))
          (when (and child (= ref (record/get (third child) inverse)))
            (bel/push key results)
            (when remaining (set remaining (- remaining 1))))))
      results)))

(define-function query--entity (graph actor state operation ref name limit dependencies)
  (when (cwr/local-reference? ref (record/get (first graph) 'ref))
    (with (plan (cwr/entity-plan state) kind (second ref)
           entry (and (get kind (first plan)) (visible-entry graph actor ref kind nil dependencies))
           definition (when entry (cwr/row-definition plan kind (first entry))))
      (when entry
        (if (identical? operation 'read)
            (let (key version readers data . metadata) (first entry)
              (record/create 'checkpoint_ref (first state) 'version_ref version
                             'definition_ref (cwp/revision-ref definition)
                             'data (cwp/project--entity-fields data
                                     (record/with definition 'fields
                                       (cwr/select--columns actor definition data data)))))
            ; A local name cannot redirect a compiled relationship pin.
            (let link (or (second (find (second plan)
                            (function ((key item)) (= name (cwp/revision-ref item)))))
                          (record/get (second plan) name)
                          (error 'unknown-relationship))
              (when (visible-entry graph actor ref kind link nil entry)
                (if (identical? operation 'link-visible) t
                  (identical? operation 'incoming) (find--parent graph actor ref entry link dependencies)
                  (identical? operation 'outgoing) (collect--children graph actor ref entry link nil dependencies)
                  (identical? operation 'latest)
                  (if (and (integer? limit) (>= limit 0))
                      (collect--children graph actor ref entry link limit dependencies)
                      (error 'invalid-page-size))
                  (error 'unknown-index-operation)))))))))
```

## Open a view

Every operation checks the captured checkpoint, configuration, session
and read grant before resolving a reference.

```rbel code
(define-function open--view (session grants dependencies)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         config (first graph) state (cwr/get--graph-state graph))
    (function (operation ref (optional name) (optional limit))
      (unless (and (identical? state (cwr/get--graph-state graph))
                   (identical? config (first graph)))
        (error 'stale-entity-index))
      (let (reader instance) (cwr/authorize--operation session 'read-resource grants)
        (unless (and (identical? reader actor) (identical? instance graph))
          (error 'invalid-session))
        (query--entity graph actor state operation ref name limit dependencies)))))

(define-function open--entity-index (session grants)
  (open--view session grants nil))
(export open--entity-index)
```

## Decide which queries to run

The index records the references it consulted during one projection.
Compare them with the whole commit, including both ends of any selected
link. A configuration or schema change invalidates every selection.
Check the session grant even on an unrelated commit.

```rbel code
(define-function affected? (dependencies records)
  (find records (function (row) (contains? dependencies (first row)))))

(define-function refresh--query (session grants query bindings receive previous records)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         state (cwr/get--graph-state graph) plan (cwr/entity-plan state)
         config (first graph)
         (old-config old-plan dependencies result) (or (first previous) (list nil nil nil nil)))
    (when (or (not (identical? config old-config))
              (not (identical? plan old-plan))
              (affected? dependencies records))
      (with (reads (list nil)
             project (cwr/prepare--entity-query session grants query bindings)
             value (project (open--view session grants reads))
             changed (or (not (first previous)) (not (= value result))))
        (bel/xar previous (list config plan (first reads) value))
        (when changed (receive 'ok (first state) value))))))
```

## Subscribe on the writer

Registration, the initial read and each commit run on the same RBel
writer. Register before reading and install the new dependencies before
calling the receiver. No pending result can outlive cancellation. Keep
receivers short and schedule subsequent writes outside commit delivery.

```rbel code
(define-function forget--query (listeners slot)
  (when (first slot)
    (bel/xar slot nil)
    (bel/xar listeners
      (filter (first listeners) (function (item) (not (identical? item slot)))))))

(define-function query-listener (session grants query bindings receive previous cell)
  (function (listeners slot records)
    (try reason
      (refresh--query session grants query bindings receive previous records)
      (do (forget--query listeners slot)
          (receive 'unavailable (first (first cell)) nil))
      nil)))

(define-function subscribe--entity-query (session grants query bindings receive)
  (require "~@/areas/cwr/entity-query.rbel.md")
  (let (actor graph) (cwr/authorize--operation session 'read-resource grants)
    (unless (third graph) (bel/xdr (rest graph) (list (list nil nil))))
    (with (listeners (third graph) previous (list nil)
           slot (list (query-listener session grants query bindings receive previous (second graph)))
           cancel (function () (forget--query listeners slot)))
      (bel/xar listeners (prepend (first listeners) slot))
      (try reason
        (refresh--query session grants query bindings receive previous nil)
        (do (cancel) (error reason))
        cancel))))
(export subscribe--entity-query)
```

## Write addressable revisions

Give `cwr/write--entity-revisions` a session, rows and grants. Each row is
`(revision_ref definition_ref data readers)`. Supply a fresh revision UUID
for each edit. Relationships contain current entity addresses. Translate
them to graph-local keys using the exact endpoint definitions before
passing the batch through the ordinary writer and policy checks.

```rbel code
(define-function local-key (graph schema id address)
  (with (kind (cwp/definition-kind schema id)
         parsed (cwp/parse--entity-ref address))
    (unless (and kind (not (record/get parsed 'revision_ref)) (not (record/get parsed 'path)))
      (error 'invalid-entity-ref))
    (cwr/create--ref graph kind (drop (symbol-to-text address) 6))))

(define-function local-fields (graph schema id data)
  (each link (record/get schema 'relationships)
    (with (forward (record/get link 'ordered-many) inverse (record/get link 'inverse-one)
           source (record/get link 'from) target (record/get link 'to))
      (when (and (= id source) (get forward data))
        (set data (record/with data forward
                    (map (record/get data forward)
                      (function (key) (local-key graph schema target key))))))
      (when (and (= id target) (record/get data inverse))
        (set data (record/with data inverse
                    (local-key graph schema source (record/get data inverse)))))))
  data)

(define-function write--entity-revisions (session rows grants)
  (with ((actor graph) (cwr/authorize--operation session 'write-entities grants)
         state (cwr/get--graph-state graph) plan (cwr/entity-plan state)
         schema (cwr/compiled--schema plan) changes nil revisions nil)
    (each row rows
      (unless (and (list? row) (= 4 (length row)) (cwp/publication-ref? (first row)))
        (error 'invalid-entity-revision))
      (with ((address id data readers) row
             ref (local-key graph schema id (cwp/revision-owner address))
             prior (first (cwr/latest-entry graph ref))
             definition (cwr/row-definition plan (second ref) prior))
        (unless (= id (cwp/revision-ref definition)) (error 'invalid-record-pin))
        (when (get ref revisions) (error 'conflicting-entity-revision))
        (bel/push (list ref address) revisions)
        (bel/push (list ref (local-fields graph schema id data) readers) changes)))
    (write--batch session (reverse changes) grants revisions)))
(export write--entity-revisions)
```

## Follow an exposed path at one checkpoint

A current address selects the graph checkpoint at the start of the read.
An exact address selects the checkpoint of that revision's commit. Every
hop asks the session reader for that same checkpoint. It checks the row
and the relationship at both the requested checkpoint and the present.
Only declared scalar fields and the two declared link directions are
available. A bare address returns the visible projection.

```rbel code
; Validate the remaining selection even when a collection has no visible rows.
(define-function check--path (plan id path)
  (when path
    (with (schema (cwr/compiled--schema plan) kind (cwp/definition-kind schema id)
           definition (cwp/pinned-definition schema id) field (first path)
           forward (record/get (record/get (third plan) kind) field)
           inverse (record/get (record/get (third (rest plan)) kind) field))
      (if (get field (record/get definition 'fields))
          (when (rest path) (error 'unknown-entity-path))
          (and forward (= id (record/get forward 'from)))
          (check--path plan (record/get forward 'to) (rest path))
          (and inverse (= id (record/get inverse 'to)))
          (check--path plan (record/get inverse 'from) (rest path))
          (error 'unknown-entity-path)))))

(define-function follow--path (session grants graph state checkpoint ref path)
  (with (version (cwr/read--resource-version session ref checkpoint grants)
         data (record/get version 'data)
         row (cwr/find--record graph ref checkpoint)
         plan (cwr/entity-plan state) kind (second ref)
         definition (cwr/row-definition plan kind row)
         field (first path) fields (record/get definition 'fields))
    (unless (cwr/row-address row) (error 'resource-unavailable))
    (if (not path)
        (record/create 'revision_ref (cwr/row-address row) 'definition_ref (cwr/row-pin row)
                       'checkpoint_ref checkpoint
                       'data (filter data (function ((key value)) (get key fields))))
        (get field fields)
        (do (when (rest path) (error 'unknown-entity-path))
            (unless (get field data) (error 'resource-unavailable))
            (record/get data field))
        (with (forward (record/get (record/get (third plan) kind) field)
               inverse (record/get (record/get (third (rest plan)) kind) field)
               link (or forward inverse))
          (unless (and link (= (cwr/row-pin row) (record/get link (if forward 'from 'to))))
            (error 'unknown-entity-path))
          (unless (get field data) (error 'resource-unavailable))
          (let visit (function (key)
                       (follow--path session grants graph state checkpoint key (rest path)))
            (if forward (do (unless (record/get data field)
                              (check--path plan (record/get link 'to) (rest path)))
                            (map (record/get data field) visit))
                (record/get data field) (visit (record/get data field))
                (error 'resource-unavailable)))))))

(define-function read--entity-path (session address grants)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         state (cwr/get--graph-state graph) parsed (cwp/parse--entity-ref address)
         entity (record/get parsed 'entity_ref) exact (record/get parsed 'revision_ref)
         claim (record/get (cwr/entity-addresses state) (if exact (cwp/revision-key exact) entity)))
    (unless (and claim (= entity (first claim))) (error 'resource-unavailable))
    (with (ref (second claim) checkpoint (if exact (third claim) (first state))
           row (cwr/find--record graph ref checkpoint))
      (when (and exact (not (= exact (cwr/row-address row)))) (error 'resource-unavailable))
      (follow--path session grants graph state checkpoint ref (record/get parsed 'path)))))
(export read--entity-path)
```
