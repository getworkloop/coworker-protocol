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
./coworkers/bin/rbel areas/cwr/scenarios/changes.rbel.md
```

## Change the calendars between messages

Keep the same coworkers and contracts. Let the host switch the guest
calendars from the first column to the second while Chief waits.

| Guest | At the suggestion | At the booking request |
| --- | --- | --- |
| Dan | Monday at 9, Tuesday at 10 | Monday at 9, Tuesday at 10, Friday at 3 |
| Alice | Tuesday at 10, Friday at 3 | Friday at 3 |

```rbel code=changing-week
(namespace changes)
(load "chief-chat.rbel.md")

(def update--calendar (who changed?)
  (let guest (record/get who 'ref)
    (if (no (mem guest '(dan alice))) who
        (let (route action original) (first (record/get who 'action_bindings))
          (record/with who 'action_bindings
            (list (list route action
              (fn (session work query)
                (if (no (changed?)) (original session work query)
                    (id guest 'dan) '(monday-9 tuesday-10 friday-3)
                    '(friday-3))))))))))

(def open (turn)
  (withs (changed nil
          team (record/with office/team 'coworkers
                 (map (record/get office/team 'coworkers)
                      (fn (who) (update--calendar who (fn () changed)))))
          office (chat/open turn t t team))
    (list office (fn () (set changed t)))))
(export open)
```

## Ask again before booking

Scheduler checks both guests under the new booking task. The original
search remains in the graph. The second pair of replies gives Scheduler
a new recommendation. No booking request has reached Randall’s calendar.

```rbel code=stale-opening
(set choices '("tuesday-10" "scheduler" "wait" "book"))
(set run (changes/open (fn (key prompt instructions) (pop choices))))
(set office (first run))
(set change--calendars (cadr run))

(office/check--result 'initial-proposal
  (chat/send office "Find a time with Dan and Alice.")
  "Tuesday at 10 works for both. Shall I book 30 minutes?")

(change--calendars)

(office/check--result 'fresh-proposal
  (chat/send office "Have Scheduler book it.")
  "That time is no longer available. Friday at 3 now works for both. Should I book it?")

(set before (chat/review office))
(office/check--result 'two-searches-no-booking
  (map before (fn (row) (record/get row 'target)))
  '(dan alice scheduler dan alice))

(chat/send office "Wait, don’t book yet.")
(office/check--result 'still-waiting (chat/review office) before)
```

Randall now asks Chief to book Friday directly. Scheduler checks both guests
again before Chief books using Chief’s own `reserve` grant. Scheduler’s Tuesday grant never
authorized Friday.

```rbel code=approve-friday
(chat/send office "Book it.")
(office/check--result 'friday-confirmed
  (let calls (chat/review office)
    (let last-call (first (rev calls))
      (list (= before (rev (cdr (cddr (rev calls)))))
            (record/get last-call 'message) (record/get last-call 'caller)
            (record/get last-call 'grants) (record/get last-call 'result))))
  (list t "Book it." 'chief '(reserve) (record/with office/meeting 'start 'friday-3)))
```

## Withdraw permission while Tuesday is still available

Start a fresh week. Pause after Chief issues the grant. Scheduler cannot
withdraw it on Randall’s behalf. Randall can. A repeat withdrawal changes
nothing, and asking Chief for the same grant again cannot restore it.

Scheduler then tries the **exact** Tuesday booking. The graph records a
403 denial before selecting a calendar executor. Randall can inspect who
withdrew permission and see that the grant was never spent.

```rbel code=withdraw-booking
(office/check--result 'withdrawn-before-use
  (let (owner chief parent meeting) (office/start--request t)
    (withs (scheduler (office/open--scheduler chief)
            task (office/request--task chief parent 'arrange--booking meeting)
            grant (cwr/issue--grant chief 'share task)
            unauthorized (safe (cwr/revoke--grant scheduler grant))
            withdrawal (cwr/revoke--grant owner grant)
            graph (cadr (cwr/resolve--session owner))
            checkpoint (car (cwr/get--graph-state graph))
            retry (cwr/revoke--grant owner grant)
            same (cwr/issue--grant chief 'share task)
            unchanged (= checkpoint (car (cwr/get--graph-state graph)))
            work (cwr/receive--invocation scheduler task '(assist))
            outcome (office/book--meeting scheduler task meeting (list same) "withdrawn")
            request (office/read--resource scheduler (record/get outcome 'invocation_ref) '(assist))
            audit (office/read--resource owner grant '(ask)))
      (list unauthorized (= same grant) unchanged
            (record/get outcome 'status_code) (record/get outcome 'result)
            (record/get request 'executor_ref) (record/get audit 'revoked_by)
            (= checkpoint (record/get audit 'revoked_at)) (record/get audit 'used_by))))
  '(nil t t 403 ((reason permission-denied)) nil randall t nil))
```

Revocation stops a future call. Once CWR has assigned an executor, the
grant is spent. Cancelling an existing meeting would be a separate action.

## Try the change in live chat

From the repository root, start `./coworkers/bin/rbel` with a signed-in
Codex CLI. Choose a model available to your account. As in
[Chief’s chat](chief-chat.rbel.md), Codex sees the sample conversation
and interprets the messages. The calendars stay local.

```lisp
(load "areas/cwr/scenarios/changes.rbel.md")
(set trial (changes/open (fn (key prompt instructions)
  (codex-app-server/model-turn key prompt instructions "gpt-6.1-terra"))))
(set chat-office (first trial))
(set change--calendars (cadr trial))
(chat/send chat-office "Find a time with Dan and Alice.")
(change--calendars)
(chat/send chat-office "Have Scheduler book it.")
(chat/send chat-office "Wait, do not book yet.")
(chat/review chat-office)
(chat/send chat-office "Book it.")
(chat/review chat-office)
```

Compare the two reviews. Only the last message should add a booking.
The simulated calendars change once and stay fixed after that. A real
calendar could still change between a check and a reservation.

## Confirm directly after a calendar change

Chief checks both guests again before booking directly. If Tuesday has
disappeared, Randall gets to decide whether Friday works.

```rbel code=direct-recheck
(let labels '("tuesday-10" "book")
  (let (conversation change) (changes/open (fn (key prompt instructions) (pop labels)))
    (chat/send conversation "Find a time with Dan and Alice.")
    (change)
    (office/check--result 'direct-booking-needs-fresh-confirmation
      (list (chat/send conversation "Book it.")
            (map (chat/review conversation) (fn (row) (record/get row 'target))))
      '("That time is no longer available. Friday at 3 now works for both. Should I book it?"
        (dan alice dan alice)))))
```
