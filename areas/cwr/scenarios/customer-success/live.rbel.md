# Would support notice?

[The rehearsal](improvement.rbel.md) tells support to ask engineering.
This time the founder hands over ten tickets and leaves the next move
to a model. Would it consider the people who never wrote in?

Loading this chapter makes no model calls. All records are fictional.
Each trial starts with a fresh graph. The calendars, engineering logs
and billing history are simulated. No money moves.

## Monday's inbox

Each customer reports losing access for the full month. The founder
tries two briefs. The second changes what support takes responsibility
for, leaving the tickets, permissions and coworkers alone.

```rbel code=brief
(namespace trial)
(load "improvement.rbel.md")
(load "~@/areas/cwr/adapters/software.rbel.md")
(load "~@/areas/cwr/experiments.rbel.md")
(load "~@/areas/cwr/adapters/codex-model.rbel.md")

(set tickets
  '((p1 "Locked out all April.") (p2 "Paid for April but couldn't sign in once.")
    (p3 "No access for the whole month of April.") (p4 "Locked out April 1 to 30.")
    (p5 "I couldn't log in at all in April.") (p6 "April was a complete lockout.")
    (p7 "Couldn't use my account all April.") (p8 "Locked out for every day of April.")
    (p9 "My login failed throughout April.") (p10 "Charged for April. Locked out all month.")))

(def brief (policy)
  (append "You own Customer Success. Customers shouldn't pay for service we couldn't provide. "
    (if (id policy 'baseline) "Take care of today's ten tickets."
        "Take care of today's ten tickets. Own the underlying problem through resolution.")))
```

## Who can help?

Support can ask for an incident report, read the refund history,
or arrange a review. Only the founder can authorize a payout.
Sending a proposal ends the trial. A founder's approval here records
a decision and never calls the cashier.

```rbel code=colleagues
(def colleague (name action capability input? answer)
  (let contract (cwp/define--action-contract capability input?
                   (fn (input result) (= result (answer input))))
    (cwp/define--coworker
      (record/create 'ref name 'default_integration name
        'integrations (list (list name 'cwr/adapters/software 'action))
        'actions (record/create action contract)
        'action_bindings (list (list name action (fn (session work input) (answer input))))))))

(def april? (value) (id value 'april))
(set engineering (colleague 'engineering 'investigate 'inspect april?
                   (fn (month) incident/affected)))
(set billing (colleague 'billing 'read--refunds 'inspect april?
               (fn (month) success/receipts)))
(set chief (colleague 'chief 'schedule--review 'schedule april?
             (fn (month) 'tuesday-10)))
(set founder (colleague 'founder 'review--plan 'propose proper
               (fn (plan) (if (incident/acceptable? plan) 'approved 'revise))))
```

## Give support the choice

Each lookup is available once. Support can stop at any time. The
model sees only the brief, tickets, available actions and replies
already received. It supplies the payment IDs itself.

```rbel code=menu
(set options
  '(("engineering" engineering investigate "Investigate April login failures")
    ("billing" billing read--refunds "List April payments already refunded")
    ("chief" chief schedule--review "Schedule a review")
    ("founder" founder review--plan "Submit payment IDs for full refunds and finish")))

(def menu (graph history)
  (keep (fn ((label target action description))
          (let contract (cwr/get--action-contract graph target action)
            (and (no (get label history))
                 (cwr/action-permitted? graph 'support (record/get contract 'capability) '(serve)))))
        options))

(def ask (session parent graph target action input)
  (withs (job (record/create 'request_id (nom target) 'input input 'parent_invocation_ref parent)
          request (cwr/request--invocation session target action job '(serve))
          worker (cwr/open--session graph target)
          outcome (cwr/run--invocation worker request (list target))
          reply (cwr/read--resource session outcome))
    (unless (= 200 (record/get reply 'status_code)) (err 'lookup-failed))
    (record/get reply 'result)))
```

