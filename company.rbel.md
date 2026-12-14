# Who can refund $125?

A bug locked a customer out for a month. The founders want to return
the money for any service the company couldn't deliver. Support can
refund up to $100 independently. Above that, a founder must approve the
specific payment and amount.

This [README example](README.md#coworker-protocol-framework-cwp) runs with
scripted decisions for the founder and the AI support agent. Billing is
a local function. No model or payment service is involved.

```sh
RBEL_BUILD_MODE=standard nix develop -c ./coworkers/bin/rbel company.rbel.md
```

## The policy

The [approval rule](README.md#whats-with-all-the-parentheses) answers one
question about an amount in whole dollars. A separate decision determines
whether the customer deserves a refund.

```rbel code=policy
(load "areas/cwr/runtime.rbel.md")
(load "areas/cwr/adapters/software.rbel.md")

(do
  (mac define-approval-rule (name limit)
    `(def ,name (amount) (> amount ,limit)))
  (define-approval-rule refund-needs-approval? 100)
  nil)

(def check (name actual expected)
  (if (= actual expected) name (err (list name actual expected))))

(check 'approval-starts-above-100
  (list (refund-needs-approval? 100) (refund-needs-approval? 101))
  '(nil t))
```

## The coworkers

The founder asks support to handle a refund. Support can recommend
approval or return a receipt. Each works in a separate session.

```rbel code=team
(def refund? (request)
  (and (record? request) (record/get request 'payment)
       (> (record/get request 'amount) 0)))

(set founder
  (cwp/define--coworker
    '((ref founder) (integrations ((desk local session)))
      (default_integration desk))))

(set support
  (cwp/define--coworker
    (record/create 'ref 'support
      'integrations '((agent local session)) 'default_integration 'agent
      'actions (record/create 'handle--refund
        (cwp/define--action-contract 'assign refund?
          (fn (request result)
            (and (= request (record/get result 'refund))
                 (mem (record/get result 'status) '(recommended paid)))))))))
```

Billing offers two actions. The routine action checks the amount even
if support picks the wrong action. Both actions use the same handler.
The ledger counts every call that reaches it, including any accidental
duplicate. This example assumes valid charges and full refunds.

```rbel code=billing
(set ledger nil)
(def pay (session invocation request)
  (set ledger (cons request ledger))
  (record/create 'status 'paid 'refund request))
(def receipt? (request result)
  (= result (record/create 'status 'paid 'refund request)))
(def routine? (request)
  (and (refund? request) (no (refund-needs-approval? (record/get request 'amount)))))

(set billing
  (cwp/define--coworker
    (record/create 'ref 'billing
      'integrations '((payments cwr/adapters/software action))
      'default_integration 'payments
      'actions (record/create
        'issue--routine (cwp/define--action-contract 'routine routine? receipt?)
        'issue--approved (cwp/define--action-contract 'approved refund? receipt?))
      'action_bindings (list (list 'payments 'issue--routine pay)
                             (list 'payments 'issue--approved pay)))))

(set company
  (cwp/define--pack
    (record/create 'ref 'company 'parameters nil 'resources nil
      'capabilities '(assign routine approved read-resource execute--invocation complete--invocation)
      'coworkers (list founder support billing))))
```

## Who can authorize this payment?

The pack defines the jobs. The graph gives this company its own
permissions and history. Support has a standing grant for routine
refunds. Only the founder can issue the special grant for payment 42.
The delegation below limits what the founder may approve. It takes
another step to give support that permission.

```rbel code=permissions
(set claim '((payment 42) (amount 125)))
(set setup
  (record/create 'ref 'refunds 'runtime_ref 'local 'parameters nil
    'grants '((manage founder (assign read-resource))
              (serve support (read-resource execute--invocation complete--invocation))
              (standard support (routine))
              (process billing (execute--invocation complete--invocation)))
    'execution_grants '(((billing payments) (process)))
    'delegations (record/create 'approve
      (record/create 'issuer 'founder 'recipient 'support
        'target 'billing 'action 'issue--approved 'input claim))))

(set graph (cwr/create--graph company 'founder setup
  (list '(local session nil)
        (list 'cwr/adapters/software 'action cwr/adapters/software/run--action))))
(set owner (cwr/open--session graph 'founder))
(set agent (cwr/open--session graph 'support))
(set cashier (cwr/open--session graph 'billing))
```

## Follow a request

The founder assigns a task. Support links each billing request to that
task. A denied request already has a final outcome. Only an admitted
request runs the handler. Support reports the result to the founder.

```rbel code=requests
(def assign (key request)
  (cwr/request--invocation owner 'support 'handle--refund
    (record/create 'request_id key 'input request) '(manage)))

(def request--refund (task action request grants key)
  (withs (ref (cwr/request--invocation agent 'billing action
                (record/create 'request_id key 'parent_invocation_ref task
                               'input request) grants)
          outcome (or (record/get (cwr/read--resource agent ref) 'final_outcome_ref)
                      (cwr/run--invocation cashier ref '(process))))
    (cwr/read--resource agent outcome)))

(def report (task result)
  (record/get (cwr/submit--result agent task
    (record/create 'submission_id (prs task) 'result result) '(serve)) 'outcome_ref))
```

A separate $100 payment goes through without a founder’s approval.

```rbel code=routine
(set small '((payment 41) (amount 100)))
(set first-task (assign "routine" small))
(set first-work (cwr/receive--invocation agent first-task '(serve)))
(set first-outcome (request--refund first-task 'issue--routine
  (record/get first-work 'input) '(standard) "ordinary"))
(set first-report (report first-task (record/get first-outcome 'result)))
(check 'support-refunds-100 (list (record/get first-outcome 'status_code) ledger)
  (list 200 (list small)))
```

For $125, support tries both actions before approval. The routine contract rejects
the amount (400). The approved action accepts the amount but rejects
support's standing grant (403). Neither reaches billing.

```rbel code=before
(set review (assign "review" claim))
(set work (cwr/receive--invocation agent review '(serve)))
(set requested (record/get work 'input))
(set wrong-action (request--refund review 'issue--routine requested '(standard) "over"))
(set early (request--refund review 'issue--approved requested '(standard) "early"))
(check 'no-payment-before-approval
  (list (record/get wrong-action 'status_code) (record/get early 'status_code) ledger)
  (list 400 403 (list small)))
```

## Feedback and authority

Support recommends a full refund because the outage lasted the entire
month. The founder grades the recommendation against the original claim.
Support can read that grade. A positive grade gives support no new
authority.

```rbel code=feedback
(set recommendation (report review
  (record/create 'status 'recommended 'refund requested 'reason 'month-long-lockout)))
(set answer (record/get (cwr/read--resource owner recommendation) 'result))
(set grade (cwr/grade--resource owner recommendation
  (if (= answer (record/create 'status 'recommended 'refund claim
                               'reason 'month-long-lockout)) +3 -2)
  nil 'full-month-v1))
(check 'support-sees-founder-feedback
  (record/get (cwr/read--resource agent grade) 'score) 3)
```

The founder approves by issuing a grant for a new task while it's
pending. Even with that grant, changing the payment or amount fails.

```rbel code=approval
(set task (assign "approved" (record/get answer 'refund)))
(set permission (cwr/issue--grant owner 'approve task))
(set approved-work (cwr/receive--invocation agent task '(serve)))
(def attempt (request key)
  (request--refund task 'issue--approved request (list permission) key))

(set higher (attempt (record/with claim 'amount 150) "higher"))
(set other (attempt (record/with claim 'payment 43) "other"))
(check 'only-the-approved-payment-and-amount
  (list (record/get higher 'status_code) (record/get other 'status_code) ledger)
  (list 403 403 (list small)))
```

## What if the reply gets lost?

A retry with the same request ID recovers the first result. A new ID
asks to spend the grant again. The final check counts actual payments
and verifies the receipt the founder sees.

```rbel code=receipt
(set paid (attempt (record/get approved-work 'input) "pay"))
(set retry (attempt claim "pay"))
(set again (attempt claim "second"))
(set receipt (report task (record/get paid 'result)))
(check 'one-refund-even-after-retry
  (list (record/get paid 'status_code) (= retry paid)
        (record/get again 'status_code) ledger
        (record/get (cwr/read--resource owner receipt) 'result))
  (list 200 t 403 (list claim small) (record/create 'status 'paid 'refund claim)))
```

The ledger contains two entries, one per payment. A real billing service
also needs its own protection against duplicate payouts if it crashes
after moving money and before saving a receipt.
