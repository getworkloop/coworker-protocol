# Compile a graph view

Give `i2/compile--view` a published CWP schema, the declaring scope,
a graph-local record of views and a root name. The result pairs a
[CWR query](../../../areas/cwr/entity-query.rbel.md) with its ordered
predicates. A page takes a UUID. An indexed list takes its values from
the view and the reader’s session. View names stay inside this snapshot.

## Resolve the owner

Use CWP’s namespace rules for entity names, including imported aliases.
A nested row must describe the exact revision at the other end of the
link. Keep the path local to each descent so siblings may reuse a row.

```rbel code
(namespace i2)
(require "~cwr")
(require "~@/areas/cwr/live-query.rbel.md")

(define-function check--keys (entries allowed)
  (unless (and (record? entries)
               (all? entries (function ((key value)) (contains? allowed key))))
    (error 'invalid-view-options)))

(define-function resolve--view (schema scope views name path)
  (when (contains? path name) (error 'cyclic-view))
  (let view (record/get views name)
    (unless (and name (symbol? name) view (record? view) (= name (record/get view 'name)))
      (error 'unknown-view))
    (let pin (cwp/resolve--entity-name schema scope (record/get view 'entity))
      (list view (or (cwp/pinned-definition schema (record/get pin 'definition_ref))
                     (error 'unknown-view-type))))))
```

## Check row actions

A button may invoke its named update with a picker per reference
input or a text box per text input. Check the argument names, sources
and target revisions.
These controls confer no authority. The host still needs an authorized
row identity and must submit the update through CWR. Labels and pending
states belong to the renderer.

```rbel code
(define-function check--action (schema scope definition name control)
  (check--keys control '(label input invoke pending))
  (with (spec (record/get (record/get definition 'mutations) name)
         inputs (record/get spec 'input) keys (map inputs first)
         pickers (record/get control 'input) call (record/get control 'invoke))
    (unless (and spec (= 'update (record/get spec 'mode))
                 (list? call) (= name (first call)))
      (error 'invalid-view-action))
    (check--keys pickers keys)
    (check--keys (rest call) keys)
    (each (key kind) inputs
      (let picker (record/get pickers key)
        (unless (and (= (record/get (rest call) key) (list 'input key))
                     (if (= kind 'text) (= picker '(text))
                       (and (list? picker) (= 2 (length picker)) (= 'picker (first picker))
                            (= kind (list 'ref (record/get
                                 (cwp/resolve--entity-name schema scope (second picker))
                                 'definition_ref))))))
          (error 'invalid-view-input))))))
```

## Select columns and collections

Keep optionality and enum members in the query even when a control
only needs the underlying kind. A person control displays a participant
identity. It cannot traverse the target’s private fields.

```rbel code
(define-function base-kind (kind)
  (if (cwp/optional-field? kind) (second kind) kind))

(define-function participant? (schema kind)
  (let base (base-kind kind)
    (and (pair? base) (= 'ref (first base))
         (record/get (cwp/pinned-definition schema (second base)) 'participant))))

(define-function select--column (schema definition key widget options)
  (with (direct (record/get (record/get definition 'relationships) key)
         kind (or (record/get (record/get definition 'fields) key)
                  (record/get (record/get (record/get definition 'derived) key) 'type))
         base (base-kind kind))
    (if direct
        (let link (cwp/published-relationship definition key)
          (check--keys options '(when-empty label))
          (unless (and (= widget 'person) (cwp/revision-ref link)
                       (participant? schema (record/get (cwp/entity-columns definition) key)))
            (error 'invalid-view-link))
          (list key direct (cwp/revision-ref link)))
        (do (check--keys options '(label))
            (unless (if (contains? '(heading text) widget) (= base 'text)
                        (= widget 'number) (= base 'integer)
                        (= widget 'badge) (or (contains? '(boolean symbol) base)
                                             (and (pair? base) (= 'enum (first base)))))
              (error 'invalid-view-column))
            (list key kind)))))
```

An ordered list follows the published inverse. Match both endpoints
before choosing a revision so an older publication cannot shadow the
current one. CWR preserves relationship order.

