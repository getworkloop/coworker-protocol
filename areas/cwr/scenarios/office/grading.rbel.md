# Would you ship this proposal?

Randall wants to review Chief’s Tuesday proposal. Dan likes it, but
only Randall's positive grade satisfies this office's booking rule.
Try the same proposal twice, once without permission to book and once
with it. The calendar is simulated.

```rbel code=review-office
(require "scheduler.rbel.md")
(set rule (cwp/define--review 'randall 1))
(set proposal scenarios/office/tuesday-meeting)
(set review-pack
  (cwp/define--pack
    (record/with scenarios/office/scheduler-pack
      'resources (record/with (record/get scenarios/office/scheduler-pack 'resources)
        'proposal (record/create 'readers '(chief randall dan) 'data proposal)))))
(set week
  (record/with (scenarios/office/configure--scheduler nil)
    'grants (prepend (record/get (scenarios/office/configure--scheduler nil) 'grants)
                  '(dan-read dan (read-resource)))
    'reviews (record/create '(randall-calendar book--meeting)
               (record/create 'slot 'proposal 'rule rule))))
(set graph
  (cwr/create--graph review-pack 'randall week
    (list '(rbel-session session nil)
          (list 'cwr/adapters/software 'action cwr/adapters/software/run--action))))
(set chief-session (cwr/open--session graph 'chief))
(set randall-session (cwr/open--session graph 'randall))
(set dan-session (cwr/open--session graph 'dan))
(set recommendation (cwr/get--graph-resource-ref graph 'proposal))
(define-function status ()
  (record/get (cwr/review--resource chief-session recommendation rule) 'status))
(define-function request--booking (meeting grants key)
  (cwr/request--invocation chief-session 'randall-calendar 'book--meeting
    (record/create 'request_id key 'input meeting) grants))
```

## Dan is happy. Randall needs more information.

Chief can see each assessment and the requirement. Only readers of the
proposal can give feedback. A zero says Randall actually looked.

```rbel code=feedback
(set advice (cwr/grade--resource dan-session recommendation +3 "Tuesday works."))
(scenarios/office/check--result 'dan-advises-but-cannot-clear-review
  (list (status) (record/get (cwr/read--resource chief-session advice) 'grader_ref)
        (safe (request--booking proposal '(reserve) "book"))) '(missing dan nil))
(cwr/grade--resource randall-session recommendation 0)
(scenarios/office/check--result 'review-waits-without-dispatch
  (list (status) (safe (request--booking proposal '(reserve) "book"))
        (first (cwr/get--graph-state graph))) '(ungradable nil 2))
(scenarios/office/check--result 'reject-invalid-and-private-grades
  (let helper (cwr/open--session graph 'helper)
    (list (safe (cwr/grade--resource chief-session recommendation -4))
          (safe (cwr/grade--resource chief-session recommendation 4))
          (safe (cwr/grade--resource helper recommendation 1))
          (safe (cwr/list--grades helper recommendation))
          (safe (cwr/read--resource helper advice)))) '(nil nil nil nil nil))
```

## Review and booking are separate decisions

Randall changes his mind. The latest applicable grade counts and Chief
can still read the earlier feedback. Chief must separately exercise
the reserve grant for this exact meeting.

```rbel code=review-and-authority
(cwr/grade--resource randall-session recommendation -1)
(scenarios/office/check--result 'negative-review-stops-booking
  (list (status) (safe (request--booking proposal '(reserve) "book"))) '(below-threshold nil))
(cwr/grade--resource randall-session recommendation +2)
(scenarios/office/check--result 'chief-sees-history
  (list (status) (map (cwr/list--grades chief-session recommendation)
                      (function (grade) (record/get grade 'score)))) '(passed (2 -1 0 3)))
(scenarios/office/check--result 'approval-is-specific
  (safe (request--booking (record/with proposal 'minutes 60) '(reserve) "changed")) nil)
(set denied (request--booking proposal '(check) "denied"))
(scenarios/office/check--result 'a-grade-grants-no-authority
  (record/get (cwr/read--resource chief-session
    (record/get (cwr/read--resource chief-session denied) 'final_outcome_ref)) 'status_code) 403)
(set work (request--booking proposal '(reserve) "book"))
(set before (first (cwr/get--graph-state graph)))
(cwr/grade--resource chief-session work +1)
(set outcome (cwr/run--invocation (cwr/open--session graph 'randall-calendar) work '(calendar-run)))
(scenarios/office/check--result 'only-authorized-work-books
  (record/get (cwr/read--resource chief-session outcome) 'result) proposal)
(cwr/grade--resource chief-session work +3 "Completed" 'completion-v1 before)
(scenarios/office/check--result 'completed-work-has-a-new-version
  (list (cwr/list--grades chief-session work)
        (map (cwr/list--grades chief-session work before) (function (grade) (record/get grade 'score))))
  '(nil (3 1)))
```

## Check that the reviewer can grade

Dan appears in the proposal's readers. Without a read grant he cannot
grade it, so the host rejects this configuration before starting work.

```rbel code=reviewer-needs-read
(scenarios/office/check--result 'reviewer-needs-read
  (try problem (cwr/create--graph review-pack 'randall
    (record/with week 'grants (rest (record/get week 'grants))
      'reviews (record/create '(randall-calendar book--meeting)
        (record/create 'slot 'proposal 'rule (cwp/define--review 'dan 1))))
    (list '(rbel-session session nil)
          (list 'cwr/adapters/software 'action cwr/adapters/software/run--action)))
    problem nil) 'reviewer-cannot-read-proposal)
```

## Reply to what you saw

Chief replies to the pending request after it has completed. The reply
belongs to the earlier version. An ordinary comment leaves no grade.

```rbel code=grade-original
(define-function reply (text) (cwr/grade--reply chief-session work before text))
(scenarios/office/check--result 'comments-are-not-grades
  (map '("Good call" "+1 hour" "2" "-4" "0 people" nil) reply)
  '(nil nil nil nil nil nil))
(reply "−1, missed a preference")
(reply "0")
(reply "+2, good call")
(scenarios/office/check--result 'reply-stays-on-the-original
  (list (cwr/list--grades chief-session work)
    (map (cwr/list--grades chief-session work before)
      (function (g) (list (record/get g 'score) (record/get g 'reason)))))
  '(nil ((2 "good call") (0 nil) (-1 "missed a preference") (3 "Completed") (1 nil))))
```
