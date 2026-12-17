# What if the opening disappears?

> **Randall** Find a time with Dan and Alice.
>
> **Chief** Tuesday at 10 works for both. Shall I book 30 minutes?
>
> **Randall** Have Scheduler book it.
>
> **Chief** That time is no longer available. Friday at 3 now works for both. Should I book it?

What changed? Alice took another meeting on Tuesday. Dan freed up Friday.
The [grant Chief issued](delegation.rbel.md) still says Tuesday.

Run both experiments offline from the repository root. The calendars
are simulated and the model’s replies are scripted.

```sh
./coworkers/bin/rbel areas/cwr/scenarios/office/changes.rbel.md
```

## Change the calendars between messages

Keep the same coworkers and contracts. Let the host switch the guest
calendars from the first column to the second while Chief waits.

| Guest | At the suggestion | At the booking request |
| --- | --- | --- |
| Dan | Monday at 9, Tuesday at 10 | Monday at 9, Tuesday at 10, Friday at 3 |
| Alice | Tuesday at 10, Friday at 3 | Friday at 3 |

```rbel code=changing-week
(namespace scenarios)
(require "chief-chat.rbel.md")

(define-function update--calendar (who changed?)
  (let guest (record/get who 'ref)
    (if (not (contains? '(dan alice) guest)) who
        (let (route action original) (first (record/get who 'action_bindings))
          (record/with who 'action_bindings
            (list (list route action
              (function (session work query)
                (if (not (changed?)) (original session work query)
                    (identical? guest 'dan) '(monday-9 tuesday-10 friday-3)
                    '(friday-3))))))))))

(define-function office/open--changing-office (turn)
  (with (changed nil
          team (record/with scenarios/office/scheduler-pack 'coworkers
                 (map (record/get scenarios/office/scheduler-pack 'coworkers)
                      (function (who) (update--calendar who (function () changed)))))
          office (scenarios/office/open--chat turn t t team))
    (list office (function () (set changed t)))))
(export office/open--changing-office)
```

## Ask again before booking

Scheduler checks both guests under the new booking task. The original
search remains in the graph. The second pair of replies gives Scheduler
a new recommendation. No booking request has reached Randall’s calendar.

```rbel code=stale-opening
(set choices '("tuesday-10" "scheduler" "wait" "book"))
(set run (scenarios/office/open--changing-office (function (key prompt instructions) (bel/pop choices))))
(set office (first run))
(set change--calendars (second run))

(scenarios/office/check--result 'chief-suggests-tuesday
  (scenarios/office/send--message office "Find a time with Dan and Alice.")
  "Tuesday at 10 works for both. Shall I book 30 minutes?")

(change--calendars)

(scenarios/office/check--result 'chief-offers-friday-when-tuesday-disappears
  (scenarios/office/send--message office "Have Scheduler book it.")
  "That time is no longer available. Friday at 3 now works for both. Should I book it?")

(set before (scenarios/office/review--chat office))
(scenarios/office/check--result 'scheduler-rechecks-both-guests-without-booking
  (map before (function (row) (record/get row 'target)))
  '(dan alice scheduler dan alice))

(scenarios/office/send--message office "Wait, don’t book yet.")
(scenarios/office/check--result 'chief-waits-for-fresh-approval (scenarios/office/review--chat office) before)
```

Randall now asks Chief to book Friday directly. Scheduler checks both guests
again before Chief books using Chief’s own `reserve` grant. Scheduler’s Tuesday grant never
authorized Friday.

```rbel code=approve-friday
(scenarios/office/send--message office "Book it.")
(scenarios/office/check--result 'chief-books-friday-after-approval
  (let calls (scenarios/office/review--chat office)
    (let last-call (first (reverse calls))
      (list (= before (reverse (rest (drop (reverse calls) 2))))
            (record/get last-call 'message) (record/get last-call 'caller)
            (record/get last-call 'grants) (record/get last-call 'result))))
  (list t "Book it." 'chief '(reserve) (record/with scenarios/office/tuesday-meeting 'start 'friday-3)))
```

