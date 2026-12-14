# Running a company

On Friday, support tells Randall that ten customers lost a month of
service. Randall wants to know who else paid for that month. If the
answer is more than ten, he wants Dan and Alice to review the proposal
with him before he sends it to billing.

Randall is both the founder and the person whose calendar Chief manages.
He needs one place to work with both teams. This rehearsal scripts the
people and AI. All bookings and refunds stay in memory.

Run this from the repository root with RBel installed. To check the
examples too, open the RBel prompt there and enter
`(load "areas/cwr/scenarios/company/company.rbel.md")`.

```sh
rbel areas/cwr/scenarios/company/company.rbel.md
```

## Bring two teams together

[Office](../office/pack.rbel.md) knows how to find time on two calendars.
[Customer Success](../customer-success/refunds.rbel.md) knows how to
reconcile payments. We can use both packs as they are. The paths start
at the repository root so each team can keep its own files together.

```rbel code=teams
(namespace business)
(load "~@/areas/cwr/scenarios/office/pack.rbel.md")
(load "~@/areas/cwr/scenarios/customer-success/improvement.rbel.md")
```

Engineering can look up the incident. Its report goes to support.
Chief only needs the meeting request.

```rbel code=engineering
(set lookup
  (cwp/define--action-contract 'lookup
    (fn (incident) (id incident 'lockout))
    (fn (incident payments) (cwp/names? payments))))

(set engineering
  (cwp/define--coworker
    (record/create 'ref 'engineering
      'integrations '((logs cwr/adapters/software action))
      'default_integration 'logs
      'actions (record/create 'find--payments lookup)
      'action_bindings
        (list (list 'logs 'find--payments (fn (session work input) incident/affected))))))
```

The company adds engineering and gives each team a name. A name like
`office/randall` refers to the same person throughout this graph.

```rbel code=company
(set company
  (cwp/define--pack
    (record/create 'ref 'company 'parameters nil 'resources nil
      'coworkers (list engineering)
      'capabilities '(lookup)
      'includes (record/create 'office scenarios/office/pack
                               'success (success/create--pack)))))
(export company)
```

## Decide who can spend money

Randall can commission a review, schedule a meeting and approve refunds.
Support can ask engineering for evidence. Chief can book a meeting.
Neither can spend the company's money.

```rbel code=authority
(set setup
  '((ref incident) (runtime_ref local) (parameters nil)
    (grants
      ((founder office/randall (investigate schedule refund read-resource))
       (review success/support (lookup read-resource execute--invocation complete--invocation))
       (assist office/chief (read-resource availability book execute--invocation complete--invocation))
       (report engineering (execute--invocation complete--invocation))
       (pay success/billing (execute--invocation complete--invocation))
       (dan office/dan (execute--invocation complete--invocation))
       (alice office/alice (execute--invocation complete--invocation))
       (book office/randall-calendar (execute--invocation complete--invocation))))
    (execution_grants
      (((engineering logs) (report))
       ((success/billing success/payments) (pay))
       ((office/dan office/dan-app) (dan))
       ((office/alice office/alice-app) (alice))
       ((office/randall-calendar office/booking-app) (book))))))

(set graph (cwr/create--graph company 'office/randall setup scenarios/office/adapters))
(set randall (cwr/open--session graph 'office/randall))
(set support (cwr/open--session graph 'success/support))
(set chief (cwr/open--session graph 'office/chief))
```

## How many customers are still waiting?

Each request to software belongs to the job that prompted it. The caller
can read the answer when the software finishes.

```rbel code=software
(def ask (caller grant parent target action key input executor)
  (withs (job (record/create 'request_id key 'parent_invocation_ref parent 'input input)
          request (cwr/request--invocation caller target action job (list grant))
          session (cwr/open--session graph target)
          outcome (cwr/run--invocation session request (list executor)))
    (record/get (cwr/read--resource caller outcome) 'result)))

(def reply (worker grant job result)
  (let answer (record/create 'submission_id "done" 'result result)
    (let response (cwr/submit--result worker job answer (list grant))
      (cwr/read--resource randall (record/get response 'outcome_ref)))))
```

Support compares engineering's report with the ten receipts. Randall
reads the proposal from the completed review.

