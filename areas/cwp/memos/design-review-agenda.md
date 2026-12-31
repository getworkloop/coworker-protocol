# CWP review agenda

These are proposals for discussion, one question at a time. The
[decision record](design-decisions.md) contains the agreed behavior.
Question IDs Q35–Q46 retain their original numbers independently of
decision IDs. The examples use Motherboard and Metal to test the same rules.

## Workloop rebuild

Should the [first conversation](workloop-first-conversation.md) be the
first end-to-end acceptance test? The proposal follows a visitor from
anonymous use through a return visit on another device.

## Graph interfaces and delegation

- **Q35 · Can a graph delegate an operation internally without naming its
    executor to the caller?** Allow it within the caller's constraints.
    Keep execution attribution available for authorized audit. Require
    disclosure or approval when the grant restricts who may perform the work.
- **Q36 · What can a stranger discover about a graph?** Start with a minimal
    public description. Reveal additional operations and schemas only to
    eligible audiences. Test discovery without leaking private memberships.
- **Q37 · What does a caller pin when a graph changes its interface?** Pin the
    accepted contract revision for outstanding work. Require a new decision
    when a change affects authority, disclosure, price or delivery guarantees.

## Packs and graph customization

Q38 on pack installation is resolved by [decision 51](design-decisions.md#applications-packs-and-execution-placement).

- **Q39 · How should packs upgrade populated graphs?** Preview schema and policy
    changes, validate migrations and define recovery before switching revisions.
- **Q40 · Who can override a pack's default view?** Let authorized graph authors
    select a replacement without editing the installed pack. Preserve the
    underlying entity's authorization rules.

## Views and interaction

- **Q41 · How does a picker discover eligible choices?** Have i2 derive a
    scoped query from the action's inputs. Recheck selection at commit.
- **Q42 · How does a view reconcile pending actions?** Match the invocation
    identity to its receipt, even when live changes arrive out of order.
- **Q43 · What happens when a draft's source changes?** Preserve the user's
    edits, surface the conflict and require review of incompatible changes.

## External effects and evidence

- **Q44 · What evidence permits a retry after an uncertain send?** Require
    authoritative evidence of no effect or a valid deduplication guarantee
    covering the same request. Escalate when the guarantee expires.
- **Q45 · How does a graph account for an uncertain purchase?** Keep the
    unresolved amount reserved until reconciliation. Count a confirmed
    debit once, even if delivery is disputed.
- **Q46 · Who can inspect evidence after access changes?** Authorize receipt
    metadata, source material and external disclosure separately. Test a
    parent receiving a school update and a manager reviewing a hiring decision.

## Coworker-mediated synchronization

Decisions 101–102 keep reads local. When someone changes a profile picture,
how should their coworker keep authorized copies up to date?

- When should the recipient request an update, the owner push one, or the
  two coworkers agree to a subscription? How can either end it?
- How should delivery survive downtime, retries and duplicate or out-of-order
  updates without reverting to an older picture?
- How long may a recipient retain or display a picture when the source is
  offline? How do freshness checks differ for a live exposure and an
  independently published copy?
- When should a standing intent trigger automatic synchronization within
  existing grants, and when should the coworker ask before sharing?