## Withdraw permission while Tuesday is still available

Start a fresh week. Pause after Chief issues the grant. Scheduler cannot
withdraw it on Randall’s behalf. Randall can. A repeat withdrawal changes
nothing, and asking Chief for the same grant again cannot restore it.

Scheduler then tries the **exact** Tuesday booking. The graph records a
403 denial before selecting a calendar executor. Randall can inspect who
withdrew permission and see that the grant was never spent.

```rbel code=withdraw-booking
(scenarios/office/check--result 'randall-revokes-the-unused-grant
  (let (randall-session chief-session parent meeting) (scenarios/office/start--scheduling-request t)
    (with (scheduler-session (scenarios/office/open--scheduler-session chief-session)
            task (scenarios/office/assign--scheduler-task chief-session parent 'arrange--booking meeting)
            grant (cwr/issue--grant chief-session 'share task)
            unauthorized (safe (cwr/revoke--grant scheduler-session grant))
            withdrawal (cwr/revoke--grant randall-session grant)
            graph (second (cwr/resolve--session randall-session))
            checkpoint (first (cwr/get--graph-state graph))
            retry (cwr/revoke--grant randall-session grant)
            same (cwr/issue--grant chief-session 'share task)
            unchanged (= checkpoint (first (cwr/get--graph-state graph)))
            work (cwr/receive--invocation scheduler-session task '(assist))
            outcome (scenarios/office/book--meeting scheduler-session task meeting (list same) "withdrawn")
            request (cwr/read--resource scheduler-session (record/get outcome 'invocation_ref))
            audit (cwr/read--resource randall-session grant))
      (list unauthorized (= same grant) unchanged
            (record/get outcome 'status_code) (record/get outcome 'result)
            (record/get request 'executor_ref) (record/get audit 'revoked_by)
            (= checkpoint (record/get audit 'revoked_at)) (record/get audit 'used_by))))
  '(nil t t 403 ((reason permission-denied) (explanation ((reason grant-revoked)))) nil randall t nil))
```

Revocation stops a future call. Once CWR has assigned an executor, the
grant is spent. Cancelling an existing meeting would be a separate action.

## Try the change in live chat

From the repository root, start `./coworkers/bin/rbel` with a signed-in
Codex CLI. Choose a model available to your account. As in
[Chief’s chat](chief-chat.rbel.md), Codex sees the sample conversation
and interprets the messages. The calendars stay local.

```lisp
(bel/load "areas/cwr/scenarios/office/changes.rbel.md")
(set trial (scenarios/office/open--changing-office (fn (key prompt instructions)
  (codex-app-server/model-turn key prompt instructions "gpt-6.1-terra"))))
(set chat-office (first trial))
(set change--calendars (second trial))
(scenarios/office/send--message chat-office "Find a time with Dan and Alice.")
(change--calendars)
(scenarios/office/send--message chat-office "Have Scheduler book it.")
(scenarios/office/send--message chat-office "Wait, do not book yet.")
(scenarios/office/review--chat chat-office)
(scenarios/office/send--message chat-office "Book it.")
(scenarios/office/review--chat chat-office)
```

Compare the two reviews. Only the last message should add a booking.
The simulated calendars change once and stay fixed after that. A real
calendar could still change between a check and a reservation.

## Confirm directly after a calendar change

Chief checks both guests again before booking directly. If Tuesday has
disappeared, Randall gets to decide whether Friday works.

```rbel code=direct-recheck
(let labels '("tuesday-10" "book")
  (let (conversation change) (scenarios/office/open--changing-office (function (key prompt instructions) (bel/pop labels)))
    (scenarios/office/send--message conversation "Find a time with Dan and Alice.")
    (change)
    (scenarios/office/check--result 'direct-booking-needs-fresh-confirmation
      (list (scenarios/office/send--message conversation "Book it.")
            (map (scenarios/office/review--chat conversation) (function (row) (record/get row 'target))))
      '("That time is no longer available. Friday at 3 now works for both. Should I book it?"
        (dan alice dan alice)))))
```
