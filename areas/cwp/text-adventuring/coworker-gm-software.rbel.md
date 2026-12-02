# Software-backed @gm

In the [person-backed turn](./invocation-pocket-monster.rbel.md), a person
supplies @gm's reply through the REPL. This file supplies the reply logic for
@gm's software integration. Both turns use the same coworker and response action.

For the berry offer, the software uses the die value and outcome ref returned
by Roller. The [Roller fixture](./coworker-roller-software.rbel.md) supplies the
demonstration roll. A roll of 8 or higher means the creature accepts the
berry. The reply proposal carries the roll outcome ref as evidence.

```rbel code=gm-software-berry-reply
(load "rbel.rbel.md")

(def text-adventuring/gm-software-berry-reply (roll roll-outcome-ref)
  (let text
       (if (<= 8 roll)
           "The creature takes the berry and settles beside you. It seems willing to follow. Beyond the meadow, a narrow trail leads toward a ruined watchtower."
           "The creature sniffs the berry, then retreats into the grass. You can wait quietly or follow the trail toward the ruined watchtower.")
    (list (list 'reply (list (list 'text text)))
          (list 'evidence_refs (list roll-outcome-ref)))))
```

```rbel example=gm-software-berry-reply
(text-adventuring/gm-software-berry-reply 8 'roll-outcome)
=> ((reply ((text "The creature takes the berry and settles beside you. It seems willing to follow. Beyond the meadow, a narrow trail leads toward a ruined watchtower.")))
    (evidence_refs (roll-outcome)))

(text-adventuring/gm-software-berry-reply 7 'roll-outcome)
=> ((reply ((text "The creature sniffs the berry, then retreats into the grass. You can wait quietly or follow the trail toward the ruined watchtower.")))
    (evidence_refs (roll-outcome)))
```

```rbel code=gm-software-respond
(def text-adventuring/gm-software-respond (session invocation conversation roller roll-grant read-grant reply-grant)
  (let outcome-ref (cwr/demo-request-roll session roller invocation 20 7 (list roll-grant))
    (let outcome (std/field (cwr/read-resource session outcome-ref 'latest (list read-grant)) 'data)
      (let reply (text-adventuring/gm-software-berry-reply
                   (std/field (std/field outcome 'result) 'value) outcome-ref)
        (cwr/request-invocation session conversation 'reply_to--message
          (append (list (list 'request_id (prs invocation))
                        (list 'fulfills_invocation_ref invocation))
                  reply)
          (list reply-grant))))))
```
