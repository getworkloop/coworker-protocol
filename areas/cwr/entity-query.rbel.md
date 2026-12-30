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
         link (record/get (second plan) (first pin))
         forward (identical? direction 'ordered-many))
    (unless (and link (= pin (record/get link 'pin))
                 (= owner (record/get link (if forward 'from 'to)))
                 (= (first child) (record/get link (if forward 'to 'from)))
                 (= name (record/get link direction))
                 (= opposite (record/get link (if forward 'inverse-one 'ordered-many))))
      (error 'incompatible-query-link))
    child))

(define-function check--selection (plan selection)
  (with (pin (first selection) definition (record/get (first plan) (first pin))
         fields (rest selection))
    (unless (and definition (= pin (record/get definition 'pin)))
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
      (when row
        (map (filter (rest selection)
               (function (field)
                 (if (contains? '(ordered-many inverse-one) (second field))
                     (view 'link-visible ref (first (third field)))
                     (get (first field) (record/get row 'data)))))
          (function (field)
            (with (name (first field) kind (second field)
                   pin (third field) child (third (drop field 2)))
              (list name
                (if (identical? kind 'ordered-many)
                    (map (view 'outgoing ref (first pin))
                      (function (key) (select--entity view key child)))
                    (identical? kind 'inverse-one)
                    (select--entity view (view 'incoming ref (first pin)) child)
                    (record/get (record/get row 'data) name))))))))))
```

## Bind the parameter

Only the selected definitions participate in validation. A new type in
a later checkpoint leaves an existing query valid.

```rbel code
(define-function execute--entity-query (session grants query bindings)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         (tag parameter selection) query
         key (record/get bindings (first parameter)))
    (unless (and (identical? tag 'entity-query) (= (length query) 3)
                 (= (length parameter) 2) (first parameter) (symbol? (first parameter))
                 (identical? (second parameter) 'integer)
                 (record? bindings) (= (length bindings) 1) (integer? key))
      (error 'invalid-entity-query))
    (check--selection (cwr/entity-plan (cwr/get--graph-state graph)) selection)
    (select--entity (cwr/open--entity-index session grants)
                    (cwr/create--ref graph (first (first selection)) key) selection)))
(export execute--entity-query)
```
