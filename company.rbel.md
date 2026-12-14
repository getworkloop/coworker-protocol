# Customer refunds

A bug locked a customer out for a month. The founders want to refund
the full $125 because the customer got no service. Support normally
handles refunds on its own. When speed and approval conflict, approval
comes first. Only a founder can authorize a refund over $100.

The [company](README.md#coworker-protocol-framework-cwp) runs locally.
A script plays the founder and the AI support agent. Billing records
each payment in memory. The company handles one request at a time.

From the repository root, this command runs the company and prints
the ledger. It requires Nix with flakes enabled.

```sh
RBEL_BUILD_MODE=standard nix develop -c ./coworkers/bin/rbel company.rbel.md
```

To check the expected results marked with `=>`, the same command
without `company.rbel.md` opens an interactive session. At the
`rbel example>` prompt, `(load "company.rbel.md")` checks the examples
as it runs the company. A successful load returns `nil`.

## When does support need approval?

The [rule from the FAQ](README.md#whats-with-all-the-parentheses)
compares the refund in whole dollars with the founders' limit.

```rbel code=policy
(do
  (load "areas/cwr/runtime.rbel.md")
  (load "areas/cwr/adapters/software.rbel.md")

  (mac define-approval-rule (name limit)
    `(def ,name (amount) (> amount ,limit)))

  (define-approval-rule refund-needs-approval? 100)
  nil)
```

At $100 support can decide. One dollar more requires approval.
In RBel, `nil` means no and `t` means yes.

```rbel example=limit
(refund-needs-approval? 100)
=> nil

