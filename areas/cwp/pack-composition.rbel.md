# Pack composition

The [pack constructor](cwp.rbel.md#cwp-pack) uses these helpers to combine
local declarations with included packs.

The compiled view collects coworkers' actions, integrations, and default routes
into dispatch tables. It also collects their action capabilities. Parameters
describe setup inputs; resource templates describe the graph's initial state.
The checks below validate that compiled view before a runtime uses it.

```rbel code=compiled-pack-validation
(namespace cwp)
(define-function compiled-pack-valid? (declaration)
  (and (record? declaration)
       (all? declaration (function ((key value)) (and key (symbol? key))))
       (all? '(ref coworkers integrations bindings parameters resources actions
              action_bindings capabilities) (function (key) (get key declaration)))
       (bel/with (actors (record/get declaration 'coworkers)
              integrations (record/get declaration 'integrations)
              bindings (record/get declaration 'bindings)
              actions (record/get declaration 'actions))
         (and (let ref (record/get declaration 'ref) (and ref (symbol? ref)))
              (or actors (record/get (record/get declaration 'entity_schema) 'types))
              (cwp/names? actors)
              (list? integrations)
              (all? integrations
                    (function (entry)
                      (and (list? entry) (= 4 (length entry))
                           (all? entry (function (name) (and name (symbol? name))))
                           (contains? '(session response action provider) (second (drop entry 2))))))
              (not (duplicates (map integrations first)))
              (record? bindings)
              (all? bindings
                    (function ((actor integration))
                      (and actor (symbol? actor) (or (not integration) (symbol? integration)))))
              (record? (record/get declaration 'parameters))
              (record? (record/get declaration 'resources))
              (all? (record/get declaration 'resources)
                    (function ((name template))
                      (and name (symbol? name) (record? template)
                           (get 'data template)
                           (cwp/names? (record/get template 'readers)))))
              (cwp/names? (record/get declaration 'capabilities))
              (record? actions)
              (all? actions
                    (function ((key contract))
                      (and (list? key) (= 2 (length key))
                           (all? key (function (name) (and name (symbol? name))))
                           (cwp/contract-valid? contract))))
              (list? (record/get declaration 'required_grants))
              (all? (record/get declaration 'required_grants)
                    (function (entry)
                      (and (list? entry) (= 3 (length entry))
                           (first entry) (symbol? (first entry))
                           (second entry) (symbol? (second entry))
                           (cwp/names? (third entry)))))
              (list? (record/get declaration 'action_bindings))
              (all? (record/get declaration 'action_bindings)
                    (function (entry)
                      (and (list? entry) (contains? '(3 4) (length entry))
                           (all? (list (first entry) (second entry) (third entry)) (function (name) (and name (symbol? name))))
                           (if (= 4 (length entry))
                               (cwp/function? (second (drop entry 2))) t))))))))
(export compiled-pack-valid?)
```

## Entity definitions

A pack can supply an [entity schema](entity.rbel.md#entity-schemas) on
its own. The including pack supplies the people who will use it.
Resource kinds are permanent across pack namespaces. Including the same
declaration twice shares one definition. Two publishers can bind the
same short name to different kinds.

```rbel code=entity-schema-validation
(define-function entity-name? (name)
  (and name (symbol? name) (not (starts-with? (symbol-to-text name) "~"))))

(define-function uuidv7? (key)
  (and (= (length key) 36)
       (with (group-two (drop key 8) group-three (drop group-two 5)
              group-four (drop group-three 5) group-five (drop group-four 5))
         (and (all? (list group-two group-three group-four group-five)
                    (function (group) (identical? (first group) \-)))
              (identical? (second group-three) \7)
              (contains? "89ab" (second group-four))
              (all? (list (take key 8) (take (rest group-two) 4)
                          (take (rest group-three) 4) (take (rest group-four) 4)
                          (rest group-five))
                    (function (part)
                      (all? part (function (digit) (contains? "0123456789abcdef" digit)))))))))

(export uuidv7?)

(define-function current-ref? (value)
  (and value (symbol? value)
       (let text (symbol-to-text value)
         (and (starts-with? text "cwp://") (uuidv7? (drop text 6))))))

(define-function revision-key (value)
  (text-to-symbol (append "cwp://" (drop (symbol-to-text value) 43))))

(define-function revision-owner (value)
  (text-to-symbol (take (symbol-to-text value) 42)))

(define-function publication-ref? (value)
  (and value (symbol? value)
       (let text (symbol-to-text value)
         (and (= 79 (length text)) (identical? (first (drop text 42)) \@)
              (current-ref? (revision-owner value)) (uuidv7? (drop text 43))
              (not (= (revision-owner value) (revision-key value)))))))
(export publication-ref?)
(export revision-key)
(export revision-owner)

(define-function entity-pin? (pin)
  (and (record? pin) (= (map pin first) '(type_ref definition_ref))
       (let id (record/get pin 'definition_ref)
         (and (publication-ref? id) (= (revision-owner id) (record/get pin 'type_ref))))))
(export entity-pin?)

(define-function logical-ref (definition)
  (record/get (record/get definition 'pin) 'type_ref))

(define-function revision-ref (definition)
  (record/get (record/get definition 'pin) 'definition_ref))

(define-function entity-kind (types ref)
  (first (find types (function ((key definition)) (= ref (logical-ref definition))))))
(export entity-kind)

(export logical-ref)
(export revision-ref)

(define-function pinned-definition (schema id)
  (let definition (record/get (record/get schema 'definitions) id)
    (when (and definition (= id (revision-ref definition))) definition)))
(export pinned-definition)

(define-function definition-kind (schema id)
  (let definition (pinned-definition schema id)
    (when definition (entity-kind (record/get schema 'types) (logical-ref definition)))))
(export definition-kind)

; Policies are data. A rule admits every existing reader, or readers
; named by at least one of the listed symbol fields.
(define-function audience? (rule fields)
  (or (identical? rule 'readers)
      (and rule (list? rule)
           (all? rule (function (key) (identical? 'symbol (record/get fields key)))))))

(define-function literal? (value kind)
  (if (identical? kind 'symbol) (entity-name? value)
      (identical? kind 'text) (string? value)))

(define-function mutation? (name spec fields)
  (and (entity-name? name) (record? spec)
       (all? spec (function ((key value)) (contains? '(mode allow input require set) key)))
       (with (mode (record/get spec 'mode) allow (record/get spec 'allow)
              inputs (record/get spec 'input) checks (record/get spec 'require)
              effects (record/get spec 'set))
         (and (if (identical? mode 'create)
                  (and (identical? allow 'readers) (not checks)
                       (all? fields (function ((key kind)) (get key effects))))
                  (and (identical? mode 'update) (audience? allow fields)))
              (record? inputs) (record? checks) effects (record? effects)
              (all? inputs (function ((key kind))
                             (and (entity-name? key) (contains? '(text symbol participant) kind))))
              (all? checks (function ((key value)) (literal? value (record/get fields key))))
              (all? effects
                (function ((key source))
                  (let kind (record/get fields key)
                    (and kind (list? source) (= 2 (length source))
                         (let (op value) source
                           (if (identical? op 'constant) (literal? value kind)
                               (identical? op 'input)
                               (let type (record/get inputs value)
                                 (or (identical? kind type)
                                     (and (identical? kind 'symbol) (identical? type 'participant))))
                               (and (identical? op 'session) (identical? value 'actor)
                                    (identical? kind 'symbol))))))))))))

(define-function entity-policy? (definition fields)
  (or (not (get 'policy definition))
      (with (policy (record/get definition 'policy)
             columns (record/get policy 'fields) links (record/get policy 'links)
             actions (record/get policy 'mutations))
        (and (record? policy) (audience? (record/get policy 'read) fields)
             (all? policy (function ((key value)) (contains? '(read fields links mutations) key)))
             (record? columns) (record? links) (record? actions)
             (all? columns (function ((key rule)) (and (get key fields) (audience? rule fields))))
             (all? links (function ((key rule)) (and (entity-name? key) (audience? rule fields))))
             (all? actions (function ((name spec)) (mutation? name spec fields)))))))

(define-function entity-type? (name definition)
  (and (record? definition) (get 'fields definition)
       (entity-name? name) (entity-pin? (record/get definition 'pin))
       (let fields (record/get definition 'fields)
         (and (record? fields) (entity-policy? definition fields)
              (all? fields (function ((field kind))
                             (and (entity-name? field) (contains? '(symbol text) kind))))))))

(define-function entity-link? (link schema)
  (and (record? link) (entity-name? (record/get link 'name))
       (entity-pin? (record/get link 'pin))
       (identical? (not (record/get (pinned-definition schema (record/get link 'from)) 'policy))
                   (not (record/get (pinned-definition schema (record/get link 'to)) 'policy)))
       (all? '((from ordered-many) (to inverse-one))
         (function ((end direction))
           (with (definition (pinned-definition schema (record/get link end))
                  field (record/get link direction))
             (and definition (entity-name? field)
                  (not (get field (record/get definition 'fields)))))))))
```

## Resolve declaration names

Pass a compiled schema and the declaring namespace to
`cwp/resolve--entity-name`. Names are quoted RBel symbols. Local bindings take
precedence over imports. The graph root searches all published names.
Only a unique match can supply a pin.

```rbel code
(define-function resolve--entity-name (schema scope name)
  (unless (and name (symbol? name) (starts-with? (symbol-to-text name) "~"))
    (error 'invalid-entity-name))
  (with (spelling (symbol-to-text name) local nil matches nil)
    (each binding (record/get schema 'bindings)
      (with ((owner alias ref) binding key (symbol-to-text alias)
             short (= spelling (append "~" key)))
        (when (and short (identical? owner scope)) (bel/push ref local))
        (when (or short (= spelling (append "~@/types/" key))
                  (= spelling (append "~" (symbol-to-text owner) "/" key)))
          (bel/push ref matches))))
    (with (refs (unique (or local matches)) types (record/get schema 'types))
      (when (rest refs) (error 'ambiguous-entity-name))
      (or (record/get (record/get types (entity-kind types (first refs))) 'pin)
          (error 'missing-entity-name)))))
(export resolve--entity-name)

(define-function default-binding ((key definition))
  (list (record/get definition 'publisher) (record/get definition 'alias key)
        (logical-ref definition)))

(define-function bound-pin (schema scope value)
  (if (publication-ref? value) value
      (let name (if (and (list? value) (= 2 (length value)) (identical? 'ref (first value)))
                    (second value) value)
        (record/get (resolve--entity-name schema scope name) 'definition_ref))))
```

A registration can replace a binding only by naming the exact old
binding. Keep every old resource kind. Resolve all dependencies against
the same proposed set of names before writing the registration.

```rbel code
(define-function proposed-bindings (current additions)
  (with (old (record/get current 'bindings) remove (record/get additions 'unbind))
    (each binding remove
      (unless (contains? old binding) (error 'stale-entity-binding)))
    (unique (append (filter old (function (b) (not (contains? remove b))))
                    (record/get additions 'bindings)))))

(define-function freeze--entity-schema (current additions)
  (unless (and (record? additions) (get 'types additions) (get 'relationships additions)
               (record? (record/get additions 'types))
               (list? (record/get additions 'relationships))
               (record? (record/get additions 'replaces)))
    (error 'invalid-entity-schema))
  (with (types (record/get current 'types) fresh nil
         incoming (record/get additions 'types)
         replacements (record/get additions 'replaces))
    (each change replacements
      (unless (and (get (first change) incoming)
                   (= (second change) (revision-ref (record/get types (first change)))))
        (error 'stale-entity-binding)))
    (each entry incoming
      (with ((key definition) entry prior (record/get types key))
        (unless (entity-type? key definition) (error 'invalid-entity-schema))
        (when prior
          (unless (and (= (logical-ref prior) (logical-ref definition))
                       (or (= (revision-ref prior) (revision-ref definition))
                           (get key replacements))
                       (= (record/get prior 'policy) (record/get definition 'policy)))
            (error 'conflicting-entity-definition)))
        (unless prior (bel/push entry fresh))
        (set types (record/with types key definition))))
    (when (duplicates (map types (function ((key definition)) (logical-ref definition))))
      (error 'conflicting-entity-definition))
    (with (added (if (get 'bindings additions) (record/get additions 'bindings)
                     (map (reverse fresh) default-binding))
           bindings (proposed-bindings current (record/with additions 'bindings added))
           snapshot (record/create 'bindings bindings 'types types))
      (each binding bindings
        (let (owner alias ref) binding
          (unless (and (= 3 (length binding)) (entity-name? owner) (entity-name? alias)
                       (entity-kind types ref))
            (error 'invalid-entity-binding))))
      (when (duplicates (map bindings (function ((owner alias ref)) (list owner alias))))
        (error 'ambiguous-entity-name))
      (record/with additions 'bindings added
        'types (map incoming
          (function ((key definition))
            (with (scope (record/get definition 'publisher)
                   dependencies (record/get definition 'depends))
              (list key
                (if dependencies
                    (record/with definition 'depends
                      (map dependencies (function (value) (bound-pin snapshot scope value))))
                    definition)))))
        'relationships (map (record/get additions 'relationships)
          (function (link)
            (unless (entity-pin? (record/get link 'pin)) (error 'invalid-entity-schema))
            (let scope (record/get link 'publisher)
              (record/with link 'from (bound-pin snapshot scope (record/get link 'from))
                                'to (bound-pin snapshot scope (record/get link 'to))))))))))
(export freeze--entity-schema)
```

## Check immutable definitions

The current type can move to a new publication. The definition table
keeps every prior shape, including the dependencies frozen at publication.
An existing UUID cannot name another definition or serve as a type UUID.

```rbel code=merge-entity-schemas
(define-function schema-keys (schema)
  (let links (record/get schema 'relationships)
    (append (map (record/get schema 'types) (function ((key definition)) (logical-ref definition)))
            (map (record/get schema 'definitions) (function ((id value)) (revision-key id)))
            (map links logical-ref)
            (map links (function (item) (revision-key (revision-ref item)))))))
(export schema-keys)

(define-function merge--entity-schemas (current additions)
  (with (frozen (freeze--entity-schema current additions)
         types (record/get current 'types) definitions (record/get current 'definitions)
         links (record/get current 'relationships)
         bindings (proposed-bindings current frozen))
    (each entry (record/get frozen 'types)
      (with ((key definition) entry id (revision-ref definition)
             prior (record/get definitions id))
        (when (and prior (not (= prior definition))) (error 'conflicting-entity-definition))
        (set definitions (record/with definitions id definition)
             types (record/with types key definition))))
    (let schema (record/create 'types types 'definitions definitions 'bindings bindings)
      (each entry (record/get frozen 'types)
        (each pin (record/get (second entry) 'depends)
          (unless (pinned-definition schema pin) (error 'invalid-entity-dependency))))
      (each link (record/get frozen 'relationships)
        (unless (entity-link? link schema) (error 'invalid-entity-schema))
        (unless (contains? links link) (set links (append links (list link)))))
      (when (or (duplicates (map links (function (link) (record/get link 'name))))
                (duplicates (schema-keys (record/with schema 'relationships links))))
        (error 'conflicting-entity-definition))
      (record/with schema 'relationships links))))
(export merge--entity-schemas)
```

Coworkers carry their actions and integrations. Packs collect coworker
resources, included packs, resource templates, setup parameters, and authority
requirements. The compiler derives dispatch tables from those coworker edges.

```rbel code=compile-coworker-edges
(define-function get--coworker-field-values (field coworkers)
  (if (not coworkers) nil
      (let coworker (first coworkers)
        (append
          (map (record/get coworker field)
               (function (entry)
                 (if (identical? field 'actions)
                     (list (list (record/get coworker 'ref) (first entry)) (second entry))
                     (identical? field 'integrations)
                       (prepend (prepend (rest entry) (record/get coworker 'ref)) (first entry))
                     (prepend entry (record/get coworker 'ref)))))
          (get--coworker-field-values field (rest coworkers))))))

(define-function compile--coworkers (pack)
  (let coworkers (record/get pack 'coworkers)
    (if (not (any? coworkers pair?)) pack
        (do
          (if (not (all? coworkers cwp/coworker-valid?)) (error 'invalid-coworker-declaration))
          (append
            (filter pack (function ((field value))
                    (not (contains? '(coworkers actions integrations bindings action_bindings coworker_resources capabilities) field))))
            (list
              (list 'coworkers (map coworkers (function (coworker) (record/get coworker 'ref))))
              (list 'coworker_resources
                (map coworkers (function (coworker) (list (record/get coworker 'ref) coworker))))
              (list 'capabilities
                (union (record/get pack 'capabilities)
                       (map (get--coworker-field-values 'actions coworkers)
                            (function ((key contract)) (record/get contract 'capability)))))
              (list 'actions (get--coworker-field-values 'actions coworkers))
              (list 'integrations (get--coworker-field-values 'integrations coworkers))
              (list 'action_bindings (get--coworker-field-values 'action_bindings coworkers))
              (list 'bindings
                (map coworkers (function (coworker) (list (record/get coworker 'ref)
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
(define-function get--pack-name (namespace name)
  (if namespace (text-to-symbol (append (symbol-to-text namespace) "/" (symbol-to-text name))) name))

(define-function create--pack-reference (namespace names name)
  (if (contains? names name) (get--pack-name namespace name) name))

(define-function scope--pack-data (value namespace names parameters resources)
  (if (or (bel/atom value) (cwp/function? value)) value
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

(define-function resolve--pack-data (value)
  (if (or (bel/atom value) (cwp/function? value)) value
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
lexical bindings. Integration settings follow the route name. A native tool
keeps its public name and action while its local target and route acquire the
pack namespace.

```rbel code=scope-pack-declarations
(define-function scope--tool (tool namespace names)
  (map tool (function ((key value))
    (list key (if (contains? '(target integration) key)
                  (create--pack-reference namespace names value) value)))))

(define-function scope--coworker (coworker namespace names)
  (each field '(integration_preferences integration_instructions native_tools)
    (when (get field coworker)
      (let entries (map (record/get coworker field)
                     (function ((route value))
                       (list (create--pack-reference namespace names route)
                         (if (identical? field 'native_tools)
                             (scope--tool value namespace names) value))))
        (set coworker (record/with coworker field entries)))))
  (put 'ref (list (get--pack-name namespace (record/get coworker 'ref)))
    (put 'integrations
      (list (map (record/get coworker 'integrations) (function (entry) (prepend (rest entry) (get--pack-name namespace (first entry))))))
      (put 'default_integration
        (list (create--pack-reference namespace names (record/get coworker 'default_integration)))
        (put 'action_bindings
          (list (map (record/get coworker 'action_bindings) (function (entry) (prepend (rest entry) (create--pack-reference namespace names (first entry)))))) coworker)))))

(define-function copy-route (name route) (get--pack-name name route))
(export copy-route)

; The new identity owns every route. Qualify only local integration names.
; References to other coworkers (for example a clock) remain external.
(define-function duplicate--declaration (worker name)
  (let routes (map (record/get worker 'integrations) first)
    (record/with (scope--coworker worker name routes) 'ref name)))
(export duplicate--declaration)

(define-function scope--pack (pack namespace)
  (with (actors (record/get pack 'coworkers)
          integrations (map (record/get pack 'integrations) first)
          resources (map (record/get pack 'resources) first)
          parameters (map (record/get pack 'parameters) first)
          names (append actors integrations resources))
    (list
      (list 'entity_schema (record/get pack 'entity_schema))
      (list 'coworkers (map actors (function (name) (get--pack-name namespace name))))
      (list 'coworker_resources
        (map (record/get pack 'coworker_resources)
             (function ((name coworker))
               (list (get--pack-name namespace name) (scope--coworker coworker namespace names)))))
      (list 'integrations
        (map (record/get pack 'integrations)
             (function ((ref actor adapter mode))
               (list (get--pack-name namespace ref)
                     (create--pack-reference namespace names actor) adapter mode))))
      (list 'bindings
        (map (record/get pack 'bindings)
             (function ((actor integration))
               (list (create--pack-reference namespace names actor)
                     (create--pack-reference namespace names integration)))))
      (list 'parameters
        (map (record/get pack 'parameters) (function ((name schema)) (list (get--pack-name namespace name) schema))))
      (list 'resources
        (map (record/get pack 'resources)
             (function ((name template))
               (if (not (and (record? template) (get 'data template)))
                   (error 'invalid-pack-declaration))
               (list (get--pack-name namespace name)
                 (put 'readers
                   (list (map (record/get template 'readers) (function (actor) (create--pack-reference namespace names actor))))
                   (put 'data
                     (list (scope--pack-data (record/get template 'data)
                                         namespace names parameters resources)) template))))))
      (list 'actions
        (map (record/get pack 'actions)
             (function ((key contract))
               (list (list (create--pack-reference namespace names (first key)) (second key)) contract))))
      (list 'action_bindings
        (map (record/get pack 'action_bindings)
             (function (entry)
               (prepend (prepend (drop entry 2) (create--pack-reference namespace names (second entry)))
                 (create--pack-reference namespace names (first entry))))))
      (list 'capabilities (record/get pack 'capabilities))
      (list 'required_grants
        (map (record/get pack 'required_grants)
             (function ((ref actor operations))
               (list (get--pack-name namespace ref)
                     (create--pack-reference namespace names actor) operations)))))))
```

The constructor checks combined declarations and returns the original pack
value. Graph creation combines them again with the namespaces chosen by the
including pack. Conflicting declarations fail validation. Reusing a pack under
different namespaces is allowed; recursive inclusion is an error.

```rbel code=pack-inclusion
(define-function get--pack-field-values (field declarations)
  (if (not declarations) nil
      (append (record/get (first declarations) field)
              (get--pack-field-values field (rest declarations)))))

(define-function compose--pack-tree (declaration ancestors)
  (if (not (and (record? declaration)
               (record/get declaration 'ref) (symbol? (record/get declaration 'ref))
               (record? (record/get declaration 'includes))
               (all? (record/get declaration 'includes) (function ((namespace pack)) (and namespace (symbol? namespace))))))
      (error 'invalid-pack-declaration))
  (if (bel/mem declaration ancestors identical?) (error 'recursive-pack-inclusion))
  (with (local (compile--coworkers declaration)
          parts
           (prepend (map (record/get declaration 'includes)
                  (function ((namespace pack))
                    (scope--pack
                      (compose--pack-tree pack (prepend ancestors declaration)) namespace)))
             local)
          fields '(coworkers coworker_resources integrations bindings parameters resources actions
                   action_bindings capabilities required_grants)
          combined (filter local (function ((key value)) (not (contains? (bel/join 'entity_schema (bel/join 'includes fields)) key)))))
    (map fields (function (field)
           (let values (get--pack-field-values field parts)
             (set combined
               (append combined (list (list field
                 (if (identical? field 'capabilities) (unique values) values))))))))
    ; An including pack can name definitions exported by its dependencies.
    ; A child resolves its own declarations before the parent sees them.
    (each part (append (rest parts) (list local))
      (let schema (record/get part 'entity_schema)
        (when schema
          (set combined (record/with combined 'entity_schema
                          (merge--entity-schemas (record/get combined 'entity_schema) schema))))))
    combined))
```

Resolve resource references after all included packs have their final names.

```rbel code=resolve-pack
(define-function compose--pack (declaration)
  (let combined (compose--pack-tree declaration nil)
    (put 'resources
      (list (map (record/get combined 'resources)
                 (function ((name template))
                   (if (not (and (record? template) (get 'data template)))
                       (error 'invalid-pack-declaration))
                   (list name (put 'data (list (resolve--pack-data (record/get template 'data))) template)))))
      combined)))
(export compose--pack)
```

Authors declare actions on coworkers. Only the compiler may supply the
combined action and integration tables.

```rbel code=pack-authoring
(define-function pack-authoring-valid? (declaration)
  (and (record? declaration)
       (not (any? '(actions integrations bindings action_bindings coworker_resources)
                 (function (field) (get field declaration))))
       (list? (record/get declaration 'coworkers))
       (all? (record/get declaration 'coworkers) cwp/coworker-valid?)
       (all? (record/get declaration 'includes) (function ((namespace pack)) (pack-authoring-valid? pack)))))
(export pack-authoring-valid?)
```

Grant names must be unique across the combined pack. Each combination of
coworker, integration and action can select only one handler.

```rbel code=unique-grants-and-bindings
(define-function unique-grants-and-bindings? (pack)
  (and (not (duplicates (map (record/get pack 'required_grants) first)))
       (not (duplicates (map (record/get pack 'action_bindings) (function (entry) (list (first entry) (second entry) (third entry))))))))
(export unique-grants-and-bindings?)
```
