# Building a Coworker Protocol pack

When the founders hand customer support over to an AI agent, which
decisions should they hand over with it?

A [Coworker Protocol](areas/cwp/cwp.rbel.md) **pack** describes who
works together and what they can count on each other to do. This
company gives support discretion to decide when a customer deserves
a refund. The founders keep the final say on payments over $100.

We’ll build the pack, then run it with two customers. A script supplies
the decisions and billing records the refunds in memory. No money moves.

## A company

A customer writes, “I finally got back into my account. Am I going to
be charged for the month I was locked out?”

The founders have never discussed a lockout. They have, however,
agreed that customers shouldn't pay for service the company couldn't
provide. That gives support a reason to look into the charge even
though the customer hasn't asked for a refund.

The charge was $125. Who needs to be involved?

## Coworkers

Three coworkers share responsibility for the answer. The founder sets
the policy, support interprets it and billing returns the money.

CWP uses the same function to describe a person, an AI agent and a
piece of software. The host gives the protocol document a short name,
`~cwp`. We call this a binding. Wherever we keep the pack, we can
load `~cwp` to get `cwp/define--coworker`.

We’ll use `company` as the namespace so readers can inspect the
ledger and try the refund policy from outside the pack.

```rbel code=protocol
(namespace company)
(load "~cwp")
```

### People

The founder made the promise to customers and stands behind it.
The founder wants to hear about a $125 refund while there's still
time to ask why.

```rbel code=founder
(set founder
  (cwp/define--coworker
    '((ref founder) (integrations ((desk local session)))
      (default_integration desk))))
```

```rbel example=identity
(record/get founder 'ref)
=> founder
```

### AI

Support owns the customer's problem. It might check the account
history, ask engineering about an outage or learn something from
the customer that nobody thought to record. The founders can explain
what would justify a refund without anticipating every way to find out.

```rbel code=support-desk
(set support-desk
  '((ref support) (integrations ((agent local session)))
    (default_integration agent)))
```

```rbel example=support
(record/get support-desk 'default_integration)
=> agent
```

### Software

Billing knows which payment went through. Once the company decides to
return the money, billing owes support a receipt for that payment.
Here the ledger records every payout, including any duplicates.

```rbel code=software
(set ledger nil)
(export ledger)
```

```rbel example=empty
ledger
=> nil
```

## Actions

“Handle this complaint” leaves support room to investigate.
“Return $125 on payment 42” leaves billing very little room for
interpretation. Both are jobs one coworker can ask another to do.
CWP calls each kind of job an **action**.

### Requests

By the time a refund reaches billing, two facts matter. Which payment
should the company refund, and how much should it return? The company
has two full refunds to consider, one for $100 and the lockout for $125.
Both amounts are in whole dollars.

```rbel code=payments
(set routine-refund '((payment 41) (amount 100)))
(set customer-refund '((payment 42) (amount 125)))
```

```rbel example=amount
(record/get customer-refund 'amount)
=> 125
```