(refund-needs-approval? 101)
=> t
```

## What does billing need?

Each request names the original payment and the amount to return.
The two payments here represent valid charges for full months of service.

```rbel code=payments
(set routine-refund '((payment 41) (amount 100)))
(set customer-refund '((payment 42) (amount 125)))
```

The apostrophe tells RBel to treat the list as data. Billing reads a
field by name.

```rbel example=amount
(record/get customer-refund 'amount)
=> 125
```

Both requests describe refunds. Only one qualifies for routine handling.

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

Billing adds each refund to the front of a ledger and returns a receipt.
Every call adds an entry, so a duplicate payout would show up twice.

```rbel code=payment
(set ledger nil)

(def issue--refund (session invocation request)
  (set ledger (cons request ledger))
  (record/create 'status 'paid 'refund request))

(def receipt? (request result)
  (= result (record/create 'status 'paid 'refund request)))
```

## The coworkers

Billing offers two actions. Each contract names the permission it
requires, the requests it accepts and the receipt it promises.

```rbel code=contracts
(set routine-contract
  (cwp/define--action-contract 'routine routine? receipt?))
(set approved-contract
  (cwp/define--action-contract 'approved refund? receipt?))
```

Both actions call the same payment function. The software adapter
connects that function to the runtime.

```rbel code=billing
(set billing-actions
  (record/create 'issue--routine routine-contract
                 'issue--approved approved-contract))

(set billing
  (cwp/define--coworker
    (record/create 'ref 'billing
      'integrations '((payments cwr/adapters/software action))
      'default_integration 'payments
      'actions billing-actions
      'action_bindings (list (list 'payments 'issue--routine issue--refund)
                             (list 'payments 'issue--approved issue--refund)))))
```

Support can return a receipt or recommend a refund. Either way,
the answer must refer to the payment and amount the founder asked about.

```rbel code=answer
(def answer? (request result)
  (and (= request (record/get result 'refund))
       (mem (record/get result 'status) '(recommended paid))))

(set support-contract
  (cwp/define--action-contract 'assign refund? answer?))
```

The founder assigns the work. Support receives it through
`handle--refund`. Each has a separate session.

```rbel code=people
(set founder
  (cwp/define--coworker
    '((ref founder) (integrations ((desk local session)))
      (default_integration desk))))

(set support
  (cwp/define--coworker
    (record/create 'ref 'support
      'integrations '((agent local session)) 'default_integration 'agent
      'actions (record/create 'handle--refund support-contract))))
```

The pack brings the three coworkers together and lists the capabilities
the company can grant them.

```rbel code=company
(set company
  (cwp/define--pack
    (record/create 'ref 'company 'parameters nil 'resources nil
      'capabilities '(assign routine approved read-resource execute--invocation complete--invocation)
      'coworkers (list founder support billing))))
```

## Who can authorize this payment?

The founder can give support permission to issue the $125 refund
on payment 42. This delegation sets the limits of that choice.
The founder hasn't made it yet.

```rbel code=delegation
(set approval
  (record/create 'issuer 'founder 'recipient 'support
    'target 'billing 'action 'issue--approved 'input customer-refund))
```

Support starts with a standing grant for routine refunds. Billing
uses its own grant to process requests the runtime admits.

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

The runtime combines the pack and those permissions into a graph.
Each session identifies the coworker making a request.

```rbel code=sessions
(set adapters
  (list '(local session nil)
        (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)))
(set graph (cwr/create--graph company 'founder setup adapters))
(set founder-session (cwr/open--session graph 'founder))
(set support-session (cwr/open--session graph 'support))
(set billing-session (cwr/open--session graph 'billing))
```

## A routine refund

The founder assigns payment 41 to support. The request ID distinguishes
this assignment from the next one.

```rbel code=assign
(def assign--refund (request key)
  (let job (record/create 'request_id key 'input request)
    (cwr/request--invocation founder-session 'support 'handle--refund job '(manage))))

(set routine-task (assign--refund routine-refund "routine"))
(set routine-work (cwr/receive--invocation support-session routine-task '(serve)))
```

Support asks billing to issue the refund. Linking the request to its
parent task lets the runtime check which job the permission covers.

```rbel code=ask
(def ask--billing (request task action grants key)
  (let job (record/create 'request_id key 'parent_invocation_ref task 'input request)
    (cwr/request--invocation support-session 'billing action job grants)))

(set routine-request
  (ask--billing (record/get routine-work 'input) routine-task
                'issue--routine '(standard) "ordinary"))
```

A refusal or a completed request already has an outcome. Billing
only runs when the request still needs an answer.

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

Support closes the task by sending the receipt to the founder.

```rbel code=report
(def report (task result)
  (withs (answer (record/create 'submission_id (prs task) 'result result)
          submission (cwr/submit--result support-session task answer '(serve)))
    (record/get submission 'outcome_ref)))

(set routine-report (report routine-task (record/get routine-outcome 'result)))
```

## What stops a $125 refund?

The founder asks support to investigate payment 42. Support first
tries the routine action with the same standing grant.

```rbel code=review
(set review (assign--refund customer-refund "review"))
(set work (cwr/receive--invocation support-session review '(serve)))
(set requested (record/get work 'input))
(set over-limit (ask--billing requested review 'issue--routine '(standard) "over"))
(set refused (outcome over-limit))
```

The routine contract rejects the amount.

```rbel example=over-limit
(record/get refused 'status_code)
=> 400
```

The other action accepts $125. Support still lacks permission to use it.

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

## Feedback and authority

Support recommends a full refund because the customer lost the entire
month. The founder reads the recommendation.

```rbel code=recommendation
(set recommendation
  (record/create 'status 'recommended 'refund requested 'reason 'month-long-lockout))
(set review-result (report review recommendation))
(set answer (record/get (cwr/read--resource founder-session review-result) 'result))
```

The founder gives full credit for recommending the right refund for
the right reason. Support can read the score.

```rbel code=feedback
(set expected
  (record/create 'status 'recommended 'refund customer-refund 'reason 'month-long-lockout))
(set score (if (= answer expected) +3 -2))
(set grade (cwr/grade--resource founder-session review-result score nil 'full-month-v1))
```

```rbel example=feedback
(record/get (cwr/read--resource support-session grade) 'score)
=> 3
```

The grade tells support how it did. To authorize payment, the founder
assigns a new task and issues a one-time grant before support accepts it.

```rbel code=approval
(set task (assign--refund (record/get answer 'refund) "approved"))
(set permission (cwr/issue--grant founder-session 'approve task))
(set approved-work (cwr/receive--invocation support-session task '(serve)))
```

## What does the grant cover?

Support presents the grant with each request. First the amount changes,
then the payment number changes on the original request.

```rbel code=scope
(def request--approved-refund (request key)
  (let job (ask--billing request task 'issue--approved (list permission) key)
    (outcome job)))

(set higher (request--approved-refund (record/with customer-refund 'amount 150) "higher"))
(set other (request--approved-refund (record/with customer-refund 'payment 43) "other"))
```

Neither request reaches billing.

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

## What if the reply gets lost?

The same request ID retrieves the original outcome. A new ID asks
to spend the grant a second time.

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
if it crashes after moving money and before saving a receipt.
