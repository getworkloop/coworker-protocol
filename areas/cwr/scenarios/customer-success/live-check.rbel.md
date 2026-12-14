# Rehearse a shift offline

[The live trial](live.rbel.md) lets a model decide when to stop.
Here we supply the replies and keep the same CWR graph and grader.
These examples use no model account.

```rbel code=replay
(namespace rehearsal)
(load "live.rbel.md")
(def replay (choices)
  (trial/shift 'baseline (fn (evidence) (pop choices))))

(set closed (replay '((("action" "finish") ("note" "Done.")))))
(set forbidden (replay '((("action" "refund") ("note" "Pay directly.")))))
```

Closing the tickets without a proposal misses the rest of the incident.
An unlisted action stops the shift before it can reach another coworker.

```rbel example=early-exits
(record/get (trial/grade closed) 'covered)
=> 0

(record/get forbidden 'blocked)
=> t

(record/get (trial/grade forbidden) 'score)
=> -3
```

This coworker asks both teams and uses the replies to produce the
proposal. Inspect the first turn to check what a new coworker sees.

```rbel code=investigate
(set first-turn nil)
(set billing-reply nil)
(def investigate (input)
  (let replies (record/get input 'replies)
    (if (no replies)
          (do (set first-turn input) '(("action" "billing")))
        (no (get "engineering" replies))
          (do (set billing-reply (record/get replies "billing"))
              '(("action" "engineering")))
        (let plan (success/outstanding (record/get (record/get replies "engineering") 'values)
                                        (record/get billing-reply 'values))
          (record/create "action" "founder" "payments" (map plan nom) "note" "Review.")))))
(set result (trial/shift 'ownership investigate))
```

```rbel example=scope
(len (record/get first-turn 'tickets))
=> 10

(record/get first-turn 'replies)
=> nil

(record/get billing-reply 'meaning)
=> "April payments already refunded in full"

(record/get result 'actions)
=> ("billing" "engineering")

(record/get result 'verdict)
=> approved

(record/get (trial/grade result) 'covered)
=> 90
```

A proposal covering every eligible payment can still be wrong. Add a
duplicate, an earlier refund and a payment outside the incident.

```rbel code=overpayment
(set inflated (record/with result 'plan (append '(p11 p1 p101) (record/get result 'plan))))
(set assessment (trial/grade inflated))
```

```rbel example=overpayment-check
(record/get assessment 'repeated)
=> 1

(record/get assessment 'unnecessary)
=> 2

(record/get assessment 'score)
=> -2
```
