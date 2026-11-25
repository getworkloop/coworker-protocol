# The Coworker Protocol

#### By Randall Bennett 24 Nov 2026, 06:15 EST

Every organism in the known universe has one goal: Acquire and use energy to survive. In the physical world, all energy dissipates. The amount of energy a physical system produces is almost always less than the amount of energy put into the system. There is one exception that we're aware of, and that's nuclear fusion. Miraculously, once a reaction of hydrogen turns into helium, the amount of usable energy can exceed the amount it takes to put into the system. 

Cooperation is like nuclear fusion for productivity. By pooling resources, defining rules and successfully adapting to external circumstances, cooperative participants cultivate more resources than the participants themselves contribute. For our purposes, an organization is the rules and norms required for a cooperative system to continue operating successfully. Work is actual activity required to operate the organization. Productivity is the net surplus resources created by the organization. Coworkers are the participants in the organization who actually perform the work.

You can trace organizational dynamics all the way back to all forms of life. I'm not a biologist, but I think an organism is how we'd define all things that are "alive." Single celled organisms have  organells that cooperate to keep the cell going. Eventually, cells cooperate to form algae, plants, animals, people, tribes, communities, cities, countries and eventually civilizations.

Ultimately, organisms are all seeking energy, and they spend their entire existence trying to find, consume, and cultivate it. People invented agriculture as an organizational way to predictably cultivate energy, and farming livestock as a way of storing protein. For the majority of human existence, people either worked to create food, capture food, or create ways to create and capture food.

Farming is turning energy into resources, violence is taking energy that already exists and obtaining it without regard for others, and innovation is creating systems for reliably doing both.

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

---

## The RBel "language"

Paul Graham's Bel language is the sole source of inspiration for the syntax and norms we follow in RBel (pronounced "Rebel"). We use RBel to represent strategic information separately from tactical information. The preceeding text you've seen up till now is all the strategic information used to describe the why of Coworker Protocol (CWP from now on.) 

Paul Graham's original Bel source was accompanied by a guide explaining the source code of the actual language. He also described two phases, a formal phase where the language is defined, and an implementation phase where the actual language could be used by a computer.

We're doing a similar thing, but unlike 2019 when PG released Bel, we have large language models that can help build the implementation phase alongside the formal phase without the two causing cross contamination (I hope). While I've been writing the preceding text, GPT 6.2 Astra on max reasoning effort has been busy taking a simple call `(nof 10 (rand 10))` and optimizing it from its original interpreted state at about 5 seconds to under 1ms. Obviously we intend to get it to be faster than that, but the point is I'm not writing the compiler / interpreter, GPT is, and it's writing it in RBel and turning that into Web Assembly.

Conventions for RBel examples: In the `rbel example` blocks, `=>` marks the result an expression should produce, and `~=` marks a result it should not produce. `typename>` means the result should have that type; for example, `err>` means the expression should produce a value of type `err`, with the string representation of the expression if available. 

Each `rbel example` block can evaluate on its own, and blocks intended to share context either are presented as `rbel example=scope-name` or are embedded in the same block. `rbel example` blocks that aren't named scopes run in the context of the greater page.

I didn't intend to create RBel at all. CWP protocol is only implemented in RBel because every time I tried to implement it another way, I found that I lacked the expressive power to keep the strategic ambiguity limited, while encouraging tactical ambiguity. An example of Bel's great usage of its own form of tactical ambiguity is how it represents numbers. There is no number type in Bel. Instead, a number is made up as a series of `t` values in a list.

```rbel example
(lit num (+ (t t) (t t t)) (+ () (t)))
=>
2/3

(lit num (+ (t t t) (t)) (+ () (t)))
=>
3

(lit num (+ () (t)) (+ (t) (t)))
=>
+i

(lit num (+ () (t)) (+ (t t) (t)))
=>
+2i
```