```rbel code
(define-function select--list (schema owner key options child)
  (check--keys options '(row order empty))
  (let links (filter (record/get schema 'relationships)
               (function (link)
                 (and (= key (record/get link 'ordered-many))
                      (= owner (record/get link 'from))
                      (= (first child) (record/get link 'to)))))
    (unless (and (= 1 (length links)) (cwp/revision-ref (first links))
                 (= 'relationship (record/get options 'order 'relationship)))
      (error 'invalid-view-list))
    (list key 'ordered-many (cwp/revision-ref (first links))
          (record/get (first links) 'inverse-one) child)))

(define-function select--row (schema scope views name path)
  (with ((view definition) (resolve--view schema scope views name path)
         body (record/get view 'body) actions (record/get view 'actions)
         owner (cwp/revision-ref definition))
    (check--keys view '(name entity body actions))
    (unless (and body (record? body) (record? actions))
      (error 'invalid-view-row))
    (each (action control) actions
      (check--action schema scope definition action control))
    (prepend
      (map body
        (function ((key control))
          (let (widget . options) (if (symbol? control) (list control) control)
            (if (= widget 'list)
                (select--list schema owner key options
                  (select--row schema scope views (record/get options 'row) (prepend path name)))
                (select--column schema definition key widget options)))))
      owner)))
```

## Bind a declared index

Match all keys regardless of the author’s order. Use the declaration
order for the query and its values. Only participant references may use
the reserved symbol `actor`. CWR checks visibility again on each delivery.
List sorting, identity tie breaking and empty messages are presentation
requests. They never add hidden columns or change CWR’s posting order.

```rbel code
(define-function compile--filters (schema definition predicates)
  (unless (and predicates (record? predicates)) (error 'invalid-view-filter))
  (with (columns (cwp/entity-columns definition)
         index (find (record/get definition 'indexes)
                 (function ((name spec))
                   (let keys (record/get spec 'keys)
                     (and (= (length keys) (length predicates))
                          (all? keys (function (key) (get key predicates))))))))
    (unless index (error 'missing-view-index))
    (map (record/get (second index) 'keys)
      (function (key)
        (with (kind (record/get columns key) value (record/get predicates key))
          (unless (if (= value 'actor) (participant? schema kind)
                      (cwp/valid-field? kind value))
            (error 'invalid-view-filter))
          (list key value))))))

(define-function check--order (definition order)
  (unless (and (record? order)
               (all? order
                 (function ((key direction))
                   (and (contains? '(ascending descending) direction)
                        (or (= key 'identity) (get key (record/get definition 'fields))
                            (get key (record/get definition 'derived)))))))
    (error 'invalid-view-order)))

(define-function compile--view (schema scope views name)
  (unless (record? views)
    (error 'invalid-view-registry))
  (if (get 'row (record/get views name))
      (with ((view definition) (resolve--view schema scope views name nil)
             row (select--row schema scope views (record/get view 'row) (list name))
             filters (compile--filters schema definition (record/get view 'where)))
        (check--keys view '(name entity where row order empty))
        (check--order definition (record/get view 'order))
        (unless (= (first row) (cwp/revision-ref definition)) (error 'wrong-view-row))
        (list (list 'entity-query (prepend (map filters first) 'where) row) filters))
      (list (list 'entity-query '(id uuid) (select--row schema scope views name nil)) nil)))
(export compile--view)
```

## Open the view

Resolve the actor at execution time from the same session that reads
the data. A caller can supply a page identity but cannot override a
predicate. The subscription returns CWR’s cancellation function.

```rbel code
(define-function bind--view (session predicates id)
  (if predicates
      (let actor (first (cwr/resolve--session session))
        (when id (error 'unexpected-view-id))
        (map predicates (function ((key value))
                          (list key (if (= value 'actor) actor value)))))
      (record/create 'id id)))

(define-function read--view (session grants plan (optional id))
  (cwr/execute--entity-query session grants (first plan)
    (bind--view session (second plan) id)))
(export read--view)

(define-function subscribe--view (session grants plan receive (optional id))
  (cwr/subscribe--entity-query session grants (first plan)
    (bind--view session (second plan) id) receive))
(export subscribe--view)
```
