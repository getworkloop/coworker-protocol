# CWP proposals

These designs are retained for development and discussion. Their original
wording below includes proposed requirements; inclusion here does not claim
that the current runtime enforces them. The [core](cwp.rbel.md) defines a
coworker. Additional definitions and working pack declarations below support the runtime examples while their place in the
protocol is developed. Moving these passages does not change existing grants.

Before adding a required concept or guarantee to the core, identify a concrete
workflow, the failure without the proposal, and an executable check of its
boundaries. State the setup, implementation, and ongoing coordination cost
that the capability justifies. Recheck its assumptions and use existing
concepts when they can express the behavior. Account for coworkers and hosts
that already depend on an existing guarantee.
The [Motherboard acceptance case](../../projects/motherboard/INTENT.md) supplies
the immediate implementation target.

For the motivation behind CWP, read Randall Bennett’s essay,
[Why Coworker Protocol](../../memos/why-coworker-protocol.md).

## The CWP Reference (Ref)

CWP refs are how you refer to each resource in CWP. CWP form a graph, and a ref is the most basic unit for creating the graph. Refs look a lot like URLs, and mostly are the same thing but use reverse DNS generally.

```text
"./filename.rbel.md" ; relative local filepath.
"cwp://<root>[@checkpoint]/[<path>][#fragment]" ; url form
"~@[/<path>][#<fragment>]" ; relative to the current graph root
"~<name>/[<path>][#fragment]" ; a bound resource
```

The original draft proposed this absolute URL for the core document:

```text
cwp://org.coworkerprotocol/cwp.rbel.md
```

An optimized verison of this document designed for computers first would be:

```text
cwp://org.coworkerprotocol/cwp.rbel
```

For now, it's safe to just think of it like an HTTP url or uri (where it might not resolve to an actual file yet).

For local paths, we only allow relative to the current path, never aboslute paths referencing the filesystem. Hosts are expected to resolve the absolute path which should remain opaque to CWP participants.

### Bindings

A binding connects a short name to a resolver in the current resolution context. `~@` selects the current graph. A named reference such as `~runtime/invocations/edit` asks the resolver bound to `runtime` to resolve the path that follows it.

## Resource versioning and storage ideas

The current runtime demonstrates in-memory checkpoints. The original draft
also described these broader resource and storage ideas:

Resources can optionally have checkpoints that are meant to describe the resource at a given instant. These identifiers are opaque, and will only be significant to host apps. For now, it's safe to largely ignore them as the first host apps barely support them... but they are a part of the syntax from the outset.

A CWP Node is meant to be an instance of a CWP Definition. Sometimes we store them as files, sometimes we store them as data in a database (CWPDB probably) but it's an individually addressable unit.

## Independent work and grant lifetimes

The classification and expiry behavior below need executable enforcement
and boundary checks.

A coworker is a participant that can also dispatch new independent work. @you, @gm, and the dice-rolling coworker in Text Adventuring are coworkers, and therefore participants. Conversations and host software can serve as non-coworker participants, performing operations within already-admitted work.

Coworker identity is independent of how work is carried out. An execution integration connects the coworker to the implementation that performs its actions. Calling a non-coworker participant can remain part of existing work; dispatching work to a coworker crosses an independent-work boundary.

A grant’s stop TTL prevents new independent coworker admissions under that grant. Already-admitted work can continue invoking non-coworker participants within the grant’s scope until kill TTL. At kill TTL, no further actions may use that grant. These boundaries depend on the participant’s role in execution, not whether its implementation is a person, AI, or deterministic software.

## CWP Role

A role brings together multiple action definitions together into a set, which can be used by multiple coworkers.

## CWP Intent

An intent defines a specific type of message designed for strategic precision. It has purpose, end state, current state, constraints, judgement guidance, escalation criteria, verification conditions, activation + revalidation criteria, and an appendix.

## CWP Decision

A decision is a message that makes an intent binding for some portion of the graph.

## CWP Policy

A policy defines the rules that determine whether a participant may exercise a capability. The runtime evaluates those rules against the facts of an invocation and any applicable policy grants.

Resource definitions normally declare policy constraints, with explicit override points. Changing a resource’s policies requires authority under the policies in effect before the change; a proposed change cannot authorize itself.

Access control follows established IAM precedence: applicable explicit denials block grants, and no sufficient grant means implicit denial. Permission boundaries limit what grants can authorize without granting access themselves. A layered or z-index representation must preserve these rules. Exact policy schemas and attachment rules remain open.

These are proposed protocol requirements. Enforcement claims belong to the particular host, adapter, or runtime and must be distinguished from verified behavior.

## Proposed CWP Policy Grant

Similarly to how an invocation is a single instance of an action, a policy grant is a concrete instance of a policy. It explains who granted the authority, who received the authority, and in which scope can the recipient exercise the capability. The scope can also limit the grant to particular resources, requests, budgets, or other conditions.

## Redirects and general proposal commits

The current action path demonstrates output validation and correction. The
broader redirect, arbitrary change-proposal, and expiry rules need their own
implementation and checks.

An invocation can have multiple ordered outcomes. Non-final outcomes leave it pending; a final outcome completes it. A redirect completes the original invocation. Following it is explicit and creates new linked work with fresh authority checks, including when the target is the same coworker through another integration.

