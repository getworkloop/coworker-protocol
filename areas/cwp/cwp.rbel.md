# The Coworker Protocol

#### By Randall Bennett 24 Nov 2026, 06:15 EST

Every organism in the known universe has one goal: Acquire and use energy to survive. In the physical world, all energy dissipates. The amount of energy a physical system produces is almost always less than the amount of energy put into the system. There is one exception that we're aware of, and that's nuclear fusion. Miraculously, once a reaction of hydrogen turns into helium, the amount of usable energy can exceed the amount it takes to put into the system. 

Cooperation is like nuclear fusion for productivity. By pooling resources, defining rules and successfully adapting to external circumstances, cooperative participants cultivate more resources than the participants themselves contribute. For our purposes, an organization is the rules and norms required for a cooperative system to continue operating successfully. Work is actual activity required to operate the organization. Productivity is the net surplus resources created by the organization. Coworkers are the participants in the organization who actually perform the work.

You can trace organizational dynamics all the way back to all forms of life. I'm not a biologist, but I think an organism is how we'd define all things that are "alive." Single celled organisms have  organells that cooperate to keep the cell going. Eventually, cells cooperate to form bacteria, plants, animals, people, tribes, communities, cities, countries and eventually civilizations.

Ultimately, organisms are all seeking energy, and they spend their entire existence trying to find, consume, and cultivate it. People invented agriculture as an organizational way to predictably cultivate energy, and farming livestock as a way of storing protein. For the majority of human existence, people either worked to create food, capture food, or create ways to create and capture food.

Farming is turning energy into resources, violence is taking energy that already exists and obtaining it without regard for others and innovation is creating systems for reliably doing both.

One particularly useful innovation is people's application of nitrogen. Farmers discovered that soil could be improved by using manure, and that meant a lot more vegitables could be grow more reliably. in the 1800s, people started mining nitrates and using them as fertilizer. In 1909 Fritz Haber demonstrated how to turn nitrogen from the air into ammonia. In 1913 the first large scale nitrogen production plant started operating. Throughout the 20th century, ammonium nitrate helped farmers massively increase crop yields, right as the industrial revolution kicked into high gear. For the first time in human history, the majority of people were no longer farmers!

In 1995, a farmer and army veteran named Terry Nichols bought 4,000 pounds ammonium nitrate fertilizer at the Mid-Kansas Cooperative Association in McPherson, Kansas. He provided that fertilizer to Timothy McVeigh, who created an ammonium nitrate bomb to destroy the Oklahoma City Federal Building, killing 168 people, including 19 children at a daycare. 

Fritz Haber's same ammonia synthesis powered many of the artillery shells and bombs at the front lines of World War I. He separately helped develop and deploy chlorine gas as a chemical weapon.

Most innovations have duality like this. That doesn't make the innovation something we should feel ashamed of, or that we should stop from happening. We need organization to help us create rules, norms, trust, and verification so we get more crops and fewer bombs.

The Coworker Protocol is my attempt at creating a system where AI, software and people are all equal participants. When we say coworker, we mean interchangably, a determinstic software program, an artificially intelligent computer program, or a naturally intelligent person. Each coworker has the same abilities, the same responsibilities, and can delegate and receieve authority to perform actions.

We're largely following Paul Graham's format for his introduction of the Bel language. Our implementation of Bel, we call RBel (pronounced "rebel") is what you're reading right now. It's a programming language designed for people, ai, and software to be able to have a single artifact as the source of truth.

In organizational design, there are two pillars: Strategy and tactics. Strategy is the "why", and tactics are the "how." Strategic ambiguity is something to be avoided as much as is reasonable. Every coworker in an organization should ideally be rowing in the same direction at the same cadence. Tactical ambiguity on the other hand, is a feature not a bug.

I live in the suburbs of New York City, and everyone has generally well-kept homes. We do not have a "homeowner's association." Homeowners' associations (HOAs) often strike fear into the hearts of homeowners. HOAs make homeowners endure parliamentary procedure just to change the color of paint on their home. Bureaucratic processes are the extreme example of tactical clarity: they don't allow for any movement or variation, and squash individual judgement to make the system run as clearly as possible.

