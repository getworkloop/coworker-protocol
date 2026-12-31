# Check an authored policy

A role names a relationship to a participant. Only the graph can
supply the actor. Reject a role that names ordinary data, even if a
value in that column could spell the name of a participant.

```rbel code
(namespace cwp)
(require "entity-expressions.rbel.md")

(define-function role-kind? (schema kind)
  (when (and (pair? kind) (= 'optional (first kind))) (set kind (second kind)))
  (and (pair? kind) (= 'ref (first kind))
       (record/get (cwp/pinned-definition schema (second kind)) 'participant)))

(define-function policy-link (schema definition field)
  (or (cwp/published-relationship definition field)
      (find (record/get schema 'relationships)
        (function (link)
          (and (= field (record/get link 'ordered-many))
               (= (cwp/revision-ref definition) (record/get link 'from)))))))

(define-function role-link? (definition schema key)
  (with (link (cwp/published-relationship definition key)
         spec (record/get (record/get definition 'relationships) key))
    (and spec link (not (get 'ordered-many link))
         (= (record/get link 'to) (cwp/revision-ref definition))
         (= (record/get link 'from) (second spec))
         (= (record/get link 'cardinality) (first spec))
         (record/get (cwp/pinned-definition schema (second spec)) 'participant))))
```

## Check effects against the published endpoints

A creation guard must name the very input and ordered collection the
effect will append to. An update instead names an existing role. Neither
can replace a link through a scalar assignment.

```rbel code
(define-function check--assignments (effects kinds prior inputs participant? create)
  (when create
    (each (key kind) kinds
      (unless (or (get key effects) (cwp/optional-field? kind))
        (error 'invalid-entity-policy))))
  (each (key expression) effects
    (unless (get key kinds) (error 'invalid-entity-policy))
    (cwp/check--expression expression prior inputs (record/get kinds key) participant?)))

(define-function valid-lookup? (spec schema definition)
  (let lookup (record/get spec 'lookup)
    (or (not (get 'lookup spec))
        (and (list? lookup) (> (length lookup) 3)
             (cwp/publication-ref? (first lookup)) (symbol? (second lookup))
             (or (= (third lookup) 'self) (policy-link schema definition (third lookup))
                 (let kind (record/get (record/get definition 'fields) (third lookup))
                   (and (pair? kind) (= 'ref (first kind)))))
             (all? (drop lookup 3) (function (value) (or (not value) (symbol? value))))))))

(define-function check--mutation (schema definition spec role? participant?)
  (with (fields (record/get definition 'fields) mode (record/get spec 'mode)
         inputs (record/get spec 'input) effects (record/get spec 'set)
         guard (record/get spec 'allow) links (record/get spec 'link)
         roles (cwp/relationship-fields definition)
         create (= mode 'create) prior (unless create (cwp/entity-columns definition)))
    (unless (and (record? spec) (record? inputs) (or effects links)
                 (record? effects) (record? links) (valid-lookup? spec schema definition)
                 (all? spec (function ((key value))
                   (contains? '(mode input allow lookup require set link) key))))
      (error 'invalid-entity-policy))
    (let parents (filter links (function ((key value)) (not (get key roles))))
      (if create
          (do
            (unless (= 1 (length parents)) (error 'invalid-entity-policy))
            (with ((field source) (first parents) link (policy-link schema definition field))
              (unless (and link (record/get link 'ordered-many)
                           (= (record/get link 'to) (cwp/revision-ref definition))
                           (= field (record/get link 'inverse-one))
                           (= source (list 'input (second source)))
                           (= (record/get inputs (second source)) (list 'ref (record/get link 'from)))
                           (= guard (list 'can-append? 'actor source (record/get link 'ordered-many))))
                (error 'invalid-entity-policy))
              (cwp/check--expression guard nil inputs 'boolean participant?)))
          (unless (and (= mode 'update) (not parents) (role? guard))
            (error 'invalid-entity-policy))))
    (when (get 'require spec)
      (cwp/check--expression (record/get spec 'require) prior inputs 'boolean participant?))
    (check--assignments effects fields prior inputs participant? create)
    (check--assignments (filter links (function ((key value)) (get key roles)))
                        roles prior inputs participant? create)))
```

## Check the read rules

An explicit `lookup` gives the single role `indexed` to a bound actor
when a current posting exists for (subject, actor, literal values). The subject
is `self`, a published relationship or a typed reference field. A forward reference to a pinned
type stays closed until the index is installed. A mutation lookup adds a condition to its existing
creation guard or update role. It cannot authorize a write by itself. The indexed type must protect its own writes.


The field groups are disjoint. A missing rule never grants access.
A new publication can retain a relationship on an earlier revision
of the same logical type. Execution still checks exact endpoint pins.

```rbel code
(define-function check--entity-policy (definition schema)
  (with (policy (record/get definition 'read-policy) fields (record/get definition 'fields)
         actions (record/get definition 'mutations)
         participant? (function (kind) (role-kind? schema kind))
         relationships (cwp/relationship-fields definition)
         role? (function (key) (role-link? definition schema key))
         lookup (record/get policy 'lookup)
         roles? (function (keys) (if lookup (= keys '(indexed))
                                    (and keys (list? keys) (all? keys role?))))
         groups (record/get policy 'fields) links (record/get policy 'links) seen nil)
    (unless (and (not (get 'policy definition)) (record? policy)
                 (all? policy (function ((key value)) (contains? '(allow fields links lookup) key)))
                 (valid-lookup? policy schema definition)
                 (roles? (record/get policy 'allow))
                 (list? groups) (record? links) (record? actions))
      (error 'invalid-entity-policy))
    (each group groups
      (let (names roles) group
        (unless (and (= 2 (length group)) names (list? names) (roles? roles))
          (error 'invalid-entity-policy))
        (each key names
          (unless (and (not (contains? seen key))
                       (or (get key fields) (get key (record/get definition 'derived))))
            (error 'invalid-entity-policy))
          (bel/push key seen))))
    (each entry links
      (unless (and (or (get (first entry) relationships)
                       (policy-link schema definition (first entry)))
                   (roles? (second entry)))
        (error 'invalid-entity-policy)))
    (each action actions
      (unless (and (first action) (symbol? (first action))) (error 'invalid-entity-policy))
      (check--mutation schema definition (second action) role? participant?))
    t))
(export check--entity-policy)
```
