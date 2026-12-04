# The Coworker Protocol

#### By Randall Bennett 24 Nov 2026, 06:15 EST

Every organism in the known universe has one goal: Acquire and use energy to survive. In the physical world, all energy dissipates. The amount of energy a physical system produces is almost always less than the amount of energy put into the system. There is one exception that we're aware of, and that's nuclear fusion. Miraculously, once a reaction of hydrogen turns into helium, the amount of usable energy can exceed the amount it takes to put into the system. 

Cooperation is like nuclear fusion for productivity. By pooling resources, defining rules and successfully adapting to external circumstances, cooperative participants cultivate more resources than the participants themselves contribute. For our purposes, an organization is the rules and norms required for a cooperative system to continue operating successfully. Work is actual activity required to operate the organization. Productivity is the net surplus resources created by the organization. Coworkers are the participants in the organization who actually perform the work.

You can trace organizational dynamics all the way back to all forms of life. I'm not a biologist, but I think an organism is how we'd define all things that are "alive." Single celled organisms have  organells that cooperate to keep the cell going. Eventually, cells cooperate to form bacteria, plants, animals, people, tribes, communities, cities, countries and eventually civilizations.

Ultimately, organisms are all seeking energy, and they spend their entire existence trying to find, consume, and cultivate it. People invented agriculture as an organizational way to predictably cultivate energy, and farming livestock as a way of storing protein. For the majority of human existence, people either worked to create food, capture food, or create ways to create and capture food.

Farming is turning energy into resources, violence is taking energy that already exists and obtaining it without regard for others and innovation is creating systems for reliably doing both.

One particularly useful innovation is people's application of nitrogen. Farmers discovered that soil could be improved by using manure, and that meant a lot more vegitables could be grow more reliably. in the 1800s, people started mining nitrates and using them as fertilizer. In 1909 Fritz Haber demonstrated how to turn nitrogen from the air into ammonia. In 1913 the first large scale nitrogen production plant started operating. Throughout the 20th century, ammonium nitrate helped farmers massively increase crop yields, right as the industrial revolution kicked into high gear. For the first time in human history, the vast majority of people were no longer farmers!

In 1995, a farmer and army veteran named Terry Nichols bought 4,000 pounds ammonium nitrate fertilizer at the Mid-Kansas Cooperative Association in McPherson, Kansas. He provided that fertilizer to Timothy McVeigh, who created an ammonium nitrate bomb to destroy the Oklahoma City Federal Building, killing 168 people, including 19 children at a daycare. 

Fritz Haber's same ammonia synthesis powered many of the artillery shells and bombs at the front lines of World War I. He separately helped develop and deploy chlorine gas as a chemical weapon.

Most innovations have duality like this. That doesn't make the innovation something we should feel ashamed of, or that we should stop from happening. We need organization to help us create rules, norms, trust, and verification so we get more crops and fewer bombs.

The Coworker Protocol is my attempt at creating a system where AI, software and people are all equal participants. When we say coworker, we mean interchangably, a determinstic software program, an artificially intelligent computer program, or a naturally intelligent person. Each coworker has the same abilities, the same responsibilities, and can delegate and receieve authority to perform actions.

We're largely following Paul Graham's format for his introduction of the Bel language. Our implementation of Bel, we call RBel (pronounced "rebel") is what you're reading right now. It's a programming language designed for people, ai, and software to be able to have a single artifact as the source of truth.

In organizational design, there are two pillars: Strategy and tactics. Strategy is the "why", and tactics are the "how." Strategic ambiguity is something to be avoided as much as is reasonable. Every coworker in an organization should ideally be rowing in the same direction at the same cadence. Tactical ambiguity on the other hand, is a feature not a bug.

I live in the suburbs of New York City, and everyone has generally well-kept homes. We do not have a "homeowner's association." Homeowners' associations (HOAs) often strike fear into the hearts of homeowners. HOAs make homeowners endure parliamentary procedure just to change the color of paint on their home. Bureaucratic processes are the extreme example of tactical clarity: they don't allow for any movement or variation, and squash individual judgement to make the system run as clearly as possible. They lack the flexibility and adaptability required to make the best choice when new situations are encountered.

While picking the paint color of your home probably shouldn't endure due-process like levels of scrutinity, deciding who can be legally detained and who has the right to freedom of speech probably are good things to have be tactically unambiguous. Laws help people design the underpinnings of human organizations.

Code is the same thing... it is a tactically unambiguous set of rules to follow in a specific order to complete a computation. Unlike laws, there is a completely binary representation as to whether a line of code was followed: True or false.

Figuring out when tactical ambiguity is a feature and not a bug is simple: Is the change I'm planning to make reversable? If you can easily undo it or change it when unexpected effects happen, tactical ambiguity is a good thing. When the changes are irreversable or cascade uncontrollably, tactical ambiguity is a bad thing.

Tactical ambiguity lets the coworker executing the tactics make the best judgement with the amount of available data. Like quantum physics, the act of doing work invariably changes the nature of the work. Tactical ambiguity allows the coworker to rapidly adapt to data as its created or consumed. Prescriptive authority, or checking for permission constantly, leads to subpar results, draconian processes, and decision fatigue.

