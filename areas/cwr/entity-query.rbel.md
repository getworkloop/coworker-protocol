# Entity queries

A query is a value. A graph can supply it directly or use the output of
the [i2 compiler](../../projects/teamworkloop/i2/README.md). Bind `(id integer)` or
`(id uuid)` to a local entity key or supply all the fields of a declared index. CWR supplies the graph
and actor from the session.

```rbel code
(namespace cwr)
(require "entity-index.rbel.md")
```

## Check the selected definitions

A selection starts with a type pin. A scalar names its CWP kind. A
participant relationship selects an identity with its exact published
kind, such as `(assignee (optional-one person-pin))`. The selected type
already pins that relationship. A compiler may include its published
revision as a third item. Verify it against that exact type definition.
Only a public inverse admits a nested selection with a direction,
relationship revision, opposite field and nested type.
Check the two endpoint pins and field names before reading any rows, even
when the root is hidden or the list is empty.

```rbel code
(define-function check--link (plan owner field)
  (with ((name direction pin opposite child) field
         link (cwr/pinned-link plan pin)
         forward (identical? direction 'ordered-many))
    (unless (and link (record/get link 'ordered-many) (= pin (cwp/revision-ref link))
                 (= owner (record/get link (if forward 'from 'to)))
                 (= (first child) (record/get link (if forward 'to 'from)))
                 (= name (record/get link direction))
                 (= opposite (record/get link (if forward 'inverse-one 'ordered-many))))
      (error 'incompatible-query-link))
    child))

(define-function check--column (definition field)
  (with (name (first field) kind (second field) revision (third field)
         direct (record/get (record/get definition 'relationships) name))
    (unless (= kind (or (record/get (record/get definition 'fields) name)
                        direct
                        (record/get (record/get (record/get definition 'derived) name) 'type)))
      (error 'incompatible-query-field))
    (when (>= (length field) 3)
      (let published (and direct (cwp/published-relationship definition name))
        (unless (and published revision (= revision (cwp/revision-ref published)))
          (error 'incompatible-query-link))))))

(define-function check--selection (plan selection)
  (with (pin (first selection) definition (cwp/pinned-definition (cwr/compiled--schema plan) pin)
         fields (rest selection))
    (unless (and definition (= pin (cwp/revision-ref definition)))
      (error 'incompatible-query-type))
    (unless (and fields (list? fields) (not (duplicates (map fields first))))
      (error 'invalid-selection))
    (each field fields
      (let kind (second field)
        (if (and (contains? '(2 3) (length field)) kind
                 (not (contains? '(ordered-many inverse-one) kind)))
            (check--column definition field)
            (= (length field) 4)
            (with (child (first (drop field 3))
                   endpoint (second (record/get (record/get definition 'relationships) (first field))))
              (check--column definition field)
              (unless (and endpoint (= endpoint (first (third (second child)))))
                (error 'incompatible-query-link))
              (check--selection plan (third (second child))))
            (and (= (length field) 5) (contains? '(ordered-many inverse-one) kind))
            (check--selection plan (check--link plan pin field))
            (error 'invalid-selection))))))
```

## Follow visible links

Use the same checked view for the entire projection. The index resolves
both ends and preserves posting order. Missing and unreadable roots or
parents return nil.

A direct link may carry a child projection. Follow only a link present
in the authorized row. A participant identity resolves to the same
UUID in the pinned endpoint type. Keep its visible reference even
when the child is unavailable. A hidden field remains absent.

```rbel code
(define-function select--entity (view ref selection (optional projected) (optional schema))
  (when ref
    (let row (or projected (view 'read ref))
      (when (and row (= (record/get row 'definition_ref) (first selection)))
        (map (filter (rest selection)
               (function (field)
                 (if (contains? '(ordered-many inverse-one) (second field))
                     (view 'link-visible ref (third field))
                     (get (first field) (record/get row 'data)))))
          (function (field)
            (with (name (first field) kind (second field)
                   pin (third field) child (third (drop field 2)))
              (list name
                (if (identical? kind 'ordered-many)
                    (map (view 'outgoing ref pin)
                      (function (key) (select--entity view key child nil schema)))
                    (identical? kind 'inverse-one)
                    (select--entity view (view 'incoming ref pin) child nil schema)
                    (= (length field) 4)
                    (with (value (record/get (record/get row 'data) name)
                           nested (third (second (first (drop field 3))))
                           target (if (and value (symbol? value)
                                           (starts-with? (symbol-to-text value) "cwp://")
                                           (cwp/uuidv7? (drop (symbol-to-text value) 6)))
                                      (list (first ref) (cwp/definition-kind schema (first nested))
                                            (drop (symbol-to-text value) 6))
                                      (when (pair? value) value))
                           data (when target (select--entity view target nested nil schema)))
                      (when value (record/create 'ref value 'value data)))
                    (record/get (record/get row 'data) name))))))))))
```

