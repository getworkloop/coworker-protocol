# CWP proposals

These designs are retained for development and discussion. Their original
wording below includes proposed requirements; inclusion here does not claim
that the current runtime enforces them. The [core](cwp.rbel.md) describes the
current executable declarations and demonstrated behavior. Moving these
passages does not change runtime behavior or existing grants.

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

## CWP Policy Grant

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
