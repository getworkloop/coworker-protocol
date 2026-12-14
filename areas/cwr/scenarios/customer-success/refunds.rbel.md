# Customer Success

[One customer](../../../../company.rbel.md) got a refund for a month
they couldn't use. By Friday, ten people had written in about the same
lockout. Billing has a receipt for every one of them.

Would you close the incident?

## What billing knows

Each customer made one payment for the month. We can use its number to
match a receipt to an account. A refund returns that payment in full.
All the records in this exercise live in memory.

```rbel code=receipts
(namespace success)
(load "~cwp")
(set receipts '(p1 p2 p3 p4 p5 p6 p7 p8 p9 p10))
(export receipts)

(def outstanding (payments paid)
  (keep (fn (payment) (no (mem payment paid))) (dedup payments)))
(export outstanding)
```

```rbel example=already-paid
(outstanding '(p10 p11 p11 p12) receipts)
=> (p11 p12)
```

## Who can do what?

Support can recommend a list of payments. Billing only accepts
instructions from someone with the authority to refund them. The
company that uses this pack decides who gets that authority.

```rbel code=support
(def payments? (xs)
  (and (proper xs) (no (dups xs)) (all (fn (n) (and n (symbol n))) xs)))

(set review
  (cwp/define--action-contract 'investigate
    (fn (input) (id input 'lockout))
    (fn (input plan) (payments? plan))))

(set support
  (cwp/define--coworker
    (record/create 'ref 'support
      'integrations '((desk rbel-session session))
      'default_integration 'desk
      'actions (record/create 'review--incident review))))
```

A second request may arrive while the first receipt is on its way.
Billing keeps its own ledger for each new pack and returns the IDs
it actually refunded on this call.

```rbel code=billing
(def cashier (paid)
  (fn (session work payments)
    (let fresh (outstanding payments paid)
      (set paid (append fresh paid))
      fresh)))

(def billing (handler)
  (let refund (cwp/define--action-contract 'refund payments?
                (fn (payments result)
                  (and (payments? result) (no (outstanding result payments)))))
    (cwp/define--coworker
      (record/create 'ref 'billing
        'integrations '((payments cwr/adapters/software action))
        'default_integration 'payments
        'actions (record/create 'refund--payments refund)
        'action_bindings (list (list 'payments 'refund--payments handler))))))
```

```rbel example=overlap
(let pay (cashier receipts)
  (list (pay nil nil '(p10 p11)) (pay nil nil '(p11 p12))))
=> ((p11) (p12))
```

## A team another company can use

The pack leaves the founder and the source of incident reports up to
the caller. [Who else lost access?](improvement.rbel.md) is the first
question support will need to answer.

```rbel code=pack
(def create--pack ()
  (cwp/define--pack
    (record/create 'ref 'customer-success 'parameters nil 'resources nil
      'capabilities '(investigate refund read-resource execute--invocation complete--invocation)
      'coworkers (list support (billing (cashier receipts))))))
(export create--pack)
```

```rbel example=team
(map (record/get (create--pack) 'coworkers) (fn (actor) (record/get actor 'ref)))
=> (support billing)
```
