# Publish an authored entity

Give `cwp/compile--entity` the authored record and one publication.
The publication supplies a publisher and pin for the new type, definitions
for its dependencies, and a trusted source of fresh UUIDv7 strings.
It can supply explicit bindings for aliases. The authored record supplies
the fields, links and behavior. The result is an installable entity schema.

Resolve names in fields and mutation inputs against the same snapshot.
The outer optional marker stays on the field. The inner reference pins
one revision, even when another publisher later moves the name.

```rbel code
(namespace cwp)
(unless (get 'cwp/relationship-pin globe identical?)
  (require "pack-composition.rbel.md"))

(define-function compile--kind (snapshot scope kind)
  (if (cwp/optional-field? kind)
      (do (unless (= 2 (length kind)) (error 'invalid-entity-schema))
          (list 'optional (compile--kind snapshot scope (second kind))))
      (and (pair? kind) (identical? 'ref (first kind)))
      (do (unless (= 2 (length kind)) (error 'invalid-entity-schema))
          (list 'ref (cwp/bound-pin snapshot scope (second kind))))
      kind))

(define-function compile--fields (snapshot scope fields)
  (unless (record? fields) (error 'invalid-entity-schema))
  (map fields
    (function ((key kind)) (list key (compile--kind snapshot scope kind)))))

(define-function compile--mutations (snapshot scope mutations)
  (unless (record? mutations) (error 'invalid-entity-schema))
  (map mutations
    (function ((name spec))
      (unless (record? spec) (error 'invalid-entity-schema))
      (list name
        (if (get 'input spec)
            (record/with spec 'input (compile--fields snapshot scope (record/get spec 'input)))
            spec)))))
```

## Publish the relationship once

A relationship names its target and cardinality. An optional inverse
names the public collection at the other end. Both directions share
one contract. The owning entity supplies the inverse target.

The pack provides `(allocate owner key purpose)` as a trusted UUIDv7
source. The owner is a logical type ref. The key is the local relationship
name. The purpose is `logical` or `revision`. Persist the returned schema.
A reinstall or replay reads that schema without invoking the allocator.

```rbel code
(define-function fresh--relationship-id (allocate owner key purpose)
  (let id (allocate owner key purpose)
    (unless (and (string? id) (cwp/uuidv7? id)) (error 'invalid-relationship-id))
    id))

(define-function publish--relationship (contract prior allocate)
  (if (and prior (= contract (record/without prior 'pin))) prior
      (with (owner (cwp/revision-owner (record/get contract 'to))
             key (record/get contract 'name)
             logical (if prior (cwp/logical-ref prior)
                       (text-to-symbol (append "cwp://"
                         (fresh--relationship-id allocate owner key 'logical))))
             revision (fresh--relationship-id allocate owner key 'revision)
             id (text-to-symbol (append (symbol-to-text logical) "@" revision)))
        (record/with contract 'pin (record/create 'type_ref logical 'definition_ref id)))))

(define-function relationship-contract (snapshot scope owner clause)
  (with (key (first clause) spec (second clause) inverse (third clause)
         collection (second inverse))
    (unless (and (list? clause) (contains? '(2 3) (length clause))
                 key (symbol? key) (list? spec) (= 2 (length spec))
                 (contains? '(one optional-one) (first spec)) (symbol? (second spec))
                 (or (= 2 (length clause))
                     (and (list? inverse) (= 2 (length inverse))
                          (identical? 'inverse (first inverse))
                          (list? collection) (= 2 (length collection))
                          (identical? 'ordered-many (first collection))
                          (second collection) (symbol? (second collection)))))
      (error 'invalid-entity-relationship))
    (let link (record/create 'name key 'publisher scope 'cardinality (first spec)
                             'from (cwp/bound-pin snapshot scope (second spec))
                             'to owner 'inverse-one key)
      (if inverse (record/with link 'ordered-many (second collection)) link))))

(define-function compile--relationships (snapshot scope owner clauses allocate previous)
  (with (published nil)
    (each clause clauses
      (with (contract (relationship-contract snapshot scope owner clause)
             key (record/get contract 'name)
             prior (cwp/published-relationship previous key))
        (when (get key published) (error 'invalid-entity-relationship))
        (bel/push (list key (publish--relationship contract prior allocate)) published)))
    ; A rebuild can encounter clauses in a different order. Preserve
    ; the installed contract order when the same names are present.
    (with (before (record/get previous 'relationship-publications)
           unchanged (and before (= (length before) (length published))
                          (all? before (function ((key link)) (get key published))))
           ordered (if unchanged
                       (map before (function ((key link)) (get key published)))
                       (reverse published)))
      (list ordered
            (map (filter ordered (function ((key link)) (not (get 'ordered-many link))))
              (function ((key link))
                (list key (list (record/get link 'cardinality) (record/get link 'from)))))
            (map (filter ordered (function ((key link)) (get 'ordered-many link))) second)))))
```

