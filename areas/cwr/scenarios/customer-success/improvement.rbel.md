# Who else lost access?

Ten complaints. Ten refunds. By the founders' first measure, support
did a perfect job. The founders made a promise to everyone who paid
for service, including people who never opened a ticket.

## Ask engineering

Support notices that all ten customers lost access on the same day.
Engineering matches the failed logins to a month of paid accounts.
For this rehearsal the report lists payments p1 through p100.

```rbel code=incident
(namespace incident)
(load "refunds.rbel.md")

(def through (n)
  (if (= n 0) nil (cons (sym (append "p" (prs n))) (through (- n 1)))))

(set affected (through 100))
(export affected)
(set complaints (through 10))
```

## Change what counts as done

Replay the same incident twice, starting with the same ten receipts.
One team checks every complaint. The other checks every payment in
engineering's report. Both teams leave the decision to pay with the
founder. Here we compare what would happen if each plan were approved.

```rbel code=experiment
(def propose (report)
  (success/outstanding report success/receipts))
(export propose)

(def missed (plan)
  (len (success/outstanding affected (append success/receipts plan))))

(set original (propose complaints))
(set revised (propose affected))
```

```rbel example=coverage
(missed original)
=> 90

(missed revised)
=> 0
```

Refunding everyone in the database would score just as well. The
founders also want to know if a plan would pay anyone twice or refund
a customer who had access all month.

```rbel code=adoption
(def acceptable? (plan)
  (and (= 0 (missed plan))
       (no (success/outstanding plan affected))
       (no (common plan success/receipts))
       (no (dups plan))))
(export acceptable?)
```

```rbel example=decision
(acceptable? original)
=> nil

(acceptable? (cons 'p101 revised))
=> nil

(acceptable? (cons 'p1 revised))
=> nil

(acceptable? revised)
=> t
```

The founders adopt a new rule for recurring incidents. Before closing
one, account for every affected payment. The team can still choose
how to find those payments. [Run the company](../company/company.rbel.md)
to see who can act on the proposal.

Would a coworker ask engineering without being told to? [Give a model
the same ten tickets](live.rbel.md) or [try recorded replies](live-check.rbel.md)
without a model account.

```rbel code=summary
(record/create 'missed-before (missed original) 'missed-after (missed revised))
```