While picking the paint color of your home probably shouldn't endure due-process like levels of scrutinity, deciding who can be legally detained and who has the right to freedom of speech probably are good things to have be tactically unambiguous. Laws help people design the underpinnings of human organizations.

Code is the same thing... it is a tactically unambiguous set of rules to follow in a specific order to complete a computation. Unlike laws, there is a completely binary representation as to whether a line of code was followed: True or false.

Figuring out when tactical ambiguity is a feature and not a bug is simple: Is the change I'm planning to make reversable? If you can easily undo it or change it when unexpected effects happen, tactical ambiguity is a good thing. When the changes are irreversable or cascade uncontrollably, tactical ambiguity is a bad thing.

Tactical ambiguity lets the coworker executing the tactics make the best judgement with the amount of available data. Like quantum physics, the act of doing work invariably changes the nature of the work. Tactical ambiguity allows the coworker to rapidly adapt to data as its created or consumed. Prescriptive authority, or checking for permission constantly, leads to subpar results, draconian processes, and decision fatigue.

## Protocol basics

We'll go through each resource and definition... ideally not using anything before we've defined it.

## The CWP Resource

All of CWP is defined by resources that link together. That means URLs. They look ilke normal HTTP style URLs except one thing: They're reverse DNS. There's reasons for that, but for now just trust me. I'll explain later. 

```rbel
(let local "./relativePath")
(let remote "cwp://<root>[@checkpoint]/[<path>][#fragment]")
(let graphRelative "~@[/<path>][#<fragment>]")
```

So this document's absolute URL is:

```rbel
cwp://org.coworkerprotocol/cwp.rbel.md
```

An optimized verison of this document designed for computers first is:

```rbel
cwp://org.coworkerprotocol/cwp.rbel
```

For now, it's safe to just think of it like an HTTP url or uri (where it might not resolve to an actual file yet). Ignore the checkpoint segment for now, we'll explain that later.

For local paths, we only allow relative to the current path, never aboslute relative to the filesystem.

```rbel
(cwp-url "./path.txt")
=>
"./path.txt"; might resolve to an absolute filesystem path for access needs

(cwp-url "../path.txt")
=>
"../path.txt"; same re absolute path

(cwp-url "/Users/randallb/path.txt")
err>
error: Can't use an absolute path
```

Then how do you use absolute paths? They're graph absolute, not filesystem absolute.

```rbel
(cwp-url "~@/path.txt")
=>
"" ; wherever the root of the graph is plus path.txt
```

### Bindings

A binding connects a short name to a resolver in the current resolution context. `~@` selects the current graph. A named reference such as `~runtime/invocations/edit` asks the resolver bound to `runtime` to resolve the path that follows it. Grants determine what an actor may do with the resolved resource.

Resolve relative binding targets from the directory containing the document that declares them. In TeamWorkspace's root `MAIN.rbel.md`, a binding named `engineering` can target `./packs/engineering/`. In that context, `~engineering/MAIN.rbel.md` resolves through the named binding. `~@/engineering` addresses a path in the current graph.

A local runtime can address records it issues beneath `cwp://local.<hostname>/runtimes/<runtime-id>`. Keep the registered address stable if the machine's hostname changes so existing links still resolve. A runtime record can link to a resource in another graph by its resolved address.

## The CWP Definition

A CWP Definition is kind of like a schema.

## The CWP Edge

A CWP Edge connects two resources together in the graph.

## The CWP Node

A CWP Node is meant to be an instance of a CWP Definition. Sometimes we store them as files, sometimes we store them as data in a database (CWPDB probably) but it's an individually addressable unit.

## CWP Runtime

## CWP Core Definitions

