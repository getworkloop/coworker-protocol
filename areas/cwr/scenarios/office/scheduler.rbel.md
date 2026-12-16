# Give Scheduler a job

Chief can ask Scheduler to find a time or to arrange a booking. Scheduler
checks availability under its own grant. Asking Scheduler to arrange a
booking gives it a task, but only the calendar can confirm the booking.

## Add Scheduler to the office

We reuse the [office calendars](chief.rbel.md). A local runner handles
Scheduler’s two actions in its own session. The first returns the shared
openings. The second reports the result of asking Randall’s calendar.

```rbel code=scheduler-pack
(namespace scenarios)
(require "chief.rbel.md")

(define-function meeting? (input)
  (and (record? input) (record/get input 'start) (record/get input 'guests)))

(set scheduler
  (cwp/define--coworker
    (record/create 'ref 'scheduler
      'integrations '((scheduler-app rbel-session session))
      'default_integration 'scheduler-app
      'actions (record/create
        'find--time (cwp/define--action-contract 'consult
          (function (query) (= query scenarios/office/availability-query))
          (function (query slots) (cwp/names? slots)))
        'arrange--booking (cwp/define--action-contract 'consult meeting?
          (function (input answer) (or (= input answer) (record/get answer 'reason))))))))

(set office/scheduler-pack
  (cwp/define--pack
    (record/with scenarios/office/pack
      'coworkers (prepend (record/get scenarios/office/pack 'coworkers) scheduler)
      'capabilities (prepend (record/get scenarios/office/pack 'capabilities) 'consult))))
(export office/scheduler-pack)
```

## Decide what Chief may grant

For this fictional week Randall permits exactly one half hour on Tuesday
at 10 with Dan and Alice. The policy limits what Chief can issue. It
doesn’t tell Scheduler which time the two calendars share.

```rbel code=scheduler-policy
(set office/tuesday-meeting
  (record/with scenarios/office/availability-query 'start 'tuesday-10 'guests '(dan alice)))
(export office/tuesday-meeting)
(define-function office/configure--scheduler (delegate)
  (record/with scenarios/office/setup
    'grants (append '((ask-scheduler chief (consult))
                      (lookup scheduler (availability))
                      (assist scheduler (read-resource execute--invocation complete--invocation)))
              (record/get scenarios/office/setup 'grants))
    'delegations (if delegate
      (record/create 'share
        (record/create 'issuer 'chief 'recipient 'scheduler
                       'target 'randall-calendar 'action 'book--meeting 'input scenarios/office/tuesday-meeting)))))
(export office/configure--scheduler)
```

## Follow a request from Chief to Scheduler

Each request links to the work that prompted it. Chief reads Scheduler’s
answer. The individual guests’ calendar replies stay with Scheduler.

```rbel code=scheduler-task
(define-function office/open--scheduler-session (chief-session)
  (cwr/open--session (second (cwr/resolve--session chief-session)) 'scheduler))
(export office/open--scheduler-session)
(define-function office/assign--scheduler-task (chief-session parent action input)
  (cwr/request--invocation chief-session 'scheduler action
    (record/create 'request_id (to-text parent) 'parent_invocation_ref parent 'input input)
    '(ask-scheduler)))
(export office/assign--scheduler-task)
(define-function finish--task (chief-session scheduler-session task answer)
  (let receipt (cwr/submit--result scheduler-session task
                 (record/create 'submission_id (to-text task) 'result answer) '(assist))
    (record/get (cwr/read--resource chief-session (record/get receipt 'outcome_ref)) 'result)))

(define-function check--openings (scheduler-session task query)
  (with (dan (scenarios/office/invoke--calendar-action scheduler-session task 'dan 'check--availability query '(lookup))
          alice (scenarios/office/invoke--calendar-action scheduler-session task 'alice 'check--availability query '(lookup)))
    (bel/common dan alice)))

(define-function office/find--time (chief-session parent)
  (with (scheduler-session (scenarios/office/open--scheduler-session chief-session)
          task (scenarios/office/assign--scheduler-task chief-session parent 'find--time scenarios/office/availability-query)
          work (cwr/receive--invocation scheduler-session task '(assist))
          slots (check--openings scheduler-session task (record/get work 'input)))
    (finish--task chief-session scheduler-session task slots)))
(export office/find--time)
```

## Book under the selected coworker’s authority

CWR returns a final outcome immediately for a denied request. Only
admitted requests reach the calendar. If issuance fails, Chief tells
Randall and leaves the calendar alone.

```rbel code=scheduler-book
(define-function office/book--meeting (booking-session parent meeting grants request-id)
  (with (graph (second (cwr/resolve--session booking-session))
          work (cwr/request--invocation booking-session 'randall-calendar 'book--meeting
                 (record/create 'request_id request-id 'input meeting
                                'parent_invocation_ref parent) grants)
          outcome (or (record/get (cwr/read--resource booking-session work) 'final_outcome_ref)
                      (cwr/run--invocation
                        (cwr/open--session graph 'randall-calendar)
                        work '(calendar-run))))
    (cwr/read--resource booking-session outcome)))

; A new task gives both calendar reads fresh request IDs.
(export office/book--meeting)
(define-function reserve--opening (scheduler-session task meeting grant)
  (let slots (check--openings scheduler-session task scenarios/office/availability-query)
    (if (contains? slots (record/get meeting 'start))
        (record/get (scenarios/office/book--meeting scheduler-session task meeting (list grant) (to-text task)) 'result)
        (record/create 'reason 'unavailable 'openings slots))))

(define-function office/delegate--booking (chief-session parent meeting)
  (with (scheduler-session (scenarios/office/open--scheduler-session chief-session)
          task (scenarios/office/assign--scheduler-task chief-session parent 'arrange--booking meeting)
          grant (safe (cwr/issue--grant chief-session 'share task))
          work (cwr/receive--invocation scheduler-session task '(assist))
          result (if grant
                    (reserve--opening scheduler-session task (record/get work 'input) grant)
                    '((reason delegation-denied))))
    (finish--task chief-session scheduler-session task result)))
(export office/delegate--booking)
```

## Start an offline request

For the offline examples, open fresh sessions and let Scheduler find the
shared opening before Randall decides who books.

```rbel code=scheduler-start
(define-function office/start--scheduling-request (delegate)
  (with (graph (cwr/create--graph scenarios/office/scheduler-pack 'randall (scenarios/office/configure--scheduler delegate)
                 (list '(rbel-session session nil)
                       (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)))
          randall-session (cwr/open--session graph 'randall)
          chief-session (cwr/open--session graph 'chief)
          input (record/create 'source_message_ref (cwr/get--graph-resource-ref graph 'message))
          parent (cwr/request--invocation randall-session 'chief 'schedule--meeting
                   (record/create 'request_id "sync" 'input input) '(ask))
          work (cwr/receive--invocation chief-session parent '(respond))
          slots (scenarios/office/find--time chief-session parent))
    (scenarios/office/check--result 'scheduler-finds-tuesday slots '(tuesday-10))
    (list randall-session chief-session parent (record/with scenarios/office/availability-query 'start (first slots) 'guests '(dan alice)))))
(export office/start--scheduling-request)
```
