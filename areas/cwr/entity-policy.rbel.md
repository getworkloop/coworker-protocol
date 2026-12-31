# Apply an authored mutation

The session writer checks the read, write and named action grants before
calling this module. A create also needs the capability named after the
ordered field, for example `append-backlog`. The actor must be able to
read that collection on the existing parent. Resolve both directions
against the installed link, then stage the parent and child together.

```rbel code
(namespace cwr)
(require "entity-expressions.rbel.md")

(define-function append-target (session grants graph plan ref definition change input)
  (with ((field source) change parent (record/get input (second source))
         link (record/get (record/get (third (rest plan)) (second ref)) field)
         forward (record/get link 'ordered-many)
         inverse (record/get (record/get (third plan) (second parent)) forward)
         declared (cwp/published-relationship definition field)
         (actor instance) (cwr/authorize--operation session
                            (text-to-symbol (append "append-" (symbol-to-text forward))) grants)
         entry (cwr/latest-entry graph parent) row (first entry)
         owner (record/get (first plan) (second parent)))
    (unless (and (identical? instance graph) link row declared (not (cwr/adapter-owned? owner))
                 (= (cwp/revision-ref declared) (cwp/revision-ref link))
                 (= (cwp/revision-ref inverse) (cwp/revision-ref link))
                 (= (record/get link 'source) (second parent))
                 (= (record/get link 'from) (cwr/row-pin row))
                 (= (record/get link 'to) (cwp/revision-ref definition))
                 (cwr/row-visible? actor row owner link graph)
                 (not (cwr/find--entry (second (record/get (second entry) forward))
                                       (cwr/key-path (third ref)))))
      (error 'permission-denied))
    (list parent forward)))
```

## Validate inputs and evaluate expressions

Only input fields declared by the action can enter the evaluator.
An absent optional value leaves the new record without that field.
Effects all see the same committed data. A role granted by one of the
effects cannot authorize another effect in the same mutation.

```rbel code
(define-function action-input (graph schema inputs args)
  (unless (and (record? args) (all? args (function ((key value)) (get key inputs))))
    (error 'invalid-action-input))
  (each entry args
    (with ((key value) entry kind (record/get inputs key))
      (when (and (pair? kind) (= (first kind) 'ref) value (symbol? value)
                 (not (record/get (cwp/pinned-definition schema (second kind)) 'participant)))
        (let claim (record/get (cwr/entity-addresses (cwr/get--graph-state graph)) value)
          (unless (and claim (= value (first claim))) (error 'invalid-action-input))
          (set args (record/with args key (second claim)))))))
  (cwp/project--entity-fields args (record/create 'fields inputs))
  (cwr/check--references graph schema inputs args)
  args)

(define-function action-result (spec evaluate data definition)
  (when (and (get 'require spec) (not (evaluate (record/get spec 'require))))
    (error 'invalid-transition))
  (let relationships (record/get definition 'relationships)
    (each (key expression) (record/get spec 'link)
      (when (get key relationships)
        (let value (evaluate expression)
          (when (or value (get key data))
            (set data (record/with data key value)))))))
  (each effect (record/get spec 'set)
    (with ((key expression) effect value (evaluate expression))
      (when (or value (get key data)
                (not (and (pair? (record/get (record/get definition 'fields) key))
                          (= 'optional (first (record/get (record/get definition 'fields) key))))))
        (set data (record/with data key value)))))
  (cwp/project--entity-fields data (record/create 'fields (cwp/entity-columns definition)))
  data)
```

## Publish once

Derive the new audience only from bound participants in the allowed
roles. This updates the reader list without issuing any graph grants.
An addressable parent needs its own fresh revision for the append.

```rbel code
(define-function apply--mutation (session grants graph state actor ref definition spec name args
                                 revision parent-revision)
  (with (config (first graph) bindings (record/get config 'bindings)
         plan (cwr/entity-plan state) schema (cwr/compiled--schema plan)
         prior (cwr/find--record graph ref (first state)) data (third (rest prior))
         create (= 'create (record/get spec 'mode)) guard (record/get spec 'allow)
         member? (function (who) (record/get bindings who)))
    (unless (and (member? actor)
                 (if create (not prior)
                     (and (cwr/row-visible? actor prior definition nil graph)
                          (identical? actor (record/get data guard)))))
      (error 'permission-denied))
    (when (and prior (not (= (cwr/row-pin prior) (cwp/revision-ref definition))))
      (error 'incompatible-mutation))
    (with (input (action-input graph schema (record/get spec 'input) args)
           change (find (record/get spec 'link)
                    (function ((key source)) (not (get key (record/get definition 'relationships)))))
           target (when change (append-target session grants graph plan ref definition change input))
           parent (first target) forward (second target)
           allowed? (function (who key field)
                      (and target (identical? who actor) (= key parent) (= field forward)))
           evaluate (function (form)
                      (cwr/evaluate--expression form data input actor member? allowed?)))
      (when (and create (not (evaluate guard))) (error 'permission-denied))
      (when (and parent-revision (not parent)) (error 'invalid-entity-revision))
      (with (result (action-result spec evaluate data definition)
             roles (record/get (record/get definition 'read-policy) 'allow)
             readers (if (record/get (record/get definition 'read-policy) 'lookup)
                         (map bindings first)
                         (unique (filter (map roles (function (key) (record/get result key))) member?)))
             revisions (when revision (list (list ref revision)))
             replacement nil)
        (when parent
          (let row (cwr/find--record graph parent (first state))
            (set replacement (list parent (+ 1 (first state)) (third row)
                               (record/with (third (rest row)) forward (list 'append-link ref)))
                 result (record/with result (first change) parent))
            (when parent-revision (bel/push (list parent parent-revision) revisions))))
        ; The subject comes from the checked new links on create and
        ; the committed row on update. The posting always predates this write.
        (when (get 'lookup spec)
          (unless (cwr/indexed-role? graph actor
                    (if create (list ref nil nil result) prior) (record/get spec 'lookup) nil)
            (error 'permission-denied)))
        (unless (identical? config (first graph)) (error 'stale-graph))
        (cwr/publish--mutation graph state actor ref name result readers replacement revisions)))))
(export apply--mutation)
```
