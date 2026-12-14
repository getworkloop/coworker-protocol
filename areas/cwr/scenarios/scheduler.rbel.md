# Give Scheduler a job

Chief can ask Scheduler to find a time or to arrange a booking. Scheduler
checks availability under its own grant. Asking Scheduler to arrange a
booking gives it a task, but only the calendar can confirm the booking.

## Add Scheduler to the office

We reuse the [office calendars](chief.rbel.md). A local runner handles
Scheduler’s two actions in its own session. The first returns the shared
openings. The second reports the result of asking Randall’s calendar.

```rbel code=scheduler-pack
(load "chief.rbel.md")

(def-local meeting? (input)
  (and (record? input) (record/get input 'start) (record/get input 'guests)))

(set-local scheduler
  (cwp/define--coworker
    (record/create 'ref 'scheduler
      'integrations '((scheduler-app rbel-session session))
      'default_integration 'scheduler-app
      'actions (record/create
        'find--time (cwp/define--action-contract 'consult
          (fn (query) (= query office/query))
          (fn (query slots) (cwp/names? slots)))
        'arrange--booking (cwp/define--action-contract 'consult meeting?
          (fn (input answer) (or (= input answer) (record/get answer 'reason))))))))

(set office/team
  (cwp/define--pack
    (record/with office/pack
      'coworkers (cons scheduler (record/get office/pack 'coworkers))
      'capabilities (cons 'consult (record/get office/pack 'capabilities)))))
```

## Decide what Chief may grant

For this fictional week Randall permits exactly one half hour on Tuesday
at 10 with Dan and Alice. The policy limits what Chief can issue. It
doesn’t tell Scheduler which time the two calendars share.

```rbel code=scheduler-policy
(set office/meeting
  (record/with office/query 'start 'tuesday-10 'guests '(dan alice)))

(def office/configure--team (delegate)
  (record/with office/setup
    'grants (append '((ask-scheduler chief (consult))
                      (lookup scheduler (availability))
                      (assist scheduler (read-resource execute--invocation complete--invocation)))
              (record/get office/setup 'grants))
    'delegations (if delegate
      (record/create 'share
        (record/create 'issuer 'chief 'recipient 'scheduler
                       'target 'randall-calendar 'action 'book--meeting 'input office/meeting)))))
```

## Follow a request from Chief to Scheduler

Each request links to the work that prompted it. Chief reads Scheduler’s
answer. The individual guests’ calendar replies stay with Scheduler.

```rbel code=scheduler-task
(def office/open--scheduler (chief)
  (cwr/open--session 'local (cadr (cwr/resolve--session chief)) 'scheduler 'scheduler-app))

(def office/request--task (chief parent action input)
  (cwr/request--invocation chief 'scheduler action
    (record/create 'request_id (prs parent) 'parent_invocation_ref parent 'input input)
    '(ask-scheduler)))

(def-local finish--task (chief session task answer)
  (let receipt (cwr/submit--result session task
                 (record/create 'submission_id (prs task) 'result answer) '(assist))
    (record/get (office/read--resource chief (record/get receipt 'outcome_ref) '(respond)) 'result)))

(def office/find--time (chief parent)
  (withs (session (office/open--scheduler chief)
          task (office/request--task chief parent 'find--time office/query)
          work (cwr/receive--invocation session task '(assist))
          query (record/get work 'input)
          dan (chief/ask--calendar session task 'dan 'check--availability query '(lookup) '(assist))
          alice (chief/ask--calendar session task 'alice 'check--availability query '(lookup) '(assist)))
    (finish--task chief session task (common dan alice))))
```

## Book under the selected coworker’s authority

CWR returns a final outcome immediately for a denied request. Only
admitted requests reach the calendar. If issuance fails, Chief tells
Randall and leaves the calendar alone.

```rbel code=scheduler-book
(def office/book--meeting (session parent meeting grants request-id)
  (withs (graph (cadr (cwr/resolve--session session))
          work (cwr/request--invocation session 'randall-calendar 'book--meeting
                 (record/create 'request_id request-id 'input meeting
                                'parent_invocation_ref parent) grants)
          reads (cwr/get--session-grants session)
          outcome (or (record/get (office/read--resource session work reads) 'final_outcome_ref)
                      (cwr/run--invocation
                        (cwr/open--session 'local graph 'randall-calendar 'booking-app)
                        work '(calendar-run))))
    (office/read--resource session outcome reads)))

(def office/delegate--booking (chief parent meeting)
  (withs (session (office/open--scheduler chief)
          task (office/request--task chief parent 'arrange--booking meeting)
          grant (safe (cwr/issue--grant chief 'share task))
          work (cwr/receive--invocation session task '(assist))
          result (if grant
                    (record/get (office/book--meeting session task (record/get work 'input)
                                  (list grant) (prs task)) 'result)
                    '((reason delegation-denied))))
    (finish--task chief session task result)))
```
