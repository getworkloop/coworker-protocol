# Entity queries

A query is a value. A graph can supply it directly or use the output of
the [i2 compiler](../../projects/teamworkloop/i2/README.md). Both paths
bind one integer parameter to a local entity key. CWR supplies the graph
and actor from the session.

```rbel code
(namespace cwr)
(require "entity-index.rbel.md")
```

## Check the selected definitions

A selection starts with a type pin. A scalar names its CWP kind. A link
names the direction, relationship pin, opposite field and nested selection.
Check the two endpoint pins and field names before reading any rows, even
when the root is hidden or the list is empty.

```rbel code
(define-function check--link (plan owner field)
  (with ((name direction pin opposite child) field
         link (second (find (second plan) (function ((key item)) (= pin (cwp/revision-ref item)))))
         forward (identical? direction 'ordered-many))
    (unless (and link (= pin (cwp/revision-ref link))
                 (= owner (record/get link (if forward 'from 'to)))
                 (= (first child) (record/get link (if forward 'to 'from)))
                 (= name (record/get link direction))
                 (= opposite (record/get link (if forward 'inverse-one 'ordered-many))))
      (error 'incompatible-query-link))
    child))

(define-function check--selection (plan selection)
  (with (pin (first selection) definition (cwp/pinned-definition (cwr/compiled--schema plan) pin)
         fields (rest selection))
    (unless (and definition (= pin (cwp/revision-ref definition)))
      (error 'incompatible-query-type))
    (unless (and fields (list? fields) (not (duplicates (map fields first))))
      (error 'invalid-selection))
    (each field fields
      (with (name (first field) kind (second field))
        (if (and (= (length field) 2) (contains? '(symbol text) kind))
            (unless (= kind (record/get (record/get definition 'fields) name))
              (error 'incompatible-query-field))
            (and (= (length field) 5) (contains? '(ordered-many inverse-one) kind))
            (check--selection plan (check--link plan pin field))
            (error 'invalid-selection))))))
```

## Follow visible links

Use the same checked view for the entire projection. The index resolves
both ends and preserves posting order. Missing and unreadable roots or
parents return nil.

```rbel code
(define-function select--entity (view ref selection)
  (when ref
    (let row (view 'read ref)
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
                      (function (key) (select--entity view key child)))
                    (identical? kind 'inverse-one)
                    (select--entity view (view 'incoming ref pin) child)
                    (record/get (record/get row 'data) name))))))))))
```

## Bind the parameter

Only the selected definitions participate in validation. A new type in
a later checkpoint leaves an existing query valid.

```rbel code
(define-function prepare--entity-query (session grants query bindings)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         plan (cwr/entity-plan (cwr/get--graph-state graph))
         (tag parameter selection) query
         key (record/get bindings (first parameter)))
    (unless (and (identical? tag 'entity-query) (= (length query) 3)
                 (= (length parameter) 2) (first parameter) (symbol? (first parameter))
                 (identical? (second parameter) 'integer)
                 (record? bindings) (= (length bindings) 1) (integer? key))
      (error 'invalid-entity-query))
    (check--selection plan selection)
    (let ref (cwr/create--ref graph (cwp/definition-kind (cwr/compiled--schema plan) (first selection)) key)
      (function (view) (select--entity view ref selection)))))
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
      (record/create 'invocation_ref invocation 'result (select--entity view ref selection)))))
(export execute--entity-mutation)
```