A rejected proposal from the authorized executor produces a non-final outcome. None of the proposed changes are applied, and the invocation remains pending by default so the executor can revise the proposal or explicitly report failure. Storing the rejection outcome follows ordinary commit and checkpoint rules. Runtime-enforced expiry remains a separate boundary.

## CWP Secret

A secret is a value that can be referred to by ref, and to be read has disclosure requirements that must be fulfilled.

## CWP Secret Disclosure

A secret disclosure is a record of when a secret was disclosed and to whom. and for what purpose.

## Supporting definitions and executable packs

These definitions are retained outside the core. The pack implementation is
used by the current runtime examples. Load the coworker declaration before
the pack constructors that depend on it.

```rbel code=load-coworker-definition
(load "cwp.rbel.md")
```

## The CWP Resource

A resource is an individually addressable value. Coworkers, messages,
invocations, and outcomes are resources. A reference identifies a resource.
The in-memory runtime records versions of resources at graph checkpoints.

## The CWP Reference (Ref)

A reference identifies a resource within a host's resolution context. The
RBel declarations below use symbols for declared identities; the in-memory
runtime also generates structured references for recorded work. Callers use
those references to read existing records without executing the work again.

## The CWP Edge

A CWP Edge connects two resources together in the graph. It's a directed, metadata rich version of a CWP Ref.

## The CWP Node

A node is an individually addressable resource described by a definition.
Its storage format is a host implementation choice.

## CWP Graph

A CWP graph is a particular set of addressable resources, their relationships, and their current state. A pack supplies reusable definitions and resources from which a runtime can create a graph. Two adventures can use the same pack while keeping separate graphs.

A graph can have checkpoints identifying consistent versions of its resources and state. A participant-bound session lets a coworker act within the graph.

## CWP Participant

A participant is an addressable resource that can receive action requests.
Receiving a request does not grant authority to perform it. The runtime checks
applicable authority before dispatching the requested action.

## CWP Capability

A capability names a kind of work governed by authority checks. Each RBel
action contract below declares one capability. Multiple actions can declare
the same capability.

## CWP Action

An action names an operation with a contract for its inputs and results. In
this RBel representation, `input_valid` checks input and `output_valid` checks
successful output against the original input. The runtime checks the declared
capability before dispatch. Action names use `verb_with_snake_case--object_with_snake_case`,
such as `respond_to--message` and `reply_to--message`; the target participant
is supplied separately. See the [CWP style guide](style-guide.md).

## CWP Message

A message records information shared in a conversation. The runtime derives
its author from the participant-bound session. A reply identifies its source
message and the response invocation it fulfills.

## CWP Conversation

A conversation is a list of messages.

## CWP Invocation

An invocation records one attempt to perform an action: caller, target, action,
input, selected execution integration, and outcomes. A child request can name
its parent invocation. Admission, execution, and result submission are
separate operations; admitting a request does not execute it.

The runtime validates input and authority before dispatch. Repeating a request
with the same request ID and contents recovers its invocation; changing the
contents under that ID conflicts. Reading recorded work does not execute it.
These recovery checks currently apply within the in-memory runtime's lifetime.
See the [action admission implementation](../cwr/runtime.rbel.md#action-admission-and-execution).

## CWP Policy Grant

A grant identifies authority available to a participant. Loading a pack or
requesting an action does not create that authority.

The in-memory runtime represents a grant as a reference, a grantee, and an
operation allowlist. Action checks match the caller and declared capability
against supplied grants. Executor receipt and completion require their own
grants and must match the selected coworker and integration. Resource reads
also check the resource's readers.

## CWP Outcome

An outcome records an invocation's result: invocation reference, status code,
completion flag, checkpoint, and result body. The action contract defines the
successful result body. Outcomes form an ordered history; a final outcome
completes the invocation.

On the configured action path, invalid successful output records a non-final
rejection and leaves the invocation running. A corrected submission uses a
new submission ID. A final result closes the invocation to new submissions;
repeating an identical recorded submission recovers its receipt.
See the [result submission implementation](../cwr/runtime.rbel.md#submit-a-result).

## CWP Adapter

An adapter connects a coworker to a system that delivers messages, receives
replies, or executes actions. A coworker declaration can name an adapter
binding. The host resolves that binding to an implementation and associates the coworker
with its authenticated identity. Grants govern what the coworker may do.

## CWP Integration

An integration describes an individual connection between an adapter and a coworker in the graph.
For example, a coworker could run actions through a Codex integration, receive and respond to work through a cwr-tui integration, or exchange messages through Gmail or Slack.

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
                          (mem (cadr (cddr entry)) '(session response action)))) integrations)
              (no (dups (map car integrations)))
              (cwp/record-p bindings)
              (all (fn ((actor integration))
                     (and actor (symbol actor) integration (symbol integration))) bindings)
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

## CWP Runtime

A runtime operates CWP graphs: it accepts requests, creates invocations, checks
authority, selects execution integrations, and records outcomes. A host
supplies the environment in which the runtime runs.

Checkpoints identify graph state. The number of graphs a runtime supports and its process arrangement are implementation choices.

See [Coworker Runtime](../cwr/cwr.rbel.md#action-lifecycle) for the action lifecycle.