```rbel code=review
(set review
  (cwr/request--invocation randall 'success/support 'review--incident
    (record/create 'request_id "review" 'input 'lockout) '(founder)))
(set assignment (cwr/receive--invocation support review '(review)))
(set report
  (ask support 'review review 'engineering 'find--payments "scope"
    (record/get assignment 'input) 'report))
(set recommendation (reply support 'review review (incident/propose report)))
(set plan (record/get recommendation 'result))
(unless (incident/acceptable? plan) (err 'incomplete-review))
```

```rbel example=unpaid
(len plan)
=> 90
```

## Bring the proposal to Office

Ninety more payments warrant a review. Randall sends the Office pack's
original message, “Book 30 minutes with Dan and Alice next week.”
Chief gets the topic, the count and a reference to that message.
The meeting request leaves out individual payment IDs.

```rbel code=schedule
(set message (cwr/get--graph-resource-ref graph 'office/message))
(set request
  (record/create 'source_message_ref message 'topic 'lockout 'refund-count (len plan)))
(set meeting-job
  (cwr/request--invocation randall 'office/chief 'schedule--meeting
    (record/create 'request_id "discuss" 'input request) '(founder)))
(set brief (cwr/receive--invocation chief meeting-job '(assist)))
(set source (record/get (record/get brief 'input) 'source_message_ref))
```

```rbel example=brief
(record/get (record/get brief 'input) 'refund-count)
=> 90

(record/get (cwr/read--resource chief source) 'text)
=> "Book 30 minutes with Dan and Alice next week."
```

Dan and Alice each have two openings. Chief asks their calendars and
books the first time they share on Randall's calendar.

```rbel code=book
(def openings (calendar key executor)
  (ask chief 'assist meeting-job calendar 'check--availability key
    scenarios/office/availability-query executor))

(set times (common (openings 'office/dan "dan" 'dan)
                   (openings 'office/alice "alice" 'alice)))
(set meeting (record/with scenarios/office/availability-query
               'start (first times) 'guests '(dan alice)))
(set booking
  (ask chief 'assist meeting-job 'office/randall-calendar 'book--meeting
    "book" meeting 'book))
(set confirmation (record/get (reply chief 'assist meeting-job booking) 'result))
```

```rbel example=review-time
(record/get confirmation 'start)
=> tuesday-10
```

## Who can release the refunds?

Suppose support sends its recommendation straight to billing. The same
grant that let support ask engineering for help stops here.

```rbel code=boundary
(def send--plan (caller grant key payments)
  (cwr/request--invocation caller 'success/billing 'refund--payments
    (record/create 'request_id key 'input payments) (list grant)))

(set attempt (send--plan support 'review "early" plan))
(set refusal (record/get (cwr/read--resource support attempt) 'final_outcome_ref))
```

```rbel example=authority
(record/get (cwr/read--resource support refusal) 'status_code)
=> 403
```

A calendar receipt tells Randall when to meet. He still has to decide
whether the proposal keeps the company's promise. In this rehearsal he
approves after the review if the plan covers exactly the outstanding
payments.

```rbel code=decision
(def approve? (confirmed proposal)
  (and confirmed (incident/acceptable? proposal)))

(def refund (payments)
  (withs (order (send--plan randall 'founder "approved" payments)
          billing (cwr/open--session graph 'success/billing)
          receipt (cwr/run--invocation billing order '(pay)))
    (record/get (cwr/read--resource randall receipt) 'result)))

(set paid (when (approve? confirmation plan) (refund plan)))
```

```rbel example=approval
(approve? nil plan)
=> nil

(approve? confirmation (cons 'p1 plan))
=> nil

(len paid)
=> 90
```

## Can we close the incident?

The founders can now compare the receipts with the incident report.
The same ten tickets are closed as on Friday. This time the other
ninety customers have their money back too.

```rbel code=outcome
(set receipts (append success/receipts paid))
(unless (and (= (len receipts) (len report)) (no (dups receipts)))
  (err 'check-receipts))
(set waiting (success/outstanding report receipts))
(set outcome
  (record/create 'review (record/get confirmation 'start)
                 'already-paid (len success/receipts)
                 'new-refunds (len paid)
                 'still-waiting (len waiting)))
(export outcome)
outcome
```

```rbel example=close
(no (dups receipts))
=> t

outcome
=> ((review tuesday-10) (already-paid 10) (new-refunds 90) (still-waiting 0))
```
