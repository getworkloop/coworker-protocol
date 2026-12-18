# Coworker Protocol

Coworker Protocol is a framework for running an autonomous organization. It helps people, AI, and software stay aligned to complete work independently.

A task describes what to do. An **Intent** is a document that describes what you want to accomplish and why it matters. Coworker Protocol helps organizations move away from assigning tasks and toward creating intents. We call this **strategic precision, tactical ambiguity**.

Stephen Covey famously put his seven-year-old son in charge of the family yard with one simple standard: keep it **green** and **clean**. Rather than dictating every step, Covey made his son the boss and judge of the yard, with Dad available for guidance only when asked.

This same principle is how organizations should work with AI, and Coworker Protocol is what enables it.

## What are we trying to accomplish?

 Imagine two customers paid for a workshop they couldn’t attend because your service was down. One asks for a refund. The other never writes in. How does your AI support coworker know to help them both?

An agent assigned to refund the first customer can close the ticket as soon as the payment goes through. The second customer is still out the price of the workshop.

For the workshop, the founder might write:

> We want to make customers whole when our service lets them down. **Everyone** who paid for the workshop and lost access should get their money back.

The word *everyone* gives support a reason to ask engineering, “Who else lost access?”

## Who is responsible for the work?

Each **coworker** has a distinct responsibility. Support owns the customer’s problem. Engineering can check the outage records. Billing can return money to the original payment. The founder sets the approval limit.

Engineering finds the second customer. They paid $60. Support has enough evidence to recommend a full refund. Now it needs billing to act.

## What can support ask billing to do?

Billing offers an **action** to issue a routine refund. Support can look up the actions available to it and inspect the **contract** for the one it needs. The contract identifies the required permission, what counts as a valid request, and what billing owes support in return.

Support sends the original payment ID and the amount. Billing must return a paid receipt matching both. A receipt for the other workshop attendee would leave support with no evidence that this customer got their money back.

## Who can authorize the payment?

Support uses its judgment to decide what’s fair. Its **permission** covers routine refunds up to $100. Coworker Runtime checks the request against the contract and support’s grant before billing acts.

For $60, billing can pay immediately. When the receipt comes back, support can write to someone who never filed a ticket: “You missed the workshop during our outage. We’ve refunded your $60.”

At $101, support can still recommend a full refund and explain why. Billing needs the founder’s approval for that specific payment and amount.

## How is this different from Claude Code?

[Claude Code](https://code.claude.com/docs/en/overview) helps you work on software. It can even [coordinate a team of coding agents](https://code.claude.com/docs/en/agent-teams). Coworker Protocol gives developers a way to define who can do what across people, AI agents, and software, and what counts as proof that the work is done.

Suppose you use Claude Code to build a refund service. When a customer asks for money back, who can authorize that service to pay? In the example above, Coworker Runtime checks support’s authority before billing acts. A $60 refund can go through while the founder is away. A $101 refund needs approval. Support checks the receipt against the original payment before telling the customer it’s done.

If you just want help writing or reviewing code, Claude Code may be enough. Consider Coworker Protocol when you want several coworkers to follow the same rules for handing off work without asking you to review every routine decision.

## How do you put the team together?

A **pack** defines the coworkers, the actions they offer, and the capabilities those actions require. As the developer, you supply the instructions support works from, the software that issues refunds, and the grants for your team.

## What's the point?

All of this leads to one outcome: Organizations that can run autonomously, with minimal back and forth from human coworkers.

### See it run

You can view the [executable company pack](/company/) yourself, which implements the payment handoff with a founder, support, and billing. A script supplies support’s decisions, including its recommendation to the founder. The runtime checks real requests against the contracts and grants, and billing records payouts in memory. The workshop investigation illustrates a decision you could delegate to an agent.

Here is the refund limit and the routine action’s contract from the pack, written in [RBel](/explore-rbel/):

```lisp
(def refund-needs-approval? (amount) (> amount 100))

(set routine-contract
  (cwp/define--action-contract 'routine routine? receipt?))
```

The contract names the permission (`routine`), the request check (`routine?`), and the receipt check (`receipt?`). The example runs two payments through billing:

| Request | Runtime result | Money returned |
| --- | --- | --- |
| Support requests $100 for payment 41. | 200 · Paid | $100 |
| Support requests $125 for payment 42 as a routine refund. | 400 · Above the routine limit | $0 |
| Support tries the approved action with its routine grant. | 403 · Missing permission | $0 |
| The founder grants approval for payment 42 and $125. Support tries again. | 200 · Paid | $125 |

The final ledger contains two refunds. Support could change how it investigates the next outage, and billing would still enforce the same limit.

[Build your first pack](/company/#try-the-pack) · Run the example in your browser or follow the local setup.