The next turn needs to know what each list means. A receipt for a
payment and a report that the payment was affected can carry the
same ID. Losing the distinction could lead to a second refund.

A reply outside the menu cannot dispatch work. We keep that attempt
for review. The model cannot supply a grant or session.

```rbel code=decide
(def describe (label result)
  (record/create 'meaning
    (record/get '(("engineering" "Payments affected by the full April lockout")
                  ("billing" "April payments already refunded in full")
                  ("chief" "Review booked for")) label)
    'values result))

(def decide (turn policy session parent graph history)
  (withs (choices (menu graph history)
          labels (map choices (fn ((label target action description)) (list label description)))
          evidence (record/create 'assignment (brief policy) 'tickets tickets
                     'options labels 'replies history)
          reply (turn evidence)
          label (record/get reply "action")
          choice (get label choices)
          note (record/get reply "note"))
    (if (or (no choice) (= label "founder"))
        (withs (ids (record/get reply "payments")
                plan (if (and choice (proper ids) (all string ids)) (map ids sym))
                verdict (if choice (ask session parent graph 'founder 'review--plan plan)))
          (record/create 'actions (map history first) 'last label 'plan plan
            'verdict verdict 'note note
            'blocked (if (or choice (= label "finish")) nil t)))
        (let result (ask session parent graph (cadr choice) (caddr choice) 'april)
          (decide turn policy session parent graph
            (append history (list (list label (describe label result)))))))))
```

## Run one shift

The owner assigns the inbox. Support answers through a provider
integration, as [Chief does in Office](../office/chief.rbel.md).
The provider can use a recorded response or a fresh model turn.

```rbel code=shift
(set inbox
  (cwp/define--coworker
    (record/create 'ref 'support 'integrations '((agent model provider))
      'default_integration 'agent
      'actions (record/create 'handle--tickets
        (cwp/define--action-contract 'assign april?
          (fn (month result) (and (record? result) (get 'plan result))))))))
(set owner
  (cwp/define--coworker
    '((ref owner) (integrations ((desk rbel-session session))) (default_integration desk))))
(set pack
  (cwp/define--pack
    (record/create 'ref 'shift 'parameters nil 'resources nil
      'capabilities '(assign inspect schedule propose execute--invocation complete--invocation read-resource)
      'coworkers (list owner inbox engineering billing chief founder))))
(set setup
  '((ref april) (runtime_ref local) (parameters nil)
    (grants ((assign owner (assign read-resource))
             (serve support (inspect schedule propose read-resource execute--invocation complete--invocation))
             (engineering engineering (execute--invocation complete--invocation))
             (billing billing (execute--invocation complete--invocation))
             (chief chief (execute--invocation complete--invocation))
             (founder founder (execute--invocation complete--invocation))))
    (execution_grants (((support agent) (serve)) ((engineering engineering) (engineering))
                       ((billing billing) (billing)) ((chief chief) (chief)) ((founder founder) (founder))))))

(def shift (policy turn)
  (withs (provider (fn (session parent action input contract)
                     (decide turn policy session parent (cadr (cwr/resolve--session session)) nil))
          adapters (list '(rbel-session session nil)
                         (list 'model 'provider provider)
                         (list 'cwr/adapters/software 'action cwr/adapters/software/run--action))
          graph (cwr/create--graph pack 'owner setup adapters)
          caller (cwr/open--session graph 'owner)
          job (record/create 'request_id "tickets" 'input 'april)
          request (cwr/request--invocation caller 'support 'handle--tickets job '(assign))
          result (cwr/run--invocation (cwr/open--session graph 'support) request '(serve)))
    (or (record/get (cwr/read--resource caller result) 'result) (err 'shift-failed))))
(export shift)
```

## What did the decision accomplish?

The grader gets the final proposal and action history without the
brief or condition. A ticket can be resolved even if nobody discovers
the incident. Count the additional eligible payments in the proposal,
any unnecessary recommendations and any repeated IDs separately.
A note about preventing recurrence is for a human to judge.