Luckily, we can just use the regular forms: `2/3`, `3`, `+i`, and `+2i` when we're writing Bel, but under the hood what's happening is we're expressing the intent (a word I'll use frequently) without expressing tactically how it ends up. That means whether the computer stores `2/3` as two ints, a float, whatever, we don't care because we're just trying to express the intent, which is a fraction. When we multiply two fractions together, we get the same result as multiplying two fractions, we don't care how the computer computed it, the AI generated it, or the person calculated it.[^js joke]

```rbel example
(* 2/3 2/3)
=>
4/9

(+ 0.1 0.2)
=>
0.3
```

OK enough about Bel and RBel. They're the tactical implementation of CWP, not the strategy. If we're successful, you can mostly ignore these tactics and focus on what we're aiming for: Strategic precision.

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

## The CWP Definition

A CWP definition is a schema that describes the properties of a CWP Resource. If you're thinking of it like object oriented programming, a CWP Definition would be the "class" definition, while a "CWP Node" is more like an instance. Every resource and definition are globally addressable and explicitly connectable to each other.

## The CWP Edge

CWP Edges are how we connect resources together. Edges are directed, and by default unidirectional. Edges can carry metadata to make querying them more convenient. In CWPDB, edges live in their own table, separate from nodes.

## The CWP Node

A CWP Node is meant to be an instance of a CWP Definition. Sometimes we store them as files, sometimes we store them as data in a database (CWPDB probably) but it's an individually addressable unit.

## CWP Core Definitions

| Name | Description |
| --- | --- |
| [CWP Actor](#cwp-actor) | The precise identity to which an action is attributed. |
| [CWP Coworker](#cwp-coworker) | A person, AI or software participant in coworker protocol which can receive work and act. |
| [CWP Role](#cwp-role) | Sets of actions, instructions, requirements, or other information that can be composed with multiple coworkers. (A pack of behaviors.) |
| CWP Message | Information a coworker wishes to share with others. |
| [CWP Conversation](#cwp-conversation) | An ordered list of messages. |
| [CWP Decision](#cwp-decision) | A message which creates a checkpoint for coworkers to work against. |
| [CWP Action](#cwp-action) | A named operation with strongly typed inputs and outputs. |
| [CWP Invocation](#cwp-invocation) | An attempt at performing an action. |
| [CWP Outcome](#cwp-outcome) | The result of an invocation. |
| [CWP Adapter](#cwp-adapter) | A component that connects an actor to the graph. |
| [CWP Integration](#cwp-integration) | A specific connection between an adapter and an actor. |
| [CWP Capability](#cwp-capability) | A named kind of work which policies may need to enforce. |
| [CWP Policy](#cwp-policy) | A reusable definition of authority which may be granted. |
| [CWP Policy Grant](#cwp-policy-grant) | A concrete grant of a policy to an actor within a defined scope. |
| [CWP Secret](#cwp-secret) | A value whose disclosure is thoughtfully controlled. |
| [CWP Pack](#cwp-pack) | A bundle of definitions and resources intended to be used together. |

## CWP Actor

## CWP Coworker

## CWP Role

## CWP Conversation

## CWP Action

## CWP Invocation

## CWP Outcome

## CWP Decision

## CWP Adapter

## CWP Integration

## CWP Capability

## CWP Policy

## CWP Policy Grant

## CWP Secret

## CWP Pack



```rbel code
(+ 1 1)
```





[^js joke]: JavaScript programmers probably recognize that `0.1 + 0.2` thing as the infamous js precision annoyance.

```rbel
(lit num (+ (t) (t t t t t t t t t t)) (+ () (t))); 1/10th or 0.1
(lit num (+ (t) (t t t t t))       (+ () (t))); 1/5th or 0.2

(+ 0.1 0.2)
=>
0.3

(+ 1/10 1/5)
=>
3/10

(+ 0.1 0.2)
~=>
0.30000000000000004

(= (+ 0.1 0.2) 0.3)
=>
t

(= (+ 0.1 0.2) 0.30000000000000004)
=>
nil

```

