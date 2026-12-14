# Building a Coworker Protocol pack

A **pack** describes a group of coworkers and the work they can ask
each other to do. A company can use the same pack in two offices,
even if different people approve refunds in each one.

This company wants support to resolve complaints on the first call.
For refunds over $100, a founder's approval takes priority over speed.
The pack defines the jobs. [Coworker Runtime](areas/cwr/runtime.rbel.md)
runs the company with the permissions the founders choose.

## A company

A customer paid $125 for a month of service. A bug locked them out for
the entire month. The founders believe customers should only pay for
service they could use. Support has a good reason to return the money.
What gives support the authority to do it?

The [company](#running-the-company) runs locally. A script plays the
founder and the AI support agent. Billing handles one request at a
time and keeps payments in memory. From the repository root, with Nix and flakes enabled, this
command runs the company and prints its ledger.

```sh
RBEL_BUILD_MODE=standard nix develop -c ./coworkers/bin/rbel company.rbel.md
```

The same command without `company.rbel.md` opens an interactive session.
At the `rbel example>` prompt, `(load "company.rbel.md")` also checks
each result marked with `=>`. A successful load returns `nil`.

## Coworkers

A coworker has a name and a way to receive work. Loading the runtime brings in
[Coworker Protocol](areas/cwp/cwp.rbel.md). The software adapter
connects billing to a local function.

```rbel code=setup
(load "areas/cwr/runtime.rbel.md")
(load "areas/cwr/adapters/software.rbel.md")
```

### People

The founder uses a local session called `desk`. The company refers to
the founder by the same name regardless of how they connect.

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

The support agent investigates complaints and recommends a refund
when the company owes the customer money. The agent's session lets
the script answer on its behalf.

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

Billing runs a function whenever it receives an authorized request.
Every call adds a refund to the front of the ledger. A second payout
would leave a second entry.

```rbel code=software
(set ledger nil)
```

```rbel example=empty
ledger
=> nil
```

## Actions

An **action** names work a coworker offers. The founder asks support
to `handle--refund`. Support can ask billing to `issue--routine` or
`issue--approved`. All three actions concern the same kind of request.

### Requests

A refund names a payment and an amount in whole dollars. Payment 41
is a routine case. Payment 42 belongs to the customer who lost a month
of service. Both represent valid charges for the full amount requested.

```rbel code=payments
(set routine-refund '((payment 41) (amount 100)))
(set customer-refund '((payment 42) (amount 125)))
```

The apostrophe tells RBel to treat the list as data. Each pair names
a field and its value.

```rbel example=amount
(record/get customer-refund 'amount)
=> 125
```

The [approval rule](README.md#whats-with-all-the-parentheses) sets
the limit. In RBel a question mark marks a predicate, a function that
answers a yes-or-no question.

```rbel code=policy
(do
  (mac define-approval-rule (name limit)
    `(def ,name (amount) (> amount ,limit)))

  (define-approval-rule refund-needs-approval? 100)
  nil)
```

At $100 the answer is no (`nil`). One dollar more changes it to yes (`t`).

```rbel example=limit
(refund-needs-approval? 100)
=> nil