The [$100 rule](README.md#whats-with-all-the-parentheses) answers
a narrow question. Does the founder need to get involved?

Try changing the limit from 100 to 150 and running the company again.
The examples marked `=>` describe the original $100 policy. With a
higher limit, look for a change in who handles payment 42. The
customer should still get exactly one refund.

```rbel code=policy
(def refund-needs-approval? (amount) (> amount 100))
(export refund-needs-approval?)
```

```rbel example=limit
(refund-needs-approval? 100)
=> nil

(refund-needs-approval? 101)
=> t
```

Keeping that rule in billing means the limit still applies if support
misunderstands it. A routine refund has to fit within the limit.

```rbel code=requests
(def refund? (request)
  (and (record? request)
       (record/get request 'payment)
       (> (record/get request 'amount) 0)))

(def routine? (request)
  (and (refund? request)
       (no (refund-needs-approval? (record/get request 'amount)))))
```

```rbel example=routine
(routine? routine-refund)
=> t

(routine? customer-refund)
=> nil
```

### Results

A receipt for the wrong payment could leave one customer waiting
and another with an unexpected credit. Billing's answer has to agree
with the request.

```rbel code=receipt-test
(def issue--refund (session invocation request)
  (set ledger (cons request ledger))
  (record/create 'status 'paid 'refund request))

(def receipt? (request result)
  (= result (record/create 'status 'paid 'refund request)))
```

```rbel example=matching
(receipt? routine-refund (record/create 'status 'paid 'refund routine-refund))
=> t

(receipt? customer-refund (record/create 'status 'paid 'refund routine-refund))
=> nil
```

Support can also finish its investigation with a recommendation.
That distinction matters to the customer. A recommendation means
the company still owes them a decision.

```rbel code=answer
(def answer? (request result)
  (and (= request (record/get result 'refund))
       (mem (record/get result 'status) '(recommended paid))))
```

### Contracts

The founders need to know what they can expect when they delegate a
job. An action's **contract** names the permission it requires and
describes a valid request and result. Support can recommend a refund
or report that billing paid it.

```rbel code=support-contract
(set support-contract
  (cwp/define--action-contract 'assign refund? answer?))
```

Billing offers two ways to return money. The authority required
changes above $100. The receipt the customer needs stays the same.

```rbel code=contracts
(set routine-contract
  (cwp/define--action-contract 'routine routine? receipt?))
(set approved-contract
  (cwp/define--action-contract 'approved refund? receipt?))
```

```rbel example=required
(record/get routine-contract 'capability)
=> routine

(record/get approved-contract 'capability)
=> approved
```

## Capabilities and authority

The founders could give support access to every refund and ask it
to remember the limit. Then every change to the agent's instructions
could change how much money it spends.

Instead, the company separates permission to issue routine refunds
from permission to issue an approved refund. CWP calls each permission
a **capability**. The pack lists them alongside the capabilities
coworkers need to assign work, read records and report results.

```rbel code=capabilities
(set capabilities
  '(assign routine approved read-resource execute--invocation complete--invocation))
```

## Putting the pack together

The company can now decide where each responsibility belongs.
Billing owns both refund actions.

```rbel code=billing-actions
(set billing-actions
  (record/create 'issue--routine routine-contract
                 'issue--approved approved-contract))
```

Support can change how it investigates complaints. Billing can
change how it processes payments. Each coworker can rely on the
other's contract through those changes.

```rbel code=team
(set support
  (cwp/define--coworker
    (record/with support-desk 'actions
      (record/create 'handle--refund support-contract))))

(set billing
  (cwp/define--coworker
    (record/create 'ref 'billing
      'integrations '((payments cwr/adapters/software action))
      'default_integration 'payments
      'actions billing-actions
      'action_bindings (list (list 'payments 'issue--routine issue--refund)
                             (list 'payments 'issue--approved issue--refund)))))
```

The pack brings the founder, support and billing together. A second
office could reuse the pack with its own payment history and grants.

```rbel code=company
(set company
  (cwp/define--pack
    (record/create 'ref 'company 'parameters nil 'resources nil
      'capabilities capabilities
      'coworkers (list founder support billing))))
```

```rbel example=roster
(map (record/get company 'coworkers) (fn (coworker) (record/get coworker 'ref)))
=> (founder support billing)
```

## Running the company

### Creating a graph

A **graph** is one instance of the company, with its own permissions
and history. [Coworker Runtime](areas/cwr/runtime.rbel.md) runs this
one locally.

The host supplies both the runtime and its software adapter through
`~cwr`. The runtime checks permissions. The adapter connects
authorized requests to the billing function.

```rbel code=runtime
(load "~cwr")
```

```rbel code=adapters
(set adapters
  (list '(local session nil)
        (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)))
```

### Granting permissions

The founder wants to approve this customer's refund without giving
support the right to approve the next one. The delegation describes
the most the founder can authorize in this case.

```rbel code=delegation
(set approval
  (record/create 'issuer 'founder 'recipient 'support
    'target 'billing 'action 'issue--approved 'input customer-refund))
```

A **grant** gives a coworker permission to act. Support starts with a
standing grant for routine refunds. The founder can issue a separate
grant for the $125 refund after reviewing the case.

```rbel code=grants
(set setup
  (record/create 'ref 'refunds 'runtime_ref 'local 'parameters nil
    'grants '((manage founder (assign read-resource))
              (serve support (read-resource execute--invocation complete--invocation))
              (standard support (routine))
              (process billing (execute--invocation complete--invocation)))
    'execution_grants '(((billing payments) (process)))
    'delegations (record/create 'approve approval)))
```

Each coworker has a session of its own. That lets the runtime tell
who's asking, even when two coworkers ask for exactly the same thing.

```rbel code=sessions
(set graph (cwr/create--graph company 'founder setup adapters))
(set founder-session (cwr/open--session graph 'founder))
(set support-session (cwr/open--session graph 'support))
(set billing-session (cwr/open--session graph 'billing))
```

```rbel example=recipient
(record/get approval 'recipient)
=> support
```

### Delegating work

What work has the founder actually handed off? For the $100 refund,
the founder can pass along the complaint and expect a receipt.

```rbel code=assign
(def assign--refund (request key)
  (let job (record/create 'request_id key 'input request)
    (cwr/request--invocation founder-session 'support 'handle--refund job '(manage))))

(set routine-task (assign--refund routine-refund "routine"))
(set routine-work (cwr/receive--invocation support-session routine-task '(serve)))
```

Support takes responsibility for getting the money back to the
customer. Its request to billing belongs to the same job.

```rbel code=ask
(def ask--billing (request task action grants key)
  (let job (record/create 'request_id key 'parent_invocation_ref task 'input request)
    (cwr/request--invocation support-session 'billing action job grants)))

(set routine-request
  (ask--billing (record/get routine-work 'input) routine-task
                'issue--routine '(standard) "ordinary"))
```

Billing can act as soon as the runtime admits the request. If the
runtime has already refused it or billing has already answered,
support can read that outcome directly.

```rbel code=outcome
(def outcome (request)
  (withs (job (cwr/read--resource support-session request)
          existing (record/get job 'final_outcome_ref)
          result (or existing (cwr/run--invocation billing-session request '(process))))
    (cwr/read--resource support-session result)))

(set routine-outcome (outcome routine-request))
```

```rbel example=paid
(record/get routine-outcome 'status_code)
=> 200

ledger
=> (((payment 41) (amount 100)))
```

The founder gets the receipt without having to approve the payment.

```rbel code=report
(def report (task result)
  (withs (answer (record/create 'submission_id (prs task) 'result result)
          submission (cwr/submit--result support-session task answer '(serve)))
    (record/get submission 'outcome_ref)))

(set routine-report (report routine-task (record/get routine-outcome 'result)))
```

### Who can return $125?

The founders would like the customer who lost a month of service
to get the same quick resolution. What happens if support tries to
return $125 on its own?

At the original limit, billing rejects the routine request. At $150
the same request succeeds and support can send the receipt right away.

```rbel code=review
(set review (assign--refund customer-refund "review"))
(set work (cwr/receive--invocation support-session review '(serve)))
(set requested (record/get work 'input))
(set attempt (ask--billing requested review 'issue--routine '(standard) "first"))
(set first-result (outcome attempt))
(set routine-paid (= (record/get first-result 'status_code) 200))
```

```rbel example=over-limit
(record/get first-result 'status_code)
=> 400
```

If the routine request failed, support tries the action for larger refunds.
That action accepts the amount. The runtime checks support's
grant and refuses the request before it reaches billing.

```rbel code=early
(set denied
  (if (no routine-paid)
    (outcome (ask--billing requested review 'issue--approved '(standard) "early"))))
```

```rbel example=permission
(record/get denied 'status_code)
=> 403

ledger
=> (((payment 41) (amount 100)))
```

Support can still explain why the company owes the customer a full
refund. The founder has a decision to make and the evidence to make it.

```rbel code=recommendation
(set recommendation
  (record/create 'status 'recommended 'refund requested 'reason 'month-long-lockout))
(set review-result
  (report review (if routine-paid (record/get first-result 'result) recommendation)))
(set answer (record/get (cwr/read--resource founder-session review-result) 'result))
```

### Approving one payment

When support recommends a refund, the founder agrees and grants
permission for one payment. If support already paid the customer,
the founder gets a receipt and skips the approval.

```rbel code=approval
(set task (if (no routine-paid) (assign--refund (record/get answer 'refund) "approved")))
(set permission (if task (cwr/issue--grant founder-session 'approve task)))
(set approved-work (if task (cwr/receive--invocation support-session task '(serve))))
(set decision (if permission 'founder 'support))
(export decision)
```

Suppose support requests $150, or copies the right amount into
the wrong customer's case. How much of the founder's approval
carries over?

```rbel code=scope
(def request--approved-refund (request key)
  (if permission
    (outcome (ask--billing request task 'issue--approved (list permission) key))))

(set higher (request--approved-refund (record/with customer-refund 'amount 150) "higher"))
(set other (request--approved-refund (record/with customer-refund 'payment 43) "other"))
```

With the $100 limit, neither change is covered. The only payout so far is the $100 refund.

```rbel example=scope
(record/get higher 'status_code)
=> 403

(record/get other 'status_code)
=> 403

ledger
=> (((payment 41) (amount 100)))
```

With the original payment and amount, support can finish the job.

```rbel code=pay
(set paid
  (if routine-paid first-result
      (request--approved-refund (record/get approved-work 'input) "pay")))
```

```rbel example=success
(record/get paid 'status_code)
=> 200
```

### What if the reply gets lost?

Support needs to know whether it can tell the customer the money is
on its way. Asking again with the same request ID recovers the original
answer. A second payment against a one-time grant would require another approval.

```rbel code=retry
(set retry
  (if routine-paid
      (outcome (ask--billing requested review 'issue--routine '(standard) "first"))
      (request--approved-refund customer-refund "pay")))
(set again (request--approved-refund customer-refund "second"))
```

```rbel example=retry
(= retry paid)
=> t

(record/get again 'status_code)
=> 403
```

The founder gets the receipt. The ledger shows one refund per payment,
newest first.

```rbel code=receipt
(set receipt (if routine-paid review-result (report task (record/get retry 'result))))
(set final-report (cwr/read--resource founder-session receipt))
ledger
```

```rbel example=receipt
(record/get final-report 'result)
=> ((status paid) (refund ((payment 42) (amount 125))))

ledger
=> (((payment 42) (amount 125)) ((payment 41) (amount 100)))
```

A real billing service also needs protection against duplicate payouts
if it crashes after moving money and before saving the receipt.

## Feedback and improvement

The receipt answers “Did the customer get $125 back?” It can't answer
“Would support recognize the same obligation next time?”

When support makes a recommendation, the founder grades both the refund
and the reason support gave. Support can read that feedback.

```rbel code=feedback
(set expected
  (record/create 'status 'recommended 'refund customer-refund 'reason 'month-long-lockout))
(set score (if (= answer expected) +3 -2))
(set grade (if task (cwr/grade--resource founder-session review-result score nil 'full-month-v1)))
```

```rbel example=feedback
(record/get (cwr/read--resource support-session grade) 'score)
=> 3
```

Now ten customers have reported the same lockout. Support could earn
a perfect score on every case and still miss everyone who paid for a
month of service and never wrote in.

The founders' promise applies to those customers too. That's a reason
for support to ask engineering who else lost access. It's also a reason
for the founders to change how they evaluate support.

## Running the example

With RBel installed, run `rbel company.rbel.md` to print the ledger.
The company file can live on its own because the host supplies both
`~cwp` and `~cwr`.

With Nix and flakes enabled, this command builds RBel and runs the
company from the repository root.

```sh
RBEL_BUILD_MODE=no-pgo nix develop -c ./coworkers/bin/rbel company.rbel.md
```

The same command without `company.rbel.md` opens an interactive session.
At the `rbel example>` prompt, `(load "company.rbel.md")` also checks
each result marked with `=>`. A successful load returns `nil`.