## Install the definition

A single unfinished type identifies the publishing scope. Supply the
previous compiled schema on a rebuild. A changed endpoint or inverse
gets a fresh relationship revision while retaining the logical identity
associated with its owner and name. As with other publications, changing
a type revision requires the expected previous pin in `replaces`.

```rbel code
(define-function compile--entity (authored publication allocate (optional previous))
  (with (types (record/get publication 'types)
         slots (filter types (function ((key value)) (not (get 'fields value))))
         (key metadata) (first slots) scope (record/get metadata 'publisher)
         name (record/get authored 'name) clauses (record/get authored 'relationships)
         prior (record/get (record/get previous 'types) key)
         snapshot (record/with publication 'bindings
                    (record/get publication 'bindings (map types cwp/default-binding))))
    (unless (and (record? authored) (get 'fields authored) (= 1 (length slots))
                 (list? clauses) (not (record/get publication 'relationships))
                 (not (get 'relationship-publications metadata))
                 (not (get 'relationships metadata))
                 (= (cwp/resolve--entity-name snapshot scope name) (record/get metadata 'pin))
                 (or (not prior) (= (cwp/logical-ref prior) (cwp/logical-ref metadata)))
                 (all? authored (function ((field value))
                   (contains? '(name fields relationships derived indexes read-policy mutations) field))))
      (error 'invalid-entity-schema))
    (with ((published direct links)
           (compile--relationships snapshot scope (cwp/revision-ref metadata) clauses allocate prior)
           definition (record/with metadata 'fields
                        (compile--fields snapshot scope (record/get authored 'fields))))
      (when published
        (set definition (record/with definition 'relationship-publications published)))
      (when direct (set definition (record/with definition 'relationships direct)))
      (each field '(derived indexes read-policy)
        (when (get field authored)
          (set definition (record/with definition field (record/get authored field)))))
      (when (get 'mutations authored)
        (set definition (record/with definition 'mutations
                          (compile--mutations snapshot scope (record/get authored 'mutations)))))
      (cwp/merge--entity-schemas previous
        (record/with snapshot 'types (record/with types key definition) 'relationships links)))))
(export compile--entity)
```

## Describe a mutation capability

A capability names a published creation mutation and the input that
selects its parent. Resolve the existing append guard and require the
same subject and capability in the mutation’s indexed check. Copy the
published inputs without re-declaring any fields.

CWR returns an invocation reference. Its completed outcome contains
`result.entity_ref`, a reference to the mutated type. There is no
separate output declaration in the current mutation language.

```rbel code
(define-function compile--capability (schema id declaration)
  (with ((name action) (record/get declaration 'mutation)
         pin (record/get (cwp/resolve--entity-name schema nil name) 'definition_ref)
         definition (cwp/pinned-definition schema pin)
         spec (record/get (record/get definition 'mutations) action)
         input (record/get spec 'input) scope (record/get declaration 'scope)
         lookup (record/get spec 'lookup) field (third lookup))
    (unless (and (record? declaration) (= (length declaration) 4)
                 (symbol? (record/get declaration 'ref))
                 (string? (record/get declaration 'description))
                 (= (record/get declaration 'mutation) (list name action))
                 (= (record/get spec 'mode) 'create)
                 (= scope (list 'input (second scope)))
                 (= scope (third (record/get spec 'allow)))
                 (= scope (record/get (record/get spec 'link) field))
                 (= 'ref (first (record/get input (second scope))))
                 id (= id (first (drop lookup 3))))
      (error 'invalid-capability))
    (record/create 'id id 'declaration declaration 'input input
                   'output `((returns invocation-ref) (result ((entity_ref (ref ,pin)))))
                   'kind (cwp/definition-kind schema pin))))
(export compile--capability)
```
