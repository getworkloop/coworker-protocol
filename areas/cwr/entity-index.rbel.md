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
(require "~cwp-entities/entity.rbel.md")
(require "entity-count.rbel.md")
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
A parent can have a public type and an ordered collection of protected
children. Ordinary edits must preserve that collection. Only the checked
link effect may append a child.
Validate the entire batch before publishing a checkpoint. A caller can
remove their own read access. Only adapter-owned definitions use the runtime’s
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
        (when (or (cwr/adapter-owned? definition)
                  (cwr/protected? definition))
          (error 'permission-denied))
        (each field (record/get definition 'derived)
          (when (get (first field) data) (error 'permission-denied)))
        (unless (and (record? data) (list? readers)) (error 'invalid-entity-row))
        (when (and prior (not (contains? (third prior) actor))) (error 'permission-denied))
        (each direction (record/get (third plan) (second ref))
          (with ((field link) direction child (record/get (first plan) (record/get link 'target)))
            (when (record/get child 'read-policy)
              (let previous (when prior (cwr/find--record graph ref (second prior)))
                (unless (= (record/get data field) (record/get (third (rest previous)) field))
                  (error 'permission-denied))))))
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

For an authored read policy, see [mutation enforcement](entity-policy.rbel.md).
Pass a fresh revision address after the grants for an addressable row
and a second one for its parent on creation. Both writes and the
receipt have the same checkpoint. A failed check writes none of them.

For the original policy format a contract accepts exactly the declared inputs. A participant must be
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
(define-function apply--legacy (session grants graph state actor ref definition spec name input)
  (let config (first graph)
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

(define-function mutate--entity (session ref name input grants (optional revision) (optional parent-revision))
  (with ((actor graph) (cwr/authorize--operation session 'write-entities grants)
         state (cwr/get--graph-state graph) plan (cwr/entity-plan state)
         definition (and (cwr/indexed-reference? ref (record/get (first graph) 'ref) plan)
                         (record/get (first plan) (second ref)))
         authored (record/get definition 'read-policy)
         owner (if authored definition (record/get definition 'policy))
         spec (record/get (record/get owner 'mutations) name))
    (cwr/authorize--operation session 'read-resource grants)
    (unless (and spec (not (cwr/adapter-owned? definition)))
      (error 'permission-denied))
    (if authored
        (do (cwr/authorize--operation session name grants)
            (require "entity-policy.rbel.md")
            (cwr/apply--mutation session grants graph state actor ref definition spec name input
                                 revision parent-revision))
        (do (when (or revision parent-revision) (error 'invalid-entity-revision))
            (apply--legacy session grants graph state actor ref definition spec name input)))))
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
(define-function visible-entry (graph actor ref kind (optional link) (optional dependencies)
                                (optional cached) (optional named))
  (when (and (cwr/local-reference? ref (record/get (first graph) 'ref))
             (identical? (second ref) kind))
    (cwr/track--dependency dependencies ref)
    (with (entry (or cached (cwr/latest-entry graph ref))
           plan (cwr/entity-plan (cwr/get--graph-state graph))
           direction (if (and entry link named)
                         (cwr/resolve--direction plan link (cwr/row-pin (first entry))
                           (= kind (record/get link 'source)))
                         link))
      (when (and entry
                 (or (not link)
                     (and direction (= (cwr/row-pin (first entry))
                       (record/get direction (if (= kind (record/get direction 'source)) 'from 'to)))))
                 (cwr/row-visible? actor (first entry)
                   (cwr/row-definition plan kind (first entry)) direction graph dependencies)) entry))))

(export visible-entry)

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
(define-function collect--children (graph actor ref entry link remaining dependencies named)
  (when (identical? (second ref) (record/get link 'source))
    (with (pending (first (record/get (second entry) (record/get link 'ordered-many)))
           target (record/get link 'target) inverse (record/get link 'inverse-one)
           results nil)
      (while (and pending (or (not remaining) (> remaining 0)))
        (with (key (bel/pop pending) child (visible-entry graph actor key target link dependencies nil named))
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
                             'data (cwr/derive--columns actor definition data data
                                     (cwp/project--entity-fields data
                                       (record/with definition 'fields
                                         (cwr/select--columns actor definition data data)))
                                     graph ref (first state) dependencies)))
            ; An explicit pin never follows a name or a newer publication.
            (with (exact (cwr/pinned-link plan name)
                   named (and (not exact) (not (cwp/publication-ref? name))
                              (record/get (second plan) name))
                   link (or exact named (error 'unknown-relationship)))
              (when (visible-entry graph actor ref kind link nil entry named)
                (if (identical? operation 'link-visible) t
                  (identical? operation 'incoming) (find--parent graph actor ref entry link dependencies)
                  (identical? operation 'outgoing) (collect--children graph actor ref entry link nil dependencies named)
                  (identical? operation 'latest)
                  (if (and (integer? limit) (>= limit 0))
                      (collect--children graph actor ref entry link limit dependencies named)
                      (error 'invalid-page-size))
                  (error 'unknown-index-operation)))))))))
```

## Open a view

Every operation checks the captured checkpoint, configuration, session
and read grant before resolving a reference.

```rbel code
(define-function matching-rows (state plan view pin keys bindings dependencies)
  (with (schema (cwr/compiled--schema plan)
         definition (cwp/pinned-definition schema pin)
         kind (cwp/definition-kind schema pin)
         index (find (record/get definition 'indexes)
                 (function ((name spec)) (= keys (record/get spec 'keys)))))
    (unless (and index (record? bindings) (= (length keys) (length bindings))
                 (all? keys (function (key) (get key bindings))))
      (error 'invalid-entity-query))
    (let columns (cwp/entity-columns definition)
      (cwp/project--entity-fields bindings
        (record/create 'fields (map keys (function (key) (get key columns))))))
    (with (values (map keys (function (key) (record/get bindings key)))
           path (cwr/posting-path pin (first index) values)
           posting (cwr/find--posting state kind path)
           results nil)
      (when dependencies
        (bel/xar dependencies
          (prepend (first dependencies) (list 'posting kind path (first posting)))))
      (each ref (second posting)
        (with (row (view 'read ref) data (record/get row 'data))
          (when (all? bindings (function ((key value))
                                 (and (get key data) (= (record/get data key) value))))
            (bel/push (list ref row) results))))
      (reverse results))))

; A posting dependency has four slots. Local references have three.
; An empty posting still needs a watch for its first insertion.
(define-function affected? (state dependencies records)
  (or (find records (function (row) (contains? dependencies (first row))))
      (find dependencies
        (function (dependency)
          (when (= 4 (length dependency))
            (let (tag kind path token) dependency
              (not (identical? token (first (cwr/find--posting state kind path))))))))))

(export affected?)

; A subscription walks its previous reads in order. A different reference
; is a miss, even at the same position. This avoids quadratic searches and
; trades hits after insertions for a bounded, single-generation cache.
; The query consumes only definition_ref and data. Never reuse the envelope
; of a public index read, which also includes a checkpoint.
(define-function read--projection (graph actor state ref dependencies cache)
  (with ((pending saved records) cache
         prior (when pending (first pending))
         local (list nil)
         item (if (and prior (= ref (first prior)) (second prior)
                       (not (affected? state (second prior) records)))
                  prior
                  (let row (query--entity graph actor state 'read ref nil nil local)
                    (list ref (first local)
                      (when row (record/create 'definition_ref (record/get row 'definition_ref)
                                               'data (record/get row 'data)))))))
    (bel/xar cache (rest pending))
    (bel/xar (rest cache) (prepend saved item))
    (bel/xar dependencies (append (second item) (first dependencies)))
    (third item)))

(define-function open--view (session grants dependencies (optional cache))
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         config (first graph) state (cwr/get--graph-state graph))
    (function (operation ref (optional name) (optional limit))
      (unless (and (identical? state (cwr/get--graph-state graph))
                   (identical? config (first graph)))
        (error 'stale-entity-index))
      (let (reader instance) (cwr/authorize--operation session 'read-resource grants)
        (unless (and (identical? reader actor) (identical? instance graph))
          (error 'invalid-session))
        (if (and cache (identical? operation 'read))
            (read--projection graph actor state ref dependencies cache)
            (identical? operation 'matching)
            (matching-rows state (cwr/entity-plan state)
              (function (op key)
                (if cache (read--projection graph actor state key dependencies cache)
                    (query--entity graph actor state op key nil nil dependencies)))
              ref name limit dependencies)
            (query--entity graph actor state operation ref name limit dependencies))))))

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
(define-function affected-count? (views changes)
  (find views
    (function ((step saved))
      (find changes (function (key) (cwr/member-bit (second saved) key))))))

; Describe changes only in terms of the authorized output. A changed
; collection carries complete replacement rows at zero-based positions.
; Replacing a row also removes fields the reader can no longer see.
; A changed root shape or collection length uses a full snapshot.
(define-function projection-edits (old value selection)
  (when (= (map old first) (map value first))
    (with (edits nil valid t)
      (each (name data) value
        (let prior (record/get old name)
          (unless (= prior data)
            (if (= (second (get name (rest selection))) 'ordered-many)
                (if (not (= (length prior) (length data))) (set valid nil)
                    (let index 0
                      (each row data
                        (unless (= (bel/pop prior) row)
                          (bel/push (list name index row) edits))
                        (set index (+ index 1)))))
                (bel/push (list name nil data) edits)))))
      (when valid (reverse edits)))))

; The writer supplies the exact predecessor. A state replacement outside
; this listener, a new actor, config or schema, or any ordinary dependency
; (including the owner of the membership list) requires a fresh projection.
(define-function refresh--query (session grants query bindings receive previous records before deltas)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         state (cwr/get--graph-state graph) config (first graph)
         (old reader setup dependencies result views rows prepared delivered)
           (or (first previous) (list nil nil nil nil nil nil nil nil nil))
         continuous (and old (identical? old before) (identical? actor reader)
                     (identical? config setup) (identical? (cwr/entity-plan state) (cwr/entity-plan old))
                     records)
         stable (and continuous (not (affected? state dependencies records)))
         changes (when views (map records first)))
    (if (and stable (not (affected-count? views changes)))
        (bel/xar (first previous) state)
        (with (project (if continuous prepared (cwr/prepare--entity-query session grants query bindings))
               eligible (if old (second previous) (cwr/plan--live-counts? query))
               context (when eligible (list nil (when stable views) changes))
               cache (unless eligible (list (when continuous rows) nil records))
               reads (list nil context)
               value (project (open--view session grants reads cache))
               changed (or (not (first previous)) (not (= value result)))
               edits (when (and changed continuous deltas (not (rbel/snapshot 'enabled nil)) value result
                                (= 'id (first (second query))))
                       (projection-edits result value (third query))))
          (bel/xar (rest previous) eligible)
          (bel/xar previous (list state actor config (first reads) value (first context)
                                  (reverse (second cache)) project (if changed (first state) delivered)))
          (when changed
            (if edits (receive 'patch (first state) (list delivered edits))
                (receive 'ok (first state) value)))))))
```

## Subscribe on the writer

Registration, the initial read and each commit run on the same RBel
writer. Register before reading and install the new dependencies before
calling the receiver. No pending result can outlive cancellation. Keep
receivers short and schedule subsequent writes outside commit delivery.

```rbel code
; One callback belongs to one slot generation. New writes supersede
; unobserved full views. Workers never run a receiver or retain its state.
(define-function retire--read (slot)
  (when (third slot)
    (rbel/snapshot 'cancel (third slot))
    (bel/xar (rest (rest slot)) nil)))

(define-function forget--query (listeners slot)
  (when (first slot)
    (retire--read slot)
    (bel/xar slot nil)
    (bel/xar listeners
      (filter (first listeners) (function (item) (not (identical? item slot)))))))

; Demand groups depend on writer-local consumer state. Decline snapshot
; dispatch for this batch and use the existing synchronous fallback.
(define-function watch--writer (graph refresh)
  (unless (third graph) (bel/xdr (rest graph) (list (list nil nil))))
  (with (listeners (third graph)
         slot (list (function (registry item records before) (refresh records before))
                    (function (registry item) (error 'writer-only)) nil nil))
    (bel/xar listeners (prepend (first listeners) slot))
    (function () (forget--query listeners slot))))
(export watch--writer)

(define-function query-listener (session grants query bindings receive previous cell deltas)
  (function (listeners slot records before)
    (retire--read slot)
    (try reason
      (refresh--query session grants query bindings receive previous records before deltas)
      (do (forget--query listeners slot)
          (receive 'unavailable (first (first cell)) nil))
      nil)))

; The first subscriber to see a new state publishes one immutable delta.
; Keep the old tree and latest state together until the put succeeds.
(define-function changed--prefix (rows tail)
  (let changes nil
    (while (not (identical? rows tail))
      (unless rows (error 'disconnected-history))
      (bel/push (bel/pop rows) changes))
    (reverse changes)))

(define-function pin--read (graph anchor slot)
  (with ((old config root next) (first anchor)
         state (cwr/get--graph-state graph)
         version (to-text (first state))
         spec (third (rest slot)) key (first spec))
    ; Never recycle a registration key after cancellation.
    (unless key
      (set key (to-text next)
           root (bt/bt-put root key (rbel/snapshot 'append (rest spec)))
           next (+ next 1))
      (bel/xar spec key)
      (bel/xar anchor (list old config root next)))
    (unless (identical? old state)
      (unless (= (first state) (+ 1 (first old))) (error 'non-contiguous-commit))
      (let block (rbel/snapshot 'append
                   (list (first state)
                         (changed--prefix (second state) (second old))
                         (changed--prefix (third state) (third old))
                         (unless (identical? config (first graph)) (first graph))))
        (set root (bt/bt-put root (append "v" version) block))
        (bel/xar anchor (list state (first graph) root next))))
    (list root version key)))

(define-function start--readers (graph)
  ; Older serialized-only hosts do not recognize the shared-store probe.
  (when (safe (rbel/snapshot 'shared nil))
    (require "~@/experiments/block-tree/tree.rbel.md")
    (with (listeners (third graph) state (cwr/get--graph-state graph)
           root (bt/bt-put nil "base"
                  (rbel/snapshot 'append (list (first graph) (list state))))
           index 0)
      (each slot (filter (first listeners) (function (item) (third (rest item))))
        (with (spec (third (rest slot)) key (to-text index))
          (bel/xar spec key)
          (set root (bt/bt-put root key (rbel/snapshot 'append (rest spec)))
               index (+ 1 index))))
      (unless (rbel/snapshot 'start
                (list "areas/cwr/shared-reader.rbel.md" "cwr/seed--reader" "cwr/read--root" root))
        (error 'reader-start-failed))
      (bel/xdr (rest listeners) (list (list (list state (first graph) root index)))))))
(export start--readers)

(define-function snapshot-listener (session grants query bindings receive previous graph)
  (function (listeners slot)
    (retire--read slot)
    ; Check every commit, even when the next write supersedes its reply.
    ; Denial forces synchronous refresh and terminal unavailability.
    (cwr/authorize--operation session 'read-resource grants)
    (with (state (cwr/get--graph-state graph) config (first graph)
           (actor owner integration) (cwr/get--session-binding session)
           spec (third (rest slot))
           read (function () (cwr/execute--entity-query session grants query bindings))
           finish (function (reply)
             (when (and (first slot) (identical? state (cwr/get--graph-state graph)))
               (bel/xar (rest (rest slot)) nil)
               (bel/xar (rest listeners) t)
               (safe
                 (try reason
                   (with ((current instance) (cwr/authorize--operation session 'read-resource grants)
                          value (first reply))
                     (unless (and reply (identical? actor current) (identical? graph instance)
                                  (identical? integration (third (cwr/get--session-binding session)))
                                  (identical? config (first graph)))
                       (error 'unavailable))
                     ; No worker-local dependency identities enter writer caches.
                     (let changed (not (= value (third (rest (rest (first previous))))))
                       (bel/xar previous (list nil nil nil nil value nil nil nil nil))
                       (when changed (receive 'ok (first state) value))))
                   (do (forget--query listeners slot)
                       (receive 'unavailable (first state) nil))
                   nil))
               (bel/xar (rest listeners) nil))))
      (when (third listeners)
        (unless (and (identical? owner graph) (identical? actor (second spec))
                     (identical? integration (third spec)))
          (error 'changed-binding)))
      (bel/xar (rest (rest slot)) finish)
      (list (if (third listeners) (pin--read graph (third listeners) slot) read) finish))))

(define-function pump--read (mode)
  (let event (rbel/snapshot mode nil)
    (when (first event) ((first event) (second event)))
    event))
(export pump--read)

(define-function drain--reads ()
  (while (pump--read 'wait) nil))
(export drain--reads)

(define-function subscribe--entity-query (session grants query bindings receive (optional deltas))
  (require "entity-query.rbel.md")
  (let (actor graph) (cwr/authorize--operation session 'read-resource grants)
    (unless (third graph) (bel/xdr (rest graph) (list (list nil nil))))
    (with (listeners (third graph) previous (list nil nil)
           slot (list (query-listener session grants query bindings receive previous (second graph) deltas)
                      (snapshot-listener session grants query bindings receive previous graph) nil
                      (list nil actor (third (cwr/get--session-binding session)) grants query bindings))
           cancel (function () (forget--query listeners slot)))
      (bel/xar listeners (prepend (first listeners) slot))
      (try reason
        (refresh--query session grants query bindings receive previous nil nil deltas)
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
; Direct participant links return identities. Only graph links with a
; declared opposite endpoint admit another path segment.
(define-function terminal-columns (definition)
  (append (record/get definition 'fields) (record/get definition 'relationships)
          (record/get definition 'derived)))

; Resolve the declaration against the row's definition. A later publication
; can have a new relationship revision with the same name.
(define-function path-link (plan kind id field)
  (with (forward (record/get (record/get (third plan) kind) field)
         inverse (record/get (record/get (third (rest plan)) kind) field)
         current (or forward inverse)
         link (and current (cwr/resolve--direction plan current id (if forward t nil))))
    (unless (and link (record/get link 'ordered-many)
                 (= field (record/get link (if forward 'ordered-many 'inverse-one)))
                 (= id (record/get link (if forward 'from 'to))))
      (error 'unknown-entity-path))
    (list forward link)))

; Validate the remaining selection even when a collection has no visible rows.
(define-function check--path (plan id path)
  (when path
    (with (schema (cwr/compiled--schema plan) kind (cwp/definition-kind schema id)
           definition (cwp/pinned-definition schema id) field (first path))
      (if (get field (terminal-columns definition))
          (when (rest path) (error 'unknown-entity-path))
          (let (forward link) (path-link plan kind id field)
            (check--path plan (record/get link (if forward 'to 'from)) (rest path)))))))

(define-function follow--path (session grants graph state checkpoint ref path)
  (with (version (cwr/read--resource-version session ref checkpoint grants)
         data (record/get version 'data)
         row (cwr/find--record graph ref checkpoint)
         plan (cwr/entity-plan state) kind (second ref)
         definition (cwr/row-definition plan kind row)
         field (first path) fields (terminal-columns definition))
    (unless (cwr/row-address row) (error 'resource-unavailable))
    (if (not path)
        (record/create 'revision_ref (cwr/row-address row) 'definition_ref (cwr/row-pin row)
                       'checkpoint_ref checkpoint
                       'data (filter data (function ((key value)) (get key fields))))
        (get field fields)
        (do (when (rest path) (error 'unknown-entity-path))
            (unless (get field data) (error 'resource-unavailable))
            (record/get data field))
        (let (forward link) (path-link plan kind (cwr/row-pin row) field)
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

## Invoke a mutation capability

Check the interface against the installed schema. The caller supplies
a fresh local key and the mutation input. The ordinary writer still
checks the session, append permission and current indexed authorization.
The return value is the invocation produced by that same mutation.

```rbel code
(define-function invoke--capability (session capability key input)
  (require "~cwp-entities/compile-entity.rbel.md")
  (with (grants (cwr/get--session-grants session)
         (actor graph) (cwr/authorize--operation session 'write-entities grants)
         schema (cwr/compiled--schema (cwr/entity-plan (cwr/get--graph-state graph)))
         declaration (record/get capability 'declaration)
         checked (cwp/compile--capability schema (record/get capability 'id) declaration))
    (unless (= checked capability) (error 'invalid-capability))
    (cwr/mutate--entity session
      (list (record/get (first graph) 'ref) (record/get checked 'kind) key)
      (second (record/get declaration 'mutation)) input grants)))
(export invoke--capability)
```

## Read through a named capability

The installed query sets a recursive ceiling on selectable fields.
Only the narrower plan comes from the caller. Resolve the UUID scope
against the same type and indexed role used by the ordinary reader.
The one-shot and live evaluators still enforce every entity, field and
link policy. Live reads watch the posting that authorized the root.

```rbel code
(define-function within-query? (schema registry fields allowed)
  (all? fields
    (function (field)
      (let limit (record/get allowed (first field))
        (if (contains? '(ordered-many inverse-one) (second field))
            (and (pair? limit)
                 (within-query? schema registry (rest (first (drop field 4))) limit))
            (= 4 (length field))
            (with ((name plan) (first (drop field 3)))
              (if name (and (= limit t) (cwr/check--view schema registry name plan))
                  (and (pair? limit) (within-query? schema registry (rest (third plan)) limit))))
            (= limit t))))))

(define-function check--view (schema registry name plan)
  (with (action (record/get (record/get registry 'read-capabilities) name)
         query (record/get (record/get registry 'queries) (record/get action 'query))
         scope (record/get action 'scope)
         row (third plan) pin (first row) owner (cwp/pinned-definition schema pin)
         via (record/get query 'via)
         target (if via (cwp/pinned-definition schema
                          (second (record/get (record/get owner 'relationships) via))) owner)
         rule (record/get (record/get target 'read-policy) 'lookup))
    (unless (and action query (= (first scope) 'input) (second scope)
                 (= (first plan) 'entity-query) (= (second plan) '(id uuid))
                 (if via (and (= (map (rest row) first) (list via)) (= 4 (length (second row))))
                     (= (third rule) 'self))
                 (record/get action 'id) (= (record/get action 'id) (first (drop rule 3)))
                 (= pin (record/get (cwp/resolve--entity-name schema nil (record/get query 'entity)) 'definition_ref))
                 (within-query? schema registry (rest row) (record/get query 'select)))
      (error 'outside-query))
    (list name plan)))
(export check--view)
```

i2 supplies the qualified capability and its projection. Recheck both
against the installed registry on entry. Bind only the target resource
from the session's graph. A callback opens a subscription.

```rbel code
(define-function read--view (session view target (optional receive))
  (require "entity-query.rbel.md")
  (with (grants (cwr/get--session-grants session)
         (actor graph) (cwr/authorize--operation session 'read-resource grants)
         setup (second (record/get (first graph) 'assembly_inputs))
         schema (cwr/compiled--schema (cwr/entity-plan (cwr/get--graph-state graph)))
         (name plan) (check--view schema setup (first view) (second view))
         kind (cwp/definition-kind schema (first (third plan))))
    (unless (= target (list (record/get (first graph) 'ref) kind (third target)))
      (error 'outside-query))
    (let bindings (record/create 'id (third target))
      (if receive (cwr/subscribe--entity-query session grants plan bindings receive)
          (cwr/execute--entity-query session grants plan bindings)))))
(export read--view)
```