## Protocol basics

We'll go through each resource and definition... ideally not using anything before we've defined it.

## The CWP Resource

A CWP resource is something a CWP Reference can identify. Normally, that'll mean documents like this one, as well as smaller fragments of documents too. Documents aren't the only thing that can be addressed, ie resources from servers too, but for now we're going to focus on static documents.

Resources can optionally have checkpoints that are meant to describe the resource at a given instant. These identifiers are opaque, and will only be significant to host apps. For now, it's safe to largely ignore them as the first host apps barely support them... but they are a part of the syntax from the outset.

## The CWP Reference (Ref)

CWP refs are how you refer to each resource in CWP. CWP form a graph, and a ref is the most basic unit for creating the graph. Refs look a lot like URLs, and mostly are the same thing but use reverse DNS generally.

```text
"./filename.rbel.md" ; relative local filepath.
"cwp://<root>[@checkpoint]/[<path>][#fragment]" ; url form
"~@[/<path>][#<fragment>]" ; relative to the current graph root
"~<name>/[<path>][#fragment]" ; a bound resource
```

So this document's absolute URL is (going to be):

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

## The CWP Definition

A CWP Definition is kind of like a schema.

Declarations use named fields with one value per name. These helpers check
record structure, distinct names, and executable function values.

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

## The CWP Edge

A CWP Edge connects two resources together in the graph. It's a directed, metadata rich version of a CWP Ref.

## The CWP Node

A CWP Node is meant to be an instance of a CWP Definition. Sometimes we store them as files, sometimes we store them as data in a database (CWPDB probably) but it's an individually addressable unit.

## CWP Graph

A CWP graph is a particular set of addressable resources, their relationships, and their current state. A pack supplies reusable definitions and resources from which a runtime can create a graph. Two adventures can use the same pack while keeping separate graphs.

A graph can have checkpoints identifying consistent versions of its resources and state. A participant-bound session lets a coworker act within the graph.

## CWP Core Definitions

