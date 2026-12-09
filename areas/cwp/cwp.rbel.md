# The Coworker Protocol

## CWP Adapter

An adapter connects a coworker to the system that carries its messages or
performs its actions. The host resolves the named adapter to an implementation.
Adapters translate and deliver supplied work without adding their own language
or instructions to a coworker. Coworkers and integrations define the content
and actions they provide.

- A **communication adapter** carries messages between CWR and a surface such
  as Slack or Gmail.
- An **execution adapter** performs an action CWR assigned to a coworker.
  It can hand the work to a person, software, or an AI provider.

For example, a Slack adapter can deliver a player's message to CWR. CWR can
select Codex to run the game master's response action, then deliver the reply
through Slack. The game master keeps the same identity throughout.

## CWP Integration

An integration is a configured connection between a coworker and an adapter.
It identifies the coworker, names the adapter, and describes how the
connection is used. The host associates the coworker with the authenticated
identity for that connection. Grants govern what the coworker may do.

See [the Codex wiring walkthrough](text-adventuring/live-roller-tool.rbel.md#wire-an-execution-adapter)
for the pack declaration, host registration, and graph setup.

## CWP Coworker

A coworker is a person, AI, or deterministic software participant that can
receive action requests and request further work. Its identity is independent
of its execution integration. The same action contract governs its inputs
and results when that integration changes.

`cwp/define-coworker` declares a coworker's identity, actions, integrations,
and default integration. Actions are keyed by their action names. Each
integration names its ref, host adapter, and execution mode; its owner is the
coworker containing it. An action binding connects an integration and action to
an optional software handler. Named provider integrations may supply `instructions`
to replace the coworker instructions for that integration. An omitted override
uses the coworker instructions.

Coworker declarations use named fields with one value per name. These helpers
check record structure, distinct names, and executable function values.

```rbel code=declaration-values
(def cwp/record-p (value)
  (and (proper value)
       (all (fn (entry) (and (proper entry) (= 2 (len entry)))) value)
       (no (dups (map car value)))))

(def cwp/names-p (value)
  (and (proper value) (all (fn (name) (and name (symbol name))) value)
       (no (dups value))))

(def cwp/function-p (value)
  (and (pair value) (id 'lit (car value)) (mem (cadr value) '(clo prim))))
```

```rbel code=coworker-declaration
(def cwp/coworker-valid-p (declaration)
  (and (cwp/record-p declaration)
       (let ref (std/field declaration 'ref) (and ref (symbol ref)))
       (cwp/record-p (std/field declaration 'actions))
       (all (fn ((name contract))
              (and name (symbol name) (cwp/record-p contract)
                   (let capability (std/field contract 'capability)
                     (and capability (symbol capability)))
                   (cwp/function-p (std/field contract 'input_valid))
                   (cwp/function-p (std/field contract 'output_valid))))
            (std/field declaration 'actions))
       (proper (std/field declaration 'integrations))
       (all (fn (entry)
              (and (proper entry) (= 3 (len entry))
                   (all (fn (name) (and name (symbol name))) entry)
                   (mem (caddr entry) '(session response action provider))))
            (std/field declaration 'integrations))
       (no (dups (map car (std/field declaration 'integrations))))
       (if (std/field declaration 'integrations)
           (get (std/field declaration 'default_integration) (std/field declaration 'integrations))
           (no (std/field declaration 'default_integration)))
       (proper (std/field declaration 'action_bindings))
       (all (fn (entry)
              (and (proper entry) (mem (len entry) '(2 3))
                   (let integration (get (car entry) (std/field declaration 'integrations))
                     (and integration (mem (caddr integration) '(action response))))
                   (get (cadr entry) (std/field declaration 'actions))
                   (if (= 3 (len entry)) (cwp/function-p (caddr entry)) t)))
            (std/field declaration 'action_bindings))
       (no (dups (map (fn (entry) (list (car entry) (cadr entry)))
                      (std/field declaration 'action_bindings))))))

(def cwp/define-coworker (declaration)
  (let original (std/field declaration 'integrations)
    (let named (keep (fn (entry) (and (pair (cdr entry)) (pair (cadr entry)))) original)
      (if (no (all (fn (entry)
                    (and (get 'adapter (cdr entry))
                         (all (fn (field) (and (pair field) (mem (car field) '(adapter config instructions)))) (cdr entry))
                         (no (dups (map car (cdr entry))))
                         (let override (get 'instructions (cdr entry))
                           (if override (and (= 2 (len override)) (string (cadr override))) t)))) named))
          (err 'invalid-integration-declaration))
      (let normalized
        (if named
          (put 'integrations
            (list (map (fn (entry)
              (if (mem entry named)
                  (list (car entry) (std/field (cdr entry) 'adapter) 'provider)
                  entry)) original))
            (put 'integration_preferences
              (list (map (fn (entry) (list (car entry) (cdr (get 'config (cdr entry))))) named))
              (put 'integration_instructions
                (list (map (fn (entry) (list (car entry) (std/field (cdr entry) 'instructions))) named)) declaration)))
          declaration)
        (if (cwp/coworker-valid-p normalized) normalized
            (err 'invalid-coworker-declaration))))))
```

## Shared response contract

This contract describes the existing response request and reply references.
Adapter-provided action discovery is not implemented yet.

```rbel code=respond-to-message-contract
(set cwp/respond-to-message-action
  (list '(capability respond_to--message)
        (list 'input_valid (fn (input) (std/field input 'source_message_ref)))
        (list 'output_valid (fn (input output) (std/field output 'reply_message_ref)))))
```

## CWP Pack

A pack bundles reusable declarations and resource templates. Runtime setup
supplies parameters, grants, and installed adapters to create a graph. Packs
can include other packs under distinct namespaces.

`cwp/define-pack` accepts a declaration and returns its pack value. It checks
field shapes, unique names, and action validators. The runtime uses that value
with instance setup and installed adapters to create a graph.

A declaration uses a list of named fields. Each field has one value, and each
name appears once. Name lists contain distinct, nonempty symbols.



The compiled view collects coworkers' actions, integrations, and default routes
into dispatch tables. It also collects their action capabilities. Parameters
describe setup inputs; resource templates describe the graph's initial state.
The checks below validate that compiled view before a runtime uses it.

```rbel code=compiled-pack-validation
(def cwp/compiled-pack-valid-p (declaration)
  (and (cwp/record-p declaration)
       (all (fn ((key value)) (and key (symbol key))) declaration)
       (all (fn (key) (get key declaration))
            '(ref coworkers integrations bindings parameters resources actions
              action_bindings capabilities))
       (with (actors (std/field declaration 'coworkers)
              integrations (std/field declaration 'integrations)
              bindings (std/field declaration 'bindings)
              actions (std/field declaration 'actions))
         (and (let ref (std/field declaration 'ref) (and ref (symbol ref)))
              actors (cwp/names-p actors)
              (proper integrations)
              (all (fn (entry)
                     (and (proper entry) (= 4 (len entry))
                          (all (fn (name) (and name (symbol name))) entry)
                          (mem (cadr (cddr entry)) '(session response action provider)))) integrations)
              (no (dups (map car integrations)))
              (cwp/record-p bindings)
              (all (fn ((actor integration))
                     (and actor (symbol actor) (or (no integration) (symbol integration)))) bindings)
              (cwp/record-p (std/field declaration 'parameters))
              (cwp/record-p (std/field declaration 'resources))
              (all (fn ((name template))
                     (and name (symbol name) (cwp/record-p template)
                          (get 'data template)
                          (cwp/names-p (std/field template 'readers))))
                   (std/field declaration 'resources))
              (cwp/names-p (std/field declaration 'capabilities))
              (cwp/record-p actions)
              (all (fn ((key contract))
                     (and (proper key) (= 2 (len key))
                          (all (fn (name) (and name (symbol name))) key)
                          (cwp/record-p contract)
                          (let capability (std/field contract 'capability)
                            (and capability (symbol capability)))
                          (cwp/function-p (std/field contract 'input_valid))
                          (cwp/function-p (std/field contract 'output_valid)))) actions)
              (proper (std/field declaration 'required_grants))
              (all (fn (entry)
                     (and (proper entry) (= 3 (len entry))
                          (car entry) (symbol (car entry))
                          (cadr entry) (symbol (cadr entry))
                          (cwp/names-p (caddr entry))))
                   (std/field declaration 'required_grants))
              (proper (std/field declaration 'action_bindings))
              (all (fn (entry)
                     (and (proper entry) (mem (len entry) '(3 4))
                          (all (fn (name) (and name (symbol name)))
                               (list (car entry) (cadr entry) (caddr entry)))
                          (if (= 4 (len entry))
                              (cwp/function-p (cadr (cddr entry))) t)))
                   (std/field declaration 'action_bindings))))))

```

Coworkers carry their actions and integrations. Packs collect coworker
resources, included packs, resource templates, setup parameters, and authority
requirements. The compiler derives dispatch tables from those coworker edges.

```rbel code=compile-coworker-edges
(def cwp/coworker-field-values (field coworkers)
  (if (no coworkers) nil
      (let coworker (car coworkers)
        (append
          (map (fn (entry)
                 (if (id field 'actions)
                     (list (list (std/field coworker 'ref) (car entry)) (cadr entry))
                     (id field 'integrations)
                       (cons (car entry) (cons (std/field coworker 'ref) (cdr entry)))
                     (cons (std/field coworker 'ref) entry)))
               (std/field coworker field))
          (cwp/coworker-field-values field (cdr coworkers))))))

(def cwp/compile-coworkers (pack)
  (let coworkers (std/field pack 'coworkers)
    (if (no (some pair coworkers)) pack
        (do
          (if (no (all cwp/coworker-valid-p coworkers)) (err 'invalid-coworker-declaration))
          (append
            (keep (fn ((field value))
                    (no (mem field '(coworkers actions integrations bindings action_bindings coworker_resources capabilities)))) pack)
            (list
              (list 'coworkers (map (fn (coworker) (std/field coworker 'ref)) coworkers))
              (list 'coworker_resources
                (map (fn (coworker) (list (std/field coworker 'ref) coworker)) coworkers))
              (list 'capabilities
                (dedup (append (std/field pack 'capabilities)
                  (map (fn ((key contract)) (std/field contract 'capability))
                       (cwp/coworker-field-values 'actions coworkers)))))
              (list 'actions (cwp/coworker-field-values 'actions coworkers))
              (list 'integrations (cwp/coworker-field-values 'integrations coworkers))
              (list 'action_bindings (cwp/coworker-field-values 'action_bindings coworkers))
              (list 'bindings
                (map (fn (coworker) (list (std/field coworker 'ref)
                                         (std/field coworker 'default_integration))) coworkers))))))))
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
(def cwp/pack-name (namespace name)
  (if namespace (sym (append (nom namespace) "/" (nom name))) name))

(def cwp/pack-reference (namespace names name)
  (if (mem name names) (cwp/pack-name namespace name) name))

(def cwp/pack-data (value namespace names parameters resources)
  (if (atom value) value
      (id (car value) 'cwp/ref)
        (if (and (proper value) (= 2 (len value)))
            (list 'cwp/ref (cwp/pack-reference namespace names (cadr value)))
            (err 'invalid-pack-reference))
      (id (car value) 'cwr/resource)
        (if (and (proper value) (= 2 (len value)))
            (list 'cwr/resource (cwp/pack-reference namespace resources (cadr value)))
            (err 'invalid-pack-reference))
      (id (car value) 'cwr/parameter)
        (if (and (proper value) (cdr value))
            (cons 'cwr/parameter
              (cons (cwp/pack-reference namespace parameters (cadr value)) (cddr value)))
            (err 'invalid-pack-reference))
      (cons (cwp/pack-data (car value) namespace names parameters resources)
            (cwp/pack-data (cdr value) namespace names parameters resources))))

(def cwp/pack-resolve-data (value)
  (if (atom value) value
      (id (car value) 'cwp/ref) (cadr value)
      (cons (cwp/pack-resolve-data (car value)) (cwp/pack-resolve-data (cdr value)))))
```

Scoping follows the declaration fields. Software handlers and action validators
are passed through as function values, so inclusion preserves their code and
lexical bindings.

```rbel code=scope-pack-declarations
(def cwp/scope-coworker (coworker namespace names)
  (put 'ref (list (cwp/pack-name namespace (std/field coworker 'ref)))
    (put 'integrations
      (list (map (fn (entry) (cons (cwp/pack-name namespace (car entry)) (cdr entry)))
                 (std/field coworker 'integrations)))
      (put 'default_integration
        (list (cwp/pack-reference namespace names (std/field coworker 'default_integration)))
        (put 'action_bindings
          (list (map (fn (entry) (cons (cwp/pack-reference namespace names (car entry)) (cdr entry)))
                     (std/field coworker 'action_bindings))) coworker)))))

(def cwp/scope-pack (pack namespace)
  (withs (actors (std/field pack 'coworkers)
          integrations (map car (std/field pack 'integrations))
          resources (map car (std/field pack 'resources))
          parameters (map car (std/field pack 'parameters))
          names (append actors integrations resources))
    (list
      (list 'coworkers (map (fn (name) (cwp/pack-name namespace name)) actors))
      (list 'coworker_resources
        (map (fn ((name coworker))
               (list (cwp/pack-name namespace name) (cwp/scope-coworker coworker namespace names)))
             (std/field pack 'coworker_resources)))
      (list 'integrations
        (map (fn ((ref actor adapter mode))
               (list (cwp/pack-name namespace ref)
                     (cwp/pack-reference namespace names actor) adapter mode))
             (std/field pack 'integrations)))
      (list 'bindings
        (map (fn ((actor integration))
               (list (cwp/pack-reference namespace names actor)
                     (cwp/pack-reference namespace names integration)))
             (std/field pack 'bindings)))
      (list 'parameters
        (map (fn ((name schema)) (list (cwp/pack-name namespace name) schema))
             (std/field pack 'parameters)))
      (list 'resources
        (map (fn ((name template))
               (if (no (and (cwp/record-p template) (get 'data template)))
                   (err 'invalid-pack-declaration))
               (list (cwp/pack-name namespace name)
                 (put 'readers
                   (list (map (fn (actor) (cwp/pack-reference namespace names actor))
                              (std/field template 'readers)))
                   (put 'data
                     (list (cwp/pack-data (std/field template 'data)
                                         namespace names parameters resources)) template))))
             (std/field pack 'resources)))
      (list 'actions
        (map (fn ((key contract))
               (list (list (cwp/pack-reference namespace names (car key)) (cadr key)) contract))
             (std/field pack 'actions)))
      (list 'action_bindings
        (map (fn (entry)
               (cons (cwp/pack-reference namespace names (car entry))
                 (cons (cwp/pack-reference namespace names (cadr entry)) (cddr entry))))
             (std/field pack 'action_bindings)))
      (list 'capabilities (std/field pack 'capabilities))
      (list 'required_grants
        (map (fn ((ref actor operations))
               (list (cwp/pack-name namespace ref)
                     (cwp/pack-reference namespace names actor) operations))
             (std/field pack 'required_grants))))))
```

The constructor checks combined declarations and returns the original pack
value. Graph creation combines them again with the namespaces chosen by the
including pack. Conflicting declarations fail validation. Reusing a pack under
different namespaces is allowed; recursive inclusion is an error.

```rbel code=pack-inclusion
(def cwp/pack-field-values (field declarations)
  (if (no declarations) nil
      (append (std/field (car declarations) field)
              (cwp/pack-field-values field (cdr declarations)))))

(def cwp/compose-pack-tree (declaration ancestors)
  (if (no (and (cwp/record-p declaration)
               (std/field declaration 'ref) (symbol (std/field declaration 'ref))
               (cwp/record-p (std/field declaration 'includes))
               (all (fn ((namespace pack)) (and namespace (symbol namespace)))
                    (std/field declaration 'includes))))
      (err 'invalid-pack-declaration))
  (if (mem declaration ancestors id) (err 'recursive-pack-inclusion))
  (withs (local (cwp/compile-coworkers declaration)
          parts
           (cons local
             (map (fn ((namespace pack))
                    (cwp/scope-pack
                      (cwp/compose-pack-tree pack (cons declaration ancestors)) namespace))
                  (std/field declaration 'includes)))
          fields '(coworkers coworker_resources integrations bindings parameters resources actions
                   action_bindings capabilities required_grants)
          combined (keep (fn ((key value)) (no (mem key (join 'includes fields)))) local))
    (map (fn (field)
           (let values (cwp/pack-field-values field parts)
             (set combined
               (append combined (list (list field
                 (if (id field 'capabilities) (dedup values) values))))))) fields)
    combined))

(def cwp/compose-pack (declaration)
  (let combined (cwp/compose-pack-tree declaration nil)
    (put 'resources
      (list (map (fn ((name template))
                   (if (no (and (cwp/record-p template) (get 'data template)))
                       (err 'invalid-pack-declaration))
                   (list name (put 'data (list (cwp/pack-resolve-data (std/field template 'data))) template)))
                 (std/field combined 'resources)))
      combined)))

(def cwp/pack-authoring-valid-p (declaration)
  (and (cwp/record-p declaration)
       (no (some (fn (field) (get field declaration))
                 '(actions integrations bindings action_bindings coworker_resources)))
       (proper (std/field declaration 'coworkers))
       (all cwp/coworker-valid-p (std/field declaration 'coworkers))
       (all (fn ((namespace pack)) (cwp/pack-authoring-valid-p pack))
            (std/field declaration 'includes))))

(def cwp/define-pack (declaration)
  (let combined (cwp/compose-pack declaration)
    (if (no (and (cwp/pack-authoring-valid-p declaration)
                 (cwp/compiled-pack-valid-p combined)
                 (no (dups (map car (std/field combined 'required_grants))))
                 (no (dups (map (fn (entry) (list (car entry) (cadr entry) (caddr entry)))
                                (std/field combined 'action_bindings))))))
        (err 'invalid-pack-declaration))
    declaration))
```

The [Roller pack](roller/pack.rbel.md) uses this constructor to declare its
coworker and dice action. During graph creation, the runtime resolves the
references, checks adapter availability, validates setup values, and checks the
supplied grants.