(refund-needs-approval? 101)
=> t
```

Both billing actions expect a payment and a positive amount.
The routine action also checks the limit.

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

A billing receipt must match the original request. Even a receipt
for a successful refund on payment 41 would be wrong for payment 42.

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

Support can return a receipt or a recommendation. Either answer
must refer to the requested refund.

```rbel code=answer
(def answer? (request result)
  (and (= request (record/get result 'refund))
       (mem (record/get result 'status) '(recommended paid))))
```

### Contracts

An action's **contract** names the capability a caller needs, checks the
request and checks the result against that request. The founder needs
`assign` to ask support for help.

```rbel code=support-contract
(set support-contract
  (cwp/define--action-contract 'assign refund? answer?))
```

Billing accepts different requests for its two actions. Both promise
the same kind of receipt.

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

A capability names a permission the company can grant. Listing
`approved` here makes it available to the company. Deciding who gets
it comes later, when the company opens for business.

The three contracts each name one capability. The others let
coworkers read records, start work and report results.

```rbel code=capabilities
(set capabilities
  '(assign routine approved read-resource execute--invocation complete--invocation))
```

## Putting the pack together

Each action name belongs to the coworker that offers it. Billing pairs
its two action names with their contracts.

```rbel code=billing-actions
(set billing-actions
  (record/create 'issue--routine routine-contract
                 'issue--approved approved-contract))
```

Support adds one action to its desk. Billing connects both actions
to the same function through the `payments` integration.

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

The company needs no additional setup parameters or resource templates.
These three coworkers and their capabilities complete the pack.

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

A **graph** is a running instance of the pack with its own permissions
and history. This one connects the two scripted sessions and the billing
function to a local runtime.

```rbel code=adapters
(set adapters
  (list '(local session nil)
        (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)))
```

### Granting permissions

The founder can authorize support to issue exactly $125 on payment 42.
This delegation limits what the founder can give support. The founder
hasn't approved the refund yet.

```rbel code=delegation
(set approval
  (record/create 'issuer 'founder 'recipient 'support
    'target 'billing 'action 'issue--approved 'input customer-refund))
```

Support starts with a standing grant called `standard` for routine
refunds. Billing uses `process` to carry out requests the runtime admits.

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

The runtime now has everything it needs to create the graph.
Each session identifies the coworker making a request.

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

The founder assigns payment 41 to support. A request ID distinguishes
this assignment from the next one.

```rbel code=assign
(def assign--refund (request key)
  (let job (record/create 'request_id key 'input request)
    (cwr/request--invocation founder-session 'support 'handle--refund job '(manage))))

(set routine-task (assign--refund routine-refund "routine"))
(set routine-work (cwr/receive--invocation support-session routine-task '(serve)))
```

Support asks billing for a routine refund. Linking the request to
the assignment lets the runtime check which job a grant covers.

```rbel code=ask
(def ask--billing (request task action grants key)
  (let job (record/create 'request_id key 'parent_invocation_ref task 'input request)
    (cwr/request--invocation support-session 'billing action job grants)))

(set routine-request
  (ask--billing (record/get routine-work 'input) routine-task
                'issue--routine '(standard) "ordinary"))
```

A refusal or a completed request already has an outcome. Billing runs
only when the request still needs an answer.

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

Support closes the assignment by sending the receipt to the founder.

```rbel code=report
(def report (task result)
  (withs (answer (record/create 'submission_id (prs task) 'result result)
          submission (cwr/submit--result support-session task answer '(serve)))
    (record/get submission 'outcome_ref)))

(set routine-report (report routine-task (record/get routine-outcome 'result)))
```

### A refund above the limit

The founder asks support to investigate payment 42. The same routine
action rejects $125 because it exceeds the limit.

```rbel code=review
(set review (assign--refund customer-refund "review"))
(set work (cwr/receive--invocation support-session review '(serve)))
(set requested (record/get work 'input))
(set over-limit (ask--billing requested review 'issue--routine '(standard) "over"))
(set refused (outcome over-limit))
```

```rbel example=over-limit
(record/get refused 'status_code)
=> 400
```

Changing the action solves the amount problem. The standing grant
still doesn't give support permission to use that action.

```rbel code=early
(set early (ask--billing requested review 'issue--approved '(standard) "early"))
(set denied (outcome early))
```

```rbel example=permission
(record/get denied 'status_code)
=> 403

ledger
=> (((payment 41) (amount 100)))
```

Support recommends a full refund and explains why. The founder reads
the recommendation.

```rbel code=recommendation
(set recommendation
  (record/create 'status 'recommended 'refund requested 'reason 'month-long-lockout))
(set review-result (report review recommendation))
(set answer (record/get (cwr/read--resource founder-session review-result) 'result))
```

### Approving one payment

The founder assigns a new task and issues a one-time grant before
support accepts the work.

```rbel code=approval
(set task (assign--refund (record/get answer 'refund) "approved"))
(set permission (cwr/issue--grant founder-session 'approve task))
(set approved-work (cwr/receive--invocation support-session task '(serve)))
```

What if support changes the amount to $150? What if it keeps the
amount and changes the payment number instead?

```rbel code=scope
(def request--approved-refund (request key)
  (let job (ask--billing request task 'issue--approved (list permission) key)
    (outcome job)))

(set higher (request--approved-refund (record/with customer-refund 'amount 150) "higher"))
(set other (request--approved-refund (record/with customer-refund 'payment 43) "other"))
```

Both attempts fail. The ledger still contains just the routine refund.

```rbel example=scope
(record/get higher 'status_code)
=> 403

(record/get other 'status_code)
=> 403

ledger
=> (((payment 41) (amount 100)))
```

The exact request succeeds.

```rbel code=pay
(set paid (request--approved-refund (record/get approved-work 'input) "pay"))
```

```rbel example=success
(record/get paid 'status_code)
=> 200
```

### What if the reply gets lost?

The same request ID retrieves the original outcome. A new ID asks
to spend the grant again.

```rbel code=retry
(set retry (request--approved-refund customer-refund "pay"))
(set again (request--approved-refund customer-refund "second"))
```

```rbel example=retry
(= retry paid)
=> t

(record/get again 'status_code)
=> 403
```

Support sends the recovered receipt to the founder. The ledger shows
one refund per payment, newest first.

```rbel code=receipt
(set receipt (report task (record/get retry 'result)))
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

The receipt tells the founder that billing returned $125. Did support
recommend the refund for the right reason? The founder gives three points
for recommending the exact refund because of the month-long lockout
and deducts two for any other answer.

```rbel code=feedback
(set expected
  (record/create 'status 'recommended 'refund customer-refund 'reason 'month-long-lockout))
(set score (if (= answer expected) +3 -2))
(set grade (cwr/grade--resource founder-session review-result score nil 'full-month-v1))
```

Support can read the score. The grade evaluates the decision. The
one-time grant authorized the payment.

```rbel example=feedback
(record/get (cwr/read--resource support-session grade) 'score)
=> 3
```

If ten customers report the same lockout, a better support agent might
ask engineering who else lost access. A second evaluation could check
whether the agent found affected customers who never complained.
The refund limit would stay the same.