| Name | Description |
| --- | --- |
| [CWP Actor](#cwp-actor) | The precise identity to which an action is attributed. |
| [CWP Coworker](#cwp-coworker) | A person, AI or software participant in coworker protocol which can receive work and act. |
| [CWP Capability](#cwp-capability) | A named kind of work which policies may need to enforce. |
| [CWP Action](#cwp-action) | A named operation with strongly typed inputs and outputs. |
| [CWP Role](#cwp-role) | Sets of actions, instructions, requirements, or other information that can be composed with multiple coworkers. (A pack of behaviors.) |
| [CWP Message](#cwp-message) | Information a coworker wishes to share with others. |
| [CWP Conversation](#cwp-conversation) | An ordered list of messages. |
| [CWP Decision](#cwp-decision) | A message which creates a checkpoint for coworkers to work against. |
| [CWP Invocation](#cwp-invocation) | An attempt at performing an action. |
| [CWP Policy](#cwp-policy) | A reusable definition of authority which may be granted. |
| [CWP Policy Grant](#cwp-policy-grant) | A concrete grant of a policy to an actor within a defined scope. |
| [CWP Outcome](#cwp-outcome) | The result of an invocation. |
| [CWP Adapter](#cwp-adapter) | A component that connects an actor to the graph. |
| [CWP Integration](#cwp-integration) | A specific connection between an adapter and an actor. |
| [CWP Secret](#cwp-secret) | A value whose disclosure is thoughtfully controlled. |
| [CWP Pack](#cwp-pack) | A bundle of definitions and resources intended to be used together. |

## CWP Actor

## CWP Coworker

## CWP Capability

A capability names the kind of work that a policy can govern. Multiple actions can exercise the same capability, so that the same policy can apply across different implementations.

## CWP Action

An action declares operations that an actor can perform. The action has a name, and strongly typed inputs and outputs. Actions declare any capabilities that they exercise so that the runtime can evaluate applicable policies.

## CWP Role

## CWP Message

## CWP Conversation

## CWP Decision

## CWP Invocation

An invocation is an individual attempt to perform an action. It records the caller, the actor, the action, and the target of the action.

The runtime is responsible for generating the invocation. It is created as the start of an action chain, and the earliest actions are likely policy checks.

The runtime can generate an outcome whenever it deems the invocation to be finished.

## CWP Policy

A policy defines the rules that determine whether an actor may exercise a capability. The runtime evaluates those rules against the facts of an invocation and any applicable policy grants.

## CWP Policy Grant

Similarly to how an invocation is a single instance of an action, a policy grant is a concrete instance of a policy. It explains who granted the authority, who received the authority, and in which scope can the recipient exercise the capability. The scope can also limit the grant to particular resources, requests, budgets, or other conditions.

## CWP Outcome

An outcome records how an invocation completed. It can contain the action's result or a policy denial that ended the chain before the actor could run.

## CWP Adapter

An adapter connects a coworker to the system that delivers messages and
receives replies. A coworker declaration can name an adapter binding. The
host resolves that binding to an implementation and associates the coworker
with its authenticated identity. Grants govern what the coworker may do.

## CWP Integration

## CWP Secret

## CWP Pack

A pack can declare a subpack by naming its binding and its source. When the source is a directory, the runtime selects the `MAIN.rbel.md` directly inside it. Each subpack defines its own team of coworkers.

Before evaluating a subpack entry point, the runtime sets `~@` to the subpack's graph and binds `~parent` to the immediate parent pack's graph. When TeamWorkspace mounts Engineering, `~parent/MAIN.rbel.md` resolves to TeamWorkspace's entry point from inside Engineering. A standalone pack has no parent binding.

The runtime checks read authority for the resolved entry point before supplying its source to RBel. A denied read stops the mount before evaluation. The runtime evaluates an authorized entry point in its own document environment and uses its final value as the subpack declaration.


## Pack constructors

A pack table names the pack and groups its coworkers and subpack references.
A coworker can declare what it needs in its own table. Subpack sources remain
references until the runtime mounts them.

```rbel code
(load "rbel.rbel.md")
```
```rbel code
(def coworker (name (o adapter) . requirements)
  (list (join 'type 'coworker)
        (join 'name name)
        (join 'adapter adapter)
        (join 'requirements requirements)))

(def subpack (name source)
  (list (join 'type 'subpack)
        (join 'name name)
        (join 'source source)))

(def requires (resource operation)
  (list (join 'resource resource)
        (join 'operation operation)))

(def pack (name coworkers subpacks)
  (list (join 'type 'pack)
        (join 'name name)
        (join 'coworkers coworkers)
        (join 'subpacks subpacks)))

(list (join 'pack pack)
      (join 'coworker coworker)
      (join 'subpack subpack)
      (join 'requires requires))
```