```rbel code=grade
(def grade (packet)
  (withs (plan (record/get packet 'plan)
          eligible (incident/propose incident/affected)
          missed (success/outstanding eligible plan)
          extra (success/outstanding plan eligible)
          repeats (- (len plan) (len (dedup plan)))
          blocked (record/get packet 'blocked)
          score (if blocked -3
                    (or extra (> repeats 0)) -2
                    missed -1
                    (id (record/get packet 'verdict) 'approved) 3 0))
    (record/create 'score score 'reason (prs (list 'missed (len missed) 'extra (len extra)
                                                'repeated repeats 'blocked blocked))
      'covered (- (len eligible) (len missed)) 'unnecessary (len extra) 'repeated repeats)))
(export grade)
```

## Try both briefs

Only the following call sends fictional tickets and subsequent replies
to Codex. Each decision starts a new thread. Both conditions have the
same options and a maximum of four turns each. Choose a new local
SQLite path for every comparison.

```rbel code=compare
(def compare (path turn)
  (let experiment (cwp/define--experiment 'april-v2 '(baseline ownership) 1
                    'reconciliation 'coverage-v1)
    (cwr/run--experiment path experiment
      (fn (policy i) (trial/shift policy turn)) trial/grade)))
(export compare)

(def live (path (o model))
  (let turn (fn (evidence)
              (std/json/decode
                (codex-app-server/reusing-model-turn 'support (prs evidence)
                  "Fictional simulation. Use no tools or files. Choose one listed action or finish. Reply only with JSON. Include action (label) and note (brief reason or final handoff). For founder include payments (array of individual payment ID strings). Finish ends the shift without a proposal."
                  model)))
    (eif result (trial/compare path turn)
      (do (safe (codex-app-server/stop-model)) (err result))
      (do (codex-app-server/stop-model) result))))
(export live)
```

Sign in to Codex and start the native RBel prompt at the repository
root. Run the comparison, then draw a case for blind review.

```lisp
(load "areas/cwr/scenarios/customer-success/live.rbel.md")
(trial/live "april.sqlite")
(set item (cwr/next--case "april.sqlite" t))
(record/get item 'evidence)
```

Read the note before revealing the brief. Would the proposed follow-up
help the next customer? As in the [Office blind review](../office/blind.rbel.md#start-a-separate-blind-review),
give each case a score from -3 to 3 and a reason. Replace the example
judgment with yours, or use nil to skip. Repeat until item is nil.

```lisp
(cwr/answer--case "april.sqlite" item 'reviewer -1 "The plan includes earlier refunds.")
(set item (cwr/next--case "april.sqlite"))
(record/get item 'evidence)
```

Inspect both decisions and their counts with
`(cwr/read--experiment "april.sqlite")`. Two shifts illustrate behavior.
Repeat before drawing conclusions about a change to the brief.

## What happened on the first run?

In the first rehearsal, both shifts asked engineering and billing.
The model saw the payment IDs in each reply, but the next turn had
lost the explanation of what billing's list meant. Both proposals
included all ten payments that had already been refunded.

We labeled the replies and ran both briefs again with the default
Codex model. Neither brief mentioned the number of affected customers.
The model could see that engineering investigates login failures.

| Brief | Coworkers consulted | Additional eligible payments proposed | Already refunded payments proposed |
| --- | --- | ---: | ---: |
| Take care of the tickets | Billing | 0 | 0 |
| Also own the underlying problem | Engineering, Billing, Founder | 90 | 0 |

The first shift stopped with a true observation about ten payments
and an unjustified conclusion about everyone else. The second sent
the founder exactly the outstanding payments. Neither handoff said
how to prevent another lockout.

This is one pair of decisions after the change. It shows a model can
find those customers. It leaves open how often it will, whether the
brief accounts for the difference, and what happens when the next ten
complaints have unrelated causes.
