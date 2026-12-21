# Register a calendar and a manual executor

A second calendar must apply the booking review. A new manual executor
can receive and complete work without inheriting Chief's booking authority.

```rbel code
(namespace nil)
(require "~@/areas/cwr/scenarios/office/pack.rbel.md")
(set proposal '((start tuesday) (minutes 30) (week next) (guests (dan alice))))
(set pack (record/with scenarios/office/pack
            'resources (record/with (record/get scenarios/office/pack 'resources)
              'proposal (record/create 'readers '(chief randall) 'data proposal))))
(set setup (record/with scenarios/office/setup
             'reviews (record/create '(randall-calendar book--meeting)
               (record/create 'slot 'proposal 'rule (cwp/define--review 'randall 1)))))
(define-function program (name action)
  (let worker (find (record/get pack 'coworkers) (function (entry) (identical? name (record/get entry 'ref))))
    (list (record/get (record/get worker 'actions) action)
          (third (first (record/get worker 'action_bindings))))))
(set setup (record/with setup 'action_code
  (record/create 'book--meeting (program 'randall-calendar 'book--meeting)
                 'schedule--meeting (program 'chief 'schedule--meeting))))
(set graph (cwr/create--graph pack 'randall setup scenarios/office/adapters)
     owner (cwr/open--session graph 'randall)
     chief (cwr/open--session graph 'chief))
(cwr/duplicate--coworker chief 'backup 'randall-calendar)
(define-function book ()
  (cwr/request--invocation chief 'backup 'book--meeting
    (record/create 'request_id "book" 'input proposal) '(reserve)))
(unless (= '(review-required missing) (try problem (book) problem nil))
  (error 'missing-booking-review))
(cwr/grade--resource owner (cwr/get--graph-resource-ref graph 'proposal) 1)
(with (calendar (cwr/open--session graph 'backup)
       outcome (cwr/run--invocation calendar (book) (cwr/get--session-grants calendar)))
  (unless (= proposal (record/get (cwr/read--resource chief outcome) 'result))
    (error 'booking-failed)))

(cwr/duplicate--coworker owner 'planner 'chief)
(with (planner (cwr/open--session graph 'planner)
       grants (cwr/get--session-grants planner)
       input (record/create 'source_message_ref (cwr/get--graph-resource-ref graph 'message))
       task (cwr/request--invocation owner 'planner 'schedule--meeting
              (record/create 'request_id "plan" 'input input) '(ask)))
  (when (safe (cwr/authorize--operation planner 'book grants)) (error 'unexpected-booking-grant))
  (cwr/receive--invocation planner task grants)
  (unless (record/get (cwr/submit--result planner task
                        (record/create 'submission_id "done" 'result proposal) grants) 'complete)
    (error 'schedule-failed)))
(rbel/write-text (append "scheduled" (list \lf)) rbel/stdout)
```
