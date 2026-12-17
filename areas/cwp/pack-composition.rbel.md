# Pack composition

The [pack constructor](cwp.rbel.md#cwp-pack) uses these helpers to combine
local declarations with included packs.

The compiled view collects coworkers' actions, integrations, and default routes
into dispatch tables. It also collects their action capabilities. Parameters
describe setup inputs; resource templates describe the graph's initial state.
The checks below validate that compiled view before a runtime uses it.

```rbel code=compiled-pack-validation
(namespace cwp)
(def compiled-pack-valid? (declaration)
  (and (record? declaration)
       (all? declaration (fn ((key value)) (and key (symbol? key))))
       (all? '(ref coworkers integrations bindings parameters resources actions
              action_bindings capabilities) (fn (key) (get key declaration)))
       (bel/with (actors (record/get declaration 'coworkers)
              integrations (record/get declaration 'integrations)
              bindings (record/get declaration 'bindings)
              actions (record/get declaration 'actions))
         (and (let ref (record/get declaration 'ref) (and ref (symbol? ref)))
              actors (cwp/names? actors)
              (list? integrations)
              (all? integrations
                    (fn (entry)
                      (and (list? entry) (= 4 (length entry))
                           (all? entry (fn (name) (and name (symbol? name))))
                           (contains? '(session response action provider) (second (drop entry 2))))))
              (not (duplicates (map integrations first)))
              (record? bindings)
              (all? bindings
                    (fn ((actor integration))
                      (and actor (symbol? actor) (or (not integration) (symbol? integration)))))
              (record? (record/get declaration 'parameters))
              (record? (record/get declaration 'resources))
              (all? (record/get declaration 'resources)
                    (fn ((name template))
                      (and name (symbol? name) (record? template)
                           (get 'data template)
                           (cwp/names? (record/get template 'readers)))))
              (cwp/names? (record/get declaration 'capabilities))
              (record? actions)
              (all? actions
                    (fn ((key contract))
                      (and (list? key) (= 2 (length key))
                           (all? key (fn (name) (and name (symbol? name))))
                           (cwp/contract-valid? contract))))
              (list? (record/get declaration 'required_grants))
              (all? (record/get declaration 'required_grants)
                    (fn (entry)
                      (and (list? entry) (= 3 (length entry))
                           (first entry) (symbol? (first entry))
                           (second entry) (symbol? (second entry))
                           (cwp/names? (third entry)))))
              (list? (record/get declaration 'action_bindings))
              (all? (record/get declaration 'action_bindings)
                    (fn (entry)
                      (and (list? entry) (contains? '(3 4) (length entry))
                           (all? (list (first entry) (second entry) (third entry)) (fn (name) (and name (symbol? name))))
                           (if (= 4 (length entry))
                               (cwp/function? (second (drop entry 2))) t))))))))
(export compiled-pack-valid?)
```

Coworkers carry their actions and integrations. Packs collect coworker
resources, included packs, resource templates, setup parameters, and authority
requirements. The compiler derives dispatch tables from those coworker edges.

```rbel code=compile-coworker-edges
(def get--coworker-field-values (field coworkers)
  (if (not coworkers) nil
      (let coworker (first coworkers)
        (append
          (map (record/get coworker field)
               (fn (entry)
                 (if (identical? field 'actions)
                     (list (list (record/get coworker 'ref) (first entry)) (second entry))
                     (identical? field 'integrations)
                       (prepend (prepend (rest entry) (record/get coworker 'ref)) (first entry))
                     (prepend entry (record/get coworker 'ref)))))
          (get--coworker-field-values field (rest coworkers))))))

(def compile--coworkers (pack)
  (let coworkers (record/get pack 'coworkers)
    (if (not (any? coworkers pair?)) pack
        (do
          (if (not (all? coworkers cwp/coworker-valid?)) (error 'invalid-coworker-declaration))
          (append
            (filter pack (fn ((field value))
                    (not (contains? '(coworkers actions integrations bindings action_bindings coworker_resources capabilities) field))))
            (list
              (list 'coworkers (map coworkers (fn (coworker) (record/get coworker 'ref))))
              (list 'coworker_resources
                (map coworkers (fn (coworker) (list (record/get coworker 'ref) coworker))))
              (list 'capabilities
                (union (record/get pack 'capabilities)
                       (map (get--coworker-field-values 'actions coworkers)
                            (fn ((key contract)) (record/get contract 'capability)))))
              (list 'actions (get--coworker-field-values 'actions coworkers))
              (list 'integrations (get--coworker-field-values 'integrations coworkers))
              (list 'action_bindings (get--coworker-field-values 'action_bindings coworkers))
              (list 'bindings
                (map coworkers (fn (coworker) (list (record/get coworker 'ref)
                                         (record/get coworker 'default_integration)))))))))))
(export compile--coworkers)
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
(def get--pack-name (namespace name)
  (if namespace (text-to-symbol (append (symbol-to-text namespace) "/" (symbol-to-text name))) name))

(def create--pack-reference (namespace names name)
  (if (contains? names name) (get--pack-name namespace name) name))

(def scope--pack-data (value namespace names parameters resources)
  (if (or (atom value) (cwp/function? value)) value
      (identical? (bel/car value) 'cwp/ref)
        (if (and (list? value) (= 2 (length value)))
            (list 'cwp/ref (create--pack-reference namespace names (second value)))
            (error 'invalid-pack-reference))
      (identical? (bel/car value) 'cwr/resource)
        (if (and (list? value) (= 2 (length value)))
            (list 'cwr/resource (create--pack-reference namespace resources (second value)))
            (error 'invalid-pack-reference))
      (identical? (bel/car value) 'cwr/parameter)
        (if (and (list? value) (bel/cdr value))
            (prepend (prepend (drop value 2) (create--pack-reference namespace parameters (second value)))
              'cwr/parameter)
            (error 'invalid-pack-reference))
      (bel/cons (scope--pack-data (bel/car value) namespace names parameters resources)
            (scope--pack-data (bel/cdr value) namespace names parameters resources))))

(def resolve--pack-data (value)
  (if (or (atom value) (cwp/function? value)) value
      (identical? (bel/car value) 'cwp/ref) (second value)
      (bel/cons (resolve--pack-data (bel/car value)) (resolve--pack-data (bel/cdr value)))))
(export create--pack-reference)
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
(def scope--coworker (coworker namespace names)
  (put 'ref (list (get--pack-name namespace (record/get coworker 'ref)))
    (put 'integrations
      (list (map (record/get coworker 'integrations) (fn (entry) (prepend (rest entry) (get--pack-name namespace (first entry))))))
      (put 'default_integration
        (list (create--pack-reference namespace names (record/get coworker 'default_integration)))
        (put 'action_bindings
          (list (map (record/get coworker 'action_bindings) (fn (entry) (prepend (rest entry) (create--pack-reference namespace names (first entry)))))) coworker)))))

(def scope--pack (pack namespace)
  (with (actors (record/get pack 'coworkers)
          integrations (map (record/get pack 'integrations) first)
          resources (map (record/get pack 'resources) first)
          parameters (map (record/get pack 'parameters) first)
          names (append actors integrations resources))
    (list
      (list 'coworkers (map actors (fn (name) (get--pack-name namespace name))))
      (list 'coworker_resources
        (map (record/get pack 'coworker_resources)
             (fn ((name coworker))
               (list (get--pack-name namespace name) (scope--coworker coworker namespace names)))))
      (list 'integrations
        (map (record/get pack 'integrations)
             (fn ((ref actor adapter mode))
               (list (get--pack-name namespace ref)
                     (create--pack-reference namespace names actor) adapter mode))))
      (list 'bindings
        (map (record/get pack 'bindings)
             (fn ((actor integration))
               (list (create--pack-reference namespace names actor)
                     (create--pack-reference namespace names integration)))))
      (list 'parameters
        (map (record/get pack 'parameters) (fn ((name schema)) (list (get--pack-name namespace name) schema))))
      (list 'resources
        (map (record/get pack 'resources)
             (fn ((name template))
               (if (not (and (record? template) (get 'data template)))
                   (error 'invalid-pack-declaration))
               (list (get--pack-name namespace name)
                 (put 'readers
                   (list (map (record/get template 'readers) (fn (actor) (create--pack-reference namespace names actor))))
                   (put 'data
                     (list (scope--pack-data (record/get template 'data)
                                         namespace names parameters resources)) template))))))
      (list 'actions
        (map (record/get pack 'actions)
             (fn ((key contract))
               (list (list (create--pack-reference namespace names (first key)) (second key)) contract))))
      (list 'action_bindings
        (map (record/get pack 'action_bindings)
             (fn (entry)
               (prepend (prepend (drop entry 2) (create--pack-reference namespace names (second entry)))
                 (create--pack-reference namespace names (first entry))))))
      (list 'capabilities (record/get pack 'capabilities))
      (list 'required_grants
        (map (record/get pack 'required_grants)
             (fn ((ref actor operations))
               (list (get--pack-name namespace ref)
                     (create--pack-reference namespace names actor) operations)))))))
```

The constructor checks combined declarations and returns the original pack
value. Graph creation combines them again with the namespaces chosen by the
including pack. Conflicting declarations fail validation. Reusing a pack under
different namespaces is allowed; recursive inclusion is an error.

```rbel code=pack-inclusion
(def get--pack-field-values (field declarations)
  (if (not declarations) nil
      (append (record/get (first declarations) field)
              (get--pack-field-values field (rest declarations)))))

(def compose--pack-tree (declaration ancestors)
  (if (not (and (record? declaration)
               (record/get declaration 'ref) (symbol? (record/get declaration 'ref))
               (record? (record/get declaration 'includes))
               (all? (record/get declaration 'includes) (fn ((namespace pack)) (and namespace (symbol? namespace))))))
      (error 'invalid-pack-declaration))
  (if (bel/mem declaration ancestors id) (error 'recursive-pack-inclusion))
  (with (local (compile--coworkers declaration)
          parts
           (prepend (map (record/get declaration 'includes)
                  (fn ((namespace pack))
                    (scope--pack
                      (compose--pack-tree pack (prepend ancestors declaration)) namespace)))
             local)
          fields '(coworkers coworker_resources integrations bindings parameters resources actions
                   action_bindings capabilities required_grants)
          combined (filter local (fn ((key value)) (not (contains? (join 'includes fields) key)))))
    (map fields (fn (field)
           (let values (get--pack-field-values field parts)
             (set combined
               (append combined (list (list field
                 (if (identical? field 'capabilities) (unique values) values))))))))
    combined))
```

Resolve resource references after all included packs have their final names.

```rbel code=resolve-pack
(def compose--pack (declaration)
  (let combined (compose--pack-tree declaration nil)
    (put 'resources
      (list (map (record/get combined 'resources)
                 (fn ((name template))
                   (if (not (and (record? template) (get 'data template)))
                       (error 'invalid-pack-declaration))
                   (list name (put 'data (list (resolve--pack-data (record/get template 'data))) template)))))
      combined)))
(export compose--pack)
```

Authors declare actions on coworkers. Only the compiler may supply the
combined action and integration tables.

```rbel code=pack-authoring
(def pack-authoring-valid? (declaration)
  (and (record? declaration)
       (not (any? '(actions integrations bindings action_bindings coworker_resources)
                 (fn (field) (get field declaration))))
       (list? (record/get declaration 'coworkers))
       (all? (record/get declaration 'coworkers) cwp/coworker-valid?)
       (all? (record/get declaration 'includes) (fn ((namespace pack)) (pack-authoring-valid? pack)))))
(export pack-authoring-valid?)
```

Grant names must be unique across the combined pack. Each combination of
coworker, integration and action can select only one handler.

```rbel code=unique-grants-and-bindings
(def unique-grants-and-bindings? (pack)
  (and (not (duplicates (map (record/get pack 'required_grants) first)))
       (not (duplicates (map (record/get pack 'action_bindings) (fn (entry) (list (first entry) (second entry) (third entry))))))))
(export unique-grants-and-bindings?)
```
