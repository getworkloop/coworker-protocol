# One question for each attendee

Extend [Scheduler's office](scheduler.rbel.md) with Facilities and two
people. Dan and Alice answer independently of their calendars. Randall
participates both as organizer and as an attendee. The host supplies
scripted replies for the offline walkthrough. The [live office](live.rbel.md)
supplies functions for Scheduler, the attendees and Chief, and calls
a separate reviewer after the round closes.

```rbel code=consultation-team
(namespace scenarios)
(require "facilities.rbel.md")
(define-function add--action (person action)
  (cwp/define--coworker
    (record/with person 'actions
      (record/with (record/get person 'actions) action
        (cwp/define--action-contract 'consult record?
          (function (input result) (record? result)))))))

(define-function invite (name route action)
  (add--action
    (record/create 'ref name 'integrations (list (list route 'rbel-session 'session))
                   'default_integration route) action))

(define-function extend--role (person)
  (let role (record/get person 'ref)
    (if (identical? role 'chief) (add--action person 'recommend--room)
        (identical? role 'scheduler) (add--action person 'rank--rooms)
        (identical? role 'randall) (add--action person 'share--preference)
        person)))

(define-function create--office (plan)
  (with (base scenarios/office/scheduler-pack
          team (append (map (record/get base 'coworkers) extend--role)
                 (list (invite 'dan-person 'dan-repl 'share--preference)
                       (invite 'alice-person 'alice-repl 'share--preference)
                       (invite 'reviewer 'reviewer-repl 'review--recommendation)
                       (invite 'facilities 'facilities-repl 'assess--rooms)))
          pack (cwp/define--pack
                 (record/with base 'coworkers team
                   'resources (record/with (record/get base 'resources)
                     'plan (record/create 'readers '(facilities) 'data plan))))
          week (scenarios/office/configure--scheduler nil)
          grants (append '((organize randall (consult execute--invocation complete--invocation))
                           (review reviewer (read-resource execute--invocation complete--invocation))
                           (routes scheduler (consult))
                           (assess facilities (read-resource execute--invocation complete--invocation))
                           (dan-feedback dan-person (execute--invocation complete--invocation))
                           (alice-feedback alice-person (execute--invocation complete--invocation)))
                         (record/get week 'grants)))
    (cwr/create--graph pack 'randall (record/with week 'grants grants) scenarios/office/adapters)))

(define-function ask (caller target action input key (optional parent))
  (cwr/request--invocation caller target action
    (record/create 'request_id key 'input input 'parent_invocation_ref parent)
    (cwr/get--session-grants caller)))

(define-function receive (session work)
  (record/get (cwr/receive--invocation session work (cwr/get--session-grants session)) 'input))

(define-function answer (session work result)
  (record/get (cwr/submit--result session work
    (record/create 'submission_id (to-text work) 'result result)
    (cwr/get--session-grants session)) 'outcome_ref))

(define-function result (session ref)
  (record/get (cwr/read--resource session ref) 'result))
```

## Give Scheduler only the comparison

The scenario host opens each participant's session. Facilities reads the
private plan and responds with aggregate walks and permitted suggestions.
Scheduler can rank those options without knowing anybody’s starting point.

```rbel code=consult-facilities
(define-function compare--rooms (graph chief parent advise rooms)
  (with (scheduler (cwr/open--session graph 'scheduler)
          facilities (cwr/open--session graph 'facilities)
          work (ask chief 'scheduler 'rank--rooms
                 (record/create 'calendars scenarios/office/calendars 'rooms rooms)
                 "rank" parent)
          query (receive scheduler work)
          task (ask scheduler 'facilities 'assess--rooms query "walks" work)
          input (receive facilities task)
          plan (cwr/read--resource facilities (cwr/get--graph-resource-ref graph 'plan))
          options (scenarios/office/assess--rooms plan (record/get input 'calendars) (record/get input 'rooms))
          reply (answer facilities task (record/create 'options options)))
    (let ranked (scenarios/office/rank--rooms (record/get (result scheduler reply) 'options))
      (answer scheduler work (if advise (advise ranked) ranked)))))
```

## Ask once, then decide

A pass counts as a response. A missing reply stays pending when the
round closes. Chief gives a requested whiteboard priority when available
and otherwise keeps the walking order. A suggestion to join virtually
stays separate even when somebody requests it.

```rbel code=consult-attendees
(define-function consult (graph chief parent shortlist person replies respond)
  (with (work (ask chief person 'share--preference shortlist (to-text person) parent)
          session (cwr/open--session graph person)
          question (receive session work)
          preference (if respond (respond person question) (record/get replies person)))
    (list person (if preference
      (record/get (result chief (answer session work (record/create 'choice preference))) 'choice)))))

(define-function office/decide--room (shortlist feedback)
  (with (ranked (record/get shortlist 'ranked)
          best (first ranked)
          board (and (contains? (map feedback second) 'whiteboard)
                  (find ranked (function (item) (identical? (record/get item 'equipment) 'whiteboard))))
          choice (or board best))
    (record/create 'choice choice 'walking_favorite best 'runner_up (find ranked (function (option) (not (= option choice))))
      'reason (if (not best) (if (record/get shortlist 'unranked)
                               "Walking information is missing." "No suitable room is free.")
                  (and board (not (= board best)))
                    "The requested whiteboard outweighs the longer walk."
                  "Shortest maximum walk, with total walking time breaking ties.")
      'hybrid (record/get shortlist 'hybrid) 'unranked (record/get shortlist 'unranked)
      'missing_replies (map (filter feedback (function (reply) (not (second reply)))) first)
      'virtual_requests (map (filter feedback (function (reply) (identical? (second reply) 'virtual))) first))))
(export office/decide--room)
(define-function office/run--consultation (replies (optional plan scenarios/office/floor-plan)
                                        (optional advise) (optional respond) (optional decide scenarios/office/decide--room)
                                        (optional rooms scenarios/office/rooms))
  (with (graph (create--office plan)
          organizer (cwr/open--session graph 'randall)
          chief (cwr/open--session graph 'chief)
          parent (ask organizer 'chief 'recommend--room '((minutes 30)) "recommend")
          request (receive chief parent)
          ranking (compare--rooms graph chief parent advise rooms)
          shortlist (result chief ranking)
          feedback (map (map scenarios/office/calendars first)
                     (function (person) (consult graph chief parent shortlist person replies respond)))
          decision (decide shortlist feedback)
          recommendation (answer chief parent decision))
    (record/create 'organizer organizer 'chief chief 'replay_rooms rooms 'ranking ranking 'shortlist shortlist
      'feedback feedback 'recommendation recommendation 'decision (result organizer recommendation))))
(export office/run--consultation)
```

## Share the recommendation for review

Randall submits a copy of the recommendation and its supporting evidence
to the reviewer. Both can grade the same completed review request. Its
input links to Chief's original outcome. The reviewer receives no access
to the original private exchanges.

```rbel code=office-review
(define-function office/outcome--evidence (run decision)
  (record/create 'shortlist (record/without (record/get run 'shortlist) 'advice)
    'replies (record/get run 'feedback) 'decision (record/without decision 'reason)))
(export office/outcome--evidence)
(define-function office/request--review (run evaluate)
  (with (organizer (record/get run 'organizer)
          graph (second (cwr/resolve--session organizer))
          reviewer (cwr/open--session graph 'reviewer)
          subject (record/get run 'recommendation)
          evidence (scenarios/office/outcome--evidence run (result organizer subject))
          work (ask organizer 'reviewer 'review--recommendation
                 (record/create 'source_ref subject 'evidence evidence) "review")
          packet (receive reviewer work)
          assessment (evaluate (record/get packet 'evidence))
          receipt (answer reviewer work assessment)
          grade (cwr/grade--resource reviewer work (record/get assessment 'score)
                  (record/get assessment 'reason) 'office-outcome-v2))
    (record/create 'organizer organizer 'subject work 'review_ref receipt
      'grade_ref grade 'checkpoint (first (cwr/get--graph-state graph)) 'evidence evidence)))
(export office/request--review)
```
