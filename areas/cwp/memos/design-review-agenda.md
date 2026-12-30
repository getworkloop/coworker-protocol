# CWP review agenda after decision 34

These are proposals for discussion, one question at a time. The
[decision record](design-decisions.md) contains the agreed behavior.
The examples use Motherboard and Metal to test the same rules.

## Graph interfaces and delegation

35. **Can a graph delegate an operation internally without naming its
    executor to the caller?** Allow it within the caller's constraints.
    Keep execution attribution available for authorized audit. Require
    disclosure or approval when the grant restricts who may perform the work.
36. **What can a stranger discover about a graph?** Start with a minimal
    public description. Reveal additional operations and schemas only to
    eligible audiences. Test discovery without leaking private memberships.
37. **What does a caller pin when a graph changes its interface?** Pin the
    accepted contract revision for outstanding work. Require a new decision
    when a change affects authority, disclosure, price or delivery guarantees.

## Packs and graph customization

38. **What does installing a pack do?** Register versioned declarations and
    show requested grants separately. Require approval before activating
    external effects or standing work.
39. **How should packs upgrade populated graphs?** Preview schema and policy
    changes, validate migrations and define recovery before switching revisions.
40. **Who can override a pack's default view?** Let authorized graph authors
    select a replacement without editing the installed pack. Preserve the
    underlying entity's authorization rules.

## Views and interaction

41. **How does a picker discover eligible choices?** Have i2 derive a
    scoped query from the action's inputs. Recheck selection at commit.
42. **How does a view reconcile pending actions?** Match the invocation
    identity to its receipt, even when live changes arrive out of order.
43. **What happens when a draft's source changes?** Preserve the user's
    edits, surface the conflict and require review of incompatible changes.

## External effects and evidence

44. **What evidence permits a retry after an uncertain send?** Require
    authoritative evidence of no effect or a valid deduplication guarantee
    covering the same request. Escalate when the guarantee expires.
45. **How does a graph account for an uncertain purchase?** Keep the
    unresolved amount reserved until reconciliation. Count a confirmed
    debit once, even if delivery is disputed.
46. **Who can inspect evidence after access changes?** Authorize receipt
    metadata, source material and external disclosure separately. Test a
    parent receiving a school update and a manager reviewing a hiring decision.