## Match a declared index

Use `(where assignee status)` with bindings such as
`((assignee sam) (status assigned))`. The key order must match a declaration.
The result holds one projection per readable match, newest entry first.
Check every predicate against the reader's view before selecting fields
or following links. Keys can name stored fields or direct to-one relationships. An
authorized optional link with no target matches a nil binding. A hidden
field or link cannot contribute to the result count, even for nil.


## Bind the parameter

Only the selected definitions participate in validation. A new type in
a later checkpoint leaves an existing query valid.

```rbel code
(define-function prepare--entity-query (session grants query bindings)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         state (cwr/get--graph-state graph) plan (cwr/entity-plan state)
         (tag parameter selection) query
         key (record/get bindings (first parameter))
         filtered (and (identical? (first parameter) 'where)
                       (not (and (contains? '(integer uuid) (second parameter))
                                 (= 2 (length parameter)) (get 'where bindings)))))
    (unless (and (identical? tag 'entity-query) (= (length query) 3)
                 (record? bindings) (list? parameter)
                 (or filtered
                     (and (= (length parameter) 2) (first parameter) (symbol? (first parameter))
                          (= (length bindings) 1)
                          (if (identical? (second parameter) 'integer) (integer? key)
                              (and (identical? (second parameter) 'uuid)
                                   (string? key) (cwp/uuidv7? key))))))
      (error 'invalid-entity-query))
    (check--selection plan selection)
    (if filtered
        (function (view)
          (map (view 'matching (first selection) (rest parameter) bindings)
            (function ((ref row)) (select--entity view ref selection row (cwr/compiled--schema plan)))))
        (let ref (cwr/create--ref graph (cwp/definition-kind (cwr/compiled--schema plan) (first selection)) key)
          (function (view) (select--entity view ref selection nil (cwr/compiled--schema plan)))))))
(export prepare--entity-query)

(define-function execute--entity-query (session grants query bindings)
  ((prepare--entity-query session grants query bindings) (cwr/open--entity-index session grants)))
(export execute--entity-query)
```

## Invoke a named mutation

The input triples map each declared argument and kind to a caller's
parameter. Check the contract and result selection before allowing any
write. The installed definition owns all effects and authorization rules.

```rbel code
(define-function bind--mutation (spec mode arguments parameter bindings)
  (unless (and spec (identical? mode (record/get spec 'mode))
               (= (map arguments (function ((key kind variable)) (list key kind)))
                  (record/get spec 'input)))
    (error 'incompatible-mutation))
  (with (variables (prepend (map arguments third) (first parameter))
         key (record/get bindings (first parameter)))
    (unless (and (record? bindings) (integer? key)
                 (= (length parameter) 2) (identical? (second parameter) 'integer)
                 (all? variables (function (name)
                   (and name (symbol? name) (get name bindings))))
                 (all? bindings (function ((name value)) (contains? variables name))))
      (error 'invalid-mutation-bindings))
    (map arguments (function ((name kind variable))
                     (list name (record/get bindings variable))))))
```

A successful mutation publishes a checkpoint. Open a fresh view for the
result so fields or links that the caller cannot read stay out of the
projection. Retain the invocation reference for the receipt.

```rbel code
(define-function execute--entity-mutation (session grants operation bindings)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         (tag parameter name mode arguments selection) operation
         plan (cwr/entity-plan (cwr/get--graph-state graph))
         owner (cwp/definition-kind (cwr/compiled--schema plan) (first selection))
         definition (record/get (first plan) owner)
         actions (record/get (record/get definition 'policy) 'mutations))
    (unless (identical? tag 'entity-mutation) (error 'invalid-entity-mutation))
    (check--selection plan selection)
    (unless (= (cwp/revision-ref definition) (first selection)) (error 'incompatible-mutation))
    (with (input (bind--mutation (record/get actions name) mode arguments parameter bindings)
           ref (cwr/create--ref graph owner (record/get bindings (first parameter)))
           invocation (cwr/mutate--entity session ref name input grants)
           view (cwr/open--entity-index session grants))
      (record/create 'invocation_ref invocation 'result (select--entity view ref selection nil (cwr/compiled--schema plan))))))
(export execute--entity-mutation)
```
