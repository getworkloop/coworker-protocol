# Pack composition

The [pack constructor](cwp.rbel.md#cwp-pack) uses these helpers to combine
local declarations with included packs.

The compiled view collects coworkers' actions, integrations, and default routes
into dispatch tables. It also collects their action capabilities. Parameters
describe setup inputs; resource templates describe the graph's initial state.
The checks below validate that compiled view before a runtime uses it.

```rbel code=compiled-pack-validation
(namespace nil)
(def cwp/compiled-pack-valid? (declaration)
  (and (cwp/record? declaration)
       (all (fn ((key value)) (and key (symbol key))) declaration)
       (all (fn (key) (get key declaration))
            '(ref coworkers integrations bindings parameters resources actions
              action_bindings capabilities))
       (with (actors (record/get declaration 'coworkers)
              integrations (record/get declaration 'integrations)
              bindings (record/get declaration 'bindings)
              actions (record/get declaration 'actions))
         (and (let ref (record/get declaration 'ref) (and ref (symbol ref)))
              actors (cwp/names? actors)
              (proper integrations)
              (all (fn (entry)
                     (and (proper entry) (= 4 (len entry))
                          (all (fn (name) (and name (symbol name))) entry)
                          (mem (cadr (cddr entry)) '(session response action provider)))) integrations)
              (no (dups (map integrations first)))
              (cwp/record? bindings)
              (all (fn ((actor integration))
                     (and actor (symbol actor) (or (no integration) (symbol integration)))) bindings)
              (cwp/record? (record/get declaration 'parameters))
              (cwp/record? (record/get declaration 'resources))
              (all (fn ((name template))
                     (and name (symbol name) (cwp/record? template)
                          (get 'data template)
                          (cwp/names? (record/get template 'readers))))
                   (record/get declaration 'resources))
              (cwp/names? (record/get declaration 'capabilities))
              (cwp/record? actions)
              (all (fn ((key contract))
                     (and (proper key) (= 2 (len key))
                          (all (fn (name) (and name (symbol name))) key)
                          (cwp/contract-valid? contract))) actions)
              (proper (record/get declaration 'required_grants))
              (all (fn (entry)
                     (and (proper entry) (= 3 (len entry))
                          (car entry) (symbol (car entry))
                          (cadr entry) (symbol (cadr entry))
                          (cwp/names? (caddr entry))))
                   (record/get declaration 'required_grants))
              (proper (record/get declaration 'action_bindings))
              (all (fn (entry)
                     (and (proper entry) (mem (len entry) '(3 4))
                          (all (fn (name) (and name (symbol name)))
                               (list (car entry) (cadr entry) (caddr entry)))
                          (if (= 4 (len entry))
                              (cwp/function? (cadr (cddr entry))) t)))
                   (record/get declaration 'action_bindings))))))
```

Coworkers carry their actions and integrations. Packs collect coworker
resources, included packs, resource templates, setup parameters, and authority
requirements. The compiler derives dispatch tables from those coworker edges.

```rbel code=compile-coworker-edges
(def cwp/get--coworker-field-values (field coworkers)
  (if (no coworkers) nil
      (let coworker (car coworkers)
        (append
          (map (record/get coworker field)
               (fn (entry)
                 (if (id field 'actions)
                     (list (list (record/get coworker 'ref) (car entry)) (cadr entry))
                     (id field 'integrations)
                       (cons (car entry) (cons (record/get coworker 'ref) (cdr entry)))
                     (cons (record/get coworker 'ref) entry))))
          (cwp/get--coworker-field-values field (cdr coworkers))))))

(def cwp/compile--coworkers (pack)
  (let coworkers (record/get pack 'coworkers)
    (if (no (some pair coworkers)) pack
        (do
          (if (no (all cwp/coworker-valid? coworkers)) (err 'invalid-coworker-declaration))
          (append
            (keep (fn ((field value))
                    (no (mem field '(coworkers actions integrations bindings action_bindings coworker_resources capabilities)))) pack)
            (list
              (list 'coworkers (map coworkers (fn (coworker) (record/get coworker 'ref))))
              (list 'coworker_resources
                (map coworkers (fn (coworker) (list (record/get coworker 'ref) coworker))))
              (list 'capabilities
                (dedup (append (record/get pack 'capabilities)
                  (map (cwp/get--coworker-field-values 'actions coworkers) (fn ((key contract)) (record/get contract 'capability))))))
              (list 'actions (cwp/get--coworker-field-values 'actions coworkers))
              (list 'integrations (cwp/get--coworker-field-values 'integrations coworkers))
              (list 'action_bindings (cwp/get--coworker-field-values 'action_bindings coworkers))
              (list 'bindings
                (map coworkers (fn (coworker) (list (record/get coworker 'ref)
                                         (record/get coworker 'default_integration)))))))))))
```

An `includes` entry pairs a local namespace with a pack value. Including Roller
as `combat-dice` turns its local `coworker` into `combat-dice/coworker`. Including
it again as `loot-dice` contributes a separate coworker and integration. Nested
inclusions extend the path. Each namespace appears once within its parent.

Composition qualifies declared identities and their reference positions:
integration owners, default bindings, action targets, resource readers, and
required grants. Action names, capabilities, adapter names, and handler functions
retain their meanings. In resource data, `(cwp/ref name)` marks a resource edge;
ordinary symbols remain data. Existing resource and parameter markers follow
their declarations too. A reference outside the included declarations stays
unchanged.

```rbel code=pack-local-names
(def cwp/get--pack-name (namespace name)
  (if namespace (sym (append (nom namespace) "/" (nom name))) name))

(def cwp/create--pack-reference (namespace names name)
  (if (mem name names) (cwp/get--pack-name namespace name) name))

(def cwp/scope--pack-data (value namespace names parameters resources)
  (if (or (atom value) (cwp/function? value)) value
      (id (car value) 'cwp/ref)
        (if (and (proper value) (= 2 (len value)))
            (list 'cwp/ref (cwp/create--pack-reference namespace names (cadr value)))
            (err 'invalid-pack-reference))
      (id (car value) 'cwr/resource)
        (if (and (proper value) (= 2 (len value)))
            (list 'cwr/resource (cwp/create--pack-reference namespace resources (cadr value)))
            (err 'invalid-pack-reference))
      (id (car value) 'cwr/parameter)
        (if (and (proper value) (cdr value))
            (cons 'cwr/parameter
              (cons (cwp/create--pack-reference namespace parameters (cadr value)) (cddr value)))
            (err 'invalid-pack-reference))
      (cons (cwp/scope--pack-data (car value) namespace names parameters resources)
            (cwp/scope--pack-data (cdr value) namespace names parameters resources))))

(def cwp/resolve--pack-data (value)
  (if (or (atom value) (cwp/function? value)) value
      (id (car value) 'cwp/ref) (cadr value)
      (cons (cwp/resolve--pack-data (car value)) (cwp/resolve--pack-data (cdr value)))))
```

Only local references acquire the namespace. Both packs can still refer to
the same game master outside the pack.

```rbel example=local-reference
(cwp/create--pack-reference 'combat-dice '(coworker) 'coworker)
=> combat-dice/coworker

(cwp/create--pack-reference 'combat-dice '(coworker) 'gm)
=> gm
```

Scoping follows the declaration fields. Software handlers and action validators
are passed through as function values, so inclusion preserves their code and
lexical bindings.

```rbel code=scope-pack-declarations
(def cwp/scope--coworker (coworker namespace names)
  (put 'ref (list (cwp/get--pack-name namespace (record/get coworker 'ref)))
    (put 'integrations
      (list (map (record/get coworker 'integrations) (fn (entry) (cons (cwp/get--pack-name namespace (car entry)) (cdr entry)))))
      (put 'default_integration
        (list (cwp/create--pack-reference namespace names (record/get coworker 'default_integration)))
        (put 'action_bindings
          (list (map (record/get coworker 'action_bindings) (fn (entry) (cons (cwp/create--pack-reference namespace names (car entry)) (cdr entry))))) coworker)))))

(def cwp/scope--pack (pack namespace)
  (withs (actors (record/get pack 'coworkers)
          integrations (map (record/get pack 'integrations) first)
          resources (map (record/get pack 'resources) first)
          parameters (map (record/get pack 'parameters) first)
          names (append actors integrations resources))
    (list
      (list 'coworkers (map actors (fn (name) (cwp/get--pack-name namespace name))))
      (list 'coworker_resources
        (map (record/get pack 'coworker_resources)
             (fn ((name coworker))
               (list (cwp/get--pack-name namespace name) (cwp/scope--coworker coworker namespace names)))))
      (list 'integrations
        (map (record/get pack 'integrations)
             (fn ((ref actor adapter mode))
               (list (cwp/get--pack-name namespace ref)
                     (cwp/create--pack-reference namespace names actor) adapter mode))))
      (list 'bindings
        (map (record/get pack 'bindings)
             (fn ((actor integration))
               (list (cwp/create--pack-reference namespace names actor)
                     (cwp/create--pack-reference namespace names integration)))))
      (list 'parameters
        (map (record/get pack 'parameters) (fn ((name schema)) (list (cwp/get--pack-name namespace name) schema))))
      (list 'resources
        (map (record/get pack 'resources)
             (fn ((name template))
               (if (no (and (cwp/record? template) (get 'data template)))
                   (err 'invalid-pack-declaration))
               (list (cwp/get--pack-name namespace name)
                 (put 'readers
                   (list (map (record/get template 'readers) (fn (actor) (cwp/create--pack-reference namespace names actor))))
                   (put 'data
                     (list (cwp/scope--pack-data (record/get template 'data)
                                         namespace names parameters resources)) template))))))
      (list 'actions
        (map (record/get pack 'actions)
             (fn ((key contract))
               (list (list (cwp/create--pack-reference namespace names (car key)) (cadr key)) contract))))
      (list 'action_bindings
        (map (record/get pack 'action_bindings)
             (fn (entry)
               (cons (cwp/create--pack-reference namespace names (car entry))
                 (cons (cwp/create--pack-reference namespace names (cadr entry)) (cddr entry))))))
      (list 'capabilities (record/get pack 'capabilities))
      (list 'required_grants
        (map (record/get pack 'required_grants)
             (fn ((ref actor operations))
               (list (cwp/get--pack-name namespace ref)
                     (cwp/create--pack-reference namespace names actor) operations)))))))
```

The constructor checks combined declarations and returns the original pack
value. Graph creation combines them again with the namespaces chosen by the
including pack. Conflicting declarations fail validation. Reusing a pack under
different namespaces is allowed; recursive inclusion is an error.

```rbel code=pack-inclusion
(def cwp/get--pack-field-values (field declarations)
  (if (no declarations) nil
      (append (record/get (car declarations) field)
              (cwp/get--pack-field-values field (cdr declarations)))))

(def cwp/compose--pack-tree (declaration ancestors)
  (if (no (and (cwp/record? declaration)
               (record/get declaration 'ref) (symbol (record/get declaration 'ref))
               (cwp/record? (record/get declaration 'includes))
               (all (fn ((namespace pack)) (and namespace (symbol namespace)))
                    (record/get declaration 'includes))))
      (err 'invalid-pack-declaration))
  (if (mem declaration ancestors id) (err 'recursive-pack-inclusion))
  (withs (local (cwp/compile--coworkers declaration)
          parts
           (cons local
             (map (record/get declaration 'includes)
                  (fn ((namespace pack))
                    (cwp/scope--pack
                      (cwp/compose--pack-tree pack (cons declaration ancestors)) namespace))))
          fields '(coworkers coworker_resources integrations bindings parameters resources actions
                   action_bindings capabilities required_grants)
          combined (keep (fn ((key value)) (no (mem key (join 'includes fields)))) local))
    (map fields (fn (field)
           (let values (cwp/get--pack-field-values field parts)
             (set combined
               (append combined (list (list field
                 (if (id field 'capabilities) (dedup values) values))))))))
    combined))
```

Resolve resource references after all included packs have their final names.

```rbel code=resolve-pack
(def cwp/compose--pack (declaration)
  (let combined (cwp/compose--pack-tree declaration nil)
    (put 'resources
      (list (map (record/get combined 'resources)
                 (fn ((name template))
                   (if (no (and (cwp/record? template) (get 'data template)))
                       (err 'invalid-pack-declaration))
                   (list name (put 'data (list (cwp/resolve--pack-data (record/get template 'data))) template)))))
      combined)))
```

Authors declare actions on coworkers. Only the compiler may supply the
combined action and integration tables.

```rbel code=pack-authoring
(def cwp/pack-authoring-valid? (declaration)
  (and (cwp/record? declaration)
       (no (some (fn (field) (get field declaration))
                 '(actions integrations bindings action_bindings coworker_resources)))
       (proper (record/get declaration 'coworkers))
       (all cwp/coworker-valid? (record/get declaration 'coworkers))
       (all (fn ((namespace pack)) (cwp/pack-authoring-valid? pack))
            (record/get declaration 'includes))))
```

Grant names must be unique across the combined pack. Each combination of
coworker, integration and action can select only one handler.

```rbel code=unique-grants-and-bindings
(def cwp/unique-grants-and-bindings? (pack)
  (and (no (dups (map (record/get pack 'required_grants) first)))
       (no (dups (map (record/get pack 'action_bindings) (fn (entry) (list (car entry) (cadr entry) (caddr entry))))))))
```