| Name | Description |
| --- | --- |
| [CWP Graph](#cwp-graph) | Connected resources and their state. |
| [CWP Runtime](#cwp-runtime) | Software that operates on CWP graphs. |
| [CWP Participant](#cwp-participant) | An addressable resource that can receive action requests. |
| [CWP Coworker](#cwp-coworker) | A person, AI or software participant in coworker protocol which can receive work and act. |
| [CWP Capability](#cwp-capability) | A named kind of work which policies may need to enforce. |
| [CWP Action](#cwp-action) | A named operation with strongly typed inputs and outputs. |
| [CWP Role](#cwp-role) | Sets of actions, instructions, requirements, or other information that can be composed with multiple coworkers. (A pack of behaviors.) |
| [CWP Message](#cwp-message) | Information a coworker wishes to share with others. |
| [CWP Conversation](#cwp-conversation) | An ordered list of messages. |
| [CWP Decision](#cwp-decision) | A message which creates a checkpoint for coworkers to work against. |
| [CWP Invocation](#cwp-invocation) | An attempt at performing an action. |
| [CWP Policy](#cwp-policy) | A reusable definition of authority which may be granted. |
| [CWP Policy Grant](#cwp-policy-grant) | A concrete grant of a policy to a participant within a defined scope. |
| [CWP Outcome](#cwp-outcome) | The result of an invocation. |
| [CWP Adapter](#cwp-adapter) | A component that connects a participant to the graph. |
| [CWP Integration](#cwp-integration) | A specific connection between an adapter and a participant. |
| [CWP Secret](#cwp-secret) | A value whose disclosure is thoughtfully controlled. |
| [CWP Pack](#cwp-pack) | A bundle of definitions and resources intended to be used together. |

## CWP Participant

A participant is an addressable CWP resource that can receive action requests. A conversation or host service can be a participant, as can a person, AI, or software coworker. Accepting requests does not itself grant authority to perform them; applicable policies and grants still govern execution.

## CWP Coworker

A coworker is a participant that can also dispatch new independent work. @you, @gm, and the dice-rolling coworker in Text Adventuring are coworkers, and therefore participants. Conversations and host software can serve as non-coworker participants, performing operations within already-admitted work.

Coworker identity is independent of how work is carried out. An execution integration connects the coworker to the implementation that performs its actions. Calling a non-coworker participant can remain part of existing work; dispatching work to a coworker crosses an independent-work boundary.

A grant’s stop TTL prevents new independent coworker admissions under that grant. Already-admitted work can continue invoking non-coworker participants within the grant’s scope until kill TTL. At kill TTL, no further actions may use that grant. These boundaries depend on the participant’s role in execution, not whether its implementation is a person, AI, or deterministic software.

`cwp/define-coworker` declares a coworker's identity, actions, integrations,
and default integration. Actions are keyed by their action names. Each
integration names its ref, host adapter, and execution mode; its owner is the
coworker containing it. An action binding connects an integration and action to
an optional software handler.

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
                   (mem (caddr entry) '(session response action))))
            (std/field declaration 'integrations))
       (no (dups (map car (std/field declaration 'integrations))))
       (get (std/field declaration 'default_integration) (std/field declaration 'integrations))
       (proper (std/field declaration 'action_bindings))
       (all (fn (entry)
              (and (proper entry) (mem (len entry) '(2 3))
                   (let integration (get (car entry) (std/field declaration 'integrations))
                     (and integration (id 'action (caddr integration))))
                   (get (cadr entry) (std/field declaration 'actions))
                   (if (= 3 (len entry)) (cwp/function-p (caddr entry)) t)))
            (std/field declaration 'action_bindings))
       (no (dups (map (fn (entry) (list (car entry) (cadr entry)))
                      (std/field declaration 'action_bindings))))))

(def cwp/define-coworker (declaration)
  (if (cwp/coworker-valid-p declaration) declaration
      (err 'invalid-coworker-declaration)))
```

## CWP Capability

A capability names the kind of work that a policy can govern. Multiple actions can exercise the same capability, so that the same policy can apply across different implementations.

## CWP Action

An action declares operations that a participant can perform. The action has a name, and strongly typed inputs and outputs. Actions declare any capabilities that they exercise so that the runtime can evaluate applicable policies. Action names use `verb_with_snake_case--object_with_snake_case`, such as `respond_to--message`, `reply_to--message`, and `create--conversation`. The target participant is supplied separately. See the [CWP style guide](./style-guide.md).

## CWP Role

A role brings together multiple action definitions together into a set, which can be used by multiple coworkers.

## CWP Message

A message is a coworker's intention to update the CWR graph.

## CWP Conversation

A conversation is a list of messages.

## CWP Intent

An intent defines a specific type of message designed for strategic precision. It has purpose, end state, current state, constraints, judgement guidance, escalation criteria, verification conditions, activation + revalidation criteria, and an appendix.

## CWP Decision

A decision is a message that makes an intent binding for some portion of the graph.

## CWP Invocation

An invocation is an individual attempt to perform an action. It records the caller, the participant, the action, and the target of the action.

The runtime is responsible for generating the invocation. It is created as the start of an action chain, and the earliest actions are likely policy checks.

An invocation can have multiple ordered outcomes. Non-final outcomes leave it pending; a final outcome completes it. A redirect completes the original invocation. Following it is explicit and creates new linked work with fresh authority checks, including when the target is the same coworker through another integration.

## CWP Policy

A policy defines the rules that determine whether a participant may exercise a capability. The runtime evaluates those rules against the facts of an invocation and any applicable policy grants.

Resource definitions normally declare policy constraints, with explicit override points. Changing a resource’s policies requires authority under the policies in effect before the change; a proposed change cannot authorize itself.

Access control follows established IAM precedence: applicable explicit denials block grants, and no sufficient grant means implicit denial. Permission boundaries limit what grants can authorize without granting access themselves. A layered or z-index representation must preserve these rules. Exact policy schemas and attachment rules remain open.

These are protocol requirements. Enforcement claims belong to the particular host, adapter, or runtime and must be distinguished from verified behavior.

## CWP Policy Grant

Similarly to how an invocation is a single instance of an action, a policy grant is a concrete instance of a policy. It explains who granted the authority, who received the authority, and in which scope can the recipient exercise the capability. The scope can also limit the grant to particular resources, requests, budgets, or other conditions.

## CWP Outcome

An outcome is a resource recording a result of an invocation. Outcomes share an envelope identifying the invocation, status code, completion, and committed checkpoint; the action contract defines the result body. An invocation's outcomes form an ordered, append-only history closed by its final outcome.

A rejected proposal from the authorized executor produces a non-final outcome. None of the proposed changes are applied, and the invocation remains pending by default so the executor can revise the proposal or explicitly report failure. Storing the rejection outcome follows ordinary commit and checkpoint rules. Runtime-enforced expiry remains a separate boundary.

## CWP Adapter

An adapter connects a coworker to a system that delivers messages, receives
replies, or executes actions. A coworker declaration can name an adapter
binding. The host resolves that binding to an implementation and associates the coworker
with its authenticated identity. Grants govern what the coworker may do.

## CWP Integration

An integration describes an individual connection between an adapter and a coworker in the graph.
For example, a coworker could run actions through a Codex integration, receive and respond to work through a cwr-tui integration, or exchange messages through Gmail or Slack.

## CWP Secret

A secret is a value that can be referred to by ref, and to be read has disclosure requirements that must be fulfilled.

## CWP Secret Disclosure

A secret disclosure is a record of when a secret was disclosed and to whom. and for what purpose.

## CWP Pack

A pack is a complete reusable definition of a CWP graph. Packs can contain other packs.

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

A runtime is the software that operates on CWP graphs. It accepts action requests, creates invocations, evaluates authority, selects execution integrations, applies authorized changes, and records outcomes. A host supplies the environment in which the runtime runs.

Checkpoints identify graph state. The number of graphs a runtime supports and its process arrangement are implementation choices.

See [Coworker Runtime](../cwr/cwr.rbel.md#action-lifecycle) for the action lifecycle.
