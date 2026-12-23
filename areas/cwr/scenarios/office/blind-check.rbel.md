# Rehearse the blind comparison offline

Use a fresh temporary database. The answers here are scripted test
fixtures. They carry a test identity, never Randall's. Include a quoted
reason with a line break to check that the archive returns the exact
text the reviewer supplied.

```rbel code=blind-check
(namespace scenarios)
(require "blind.rbel.md")
(define-function pretend (role evidence instructions model)
  (if (identical? role 'scheduler) '(("reason" "Maple minimizes walking."))
      (identical? role 'dan-person) '(("preference" "Whiteboard"))
      (identical? role 'alice-person) '(("preference" "Virtual"))
      (identical? role 'chief) (list '("index" 2) (list "reason" instructions))
      (identical? role 'reviewer)
        (do (if (or (record/get evidence 'model) (record/get evidence 'origin)
                    (record/get (record/get evidence 'decision) 'reason)
                    (record/get (record/get evidence 'shortlist) 'advice)
                    (record/get evidence 'policy) (record/get evidence 'plan))
                (error 'unexpected-evidence))
            '(("score" 2) ("reason" "Good choice.") ("preferences" "yes") ("explanation" "yes")))
      (error 'unknown-role)))
(define-function office/test--batch (path)
  (scenarios/office/save--comparison path '("test") 1 pretend)
  (with (item (cwr/next--case path t)
         reason (append "Would regret \"this\"" (list \lf) "twice."))
    (scenarios/office/check--result 'blind-until-finished
      (list (= item (cwr/next--case path)) (length item)
            (safe (cwr/read--experiment path))
            (safe (cwr/answer--case path item 'test-human 4))) '(t 2 nil nil))
    (cwr/answer--case path item 'test-human -3 reason)
    (scenarios/office/check--result 'cannot-reuse-reply
      (safe (cwr/answer--case path item 'test-human 1)) nil)
    (cwr/answer--case path (cwr/next--case path) 'test-human 0)
    (let cases (record/get (cwr/read--experiment path) 'cases)
      (unless (contains? (map cases (function (row)
                 (record/get (record/get row 'human) 'reason))) reason)
        (error 'changed-review-reason))))
  (scenarios/office/check--result 'two-distinct-outcomes (cwr/next--case path) nil)
  (cwr/regrade--experiment path 'test-grader 'second-v1
    (function (packet) (record/create 'score (if (record/get packet 'decision) -1 0))))
  (with (archive (cwr/read--experiment path)
          cases (record/get archive 'cases)
          report (cwr/compare--reviews archive)
          total (function (key) (length (append (record/get (record/get report 'ordinary) key)
                                        (record/get (record/get report 'flawed) key)))))
    (scenarios/office/check--result 'preserve-review-rubrics
      (map cases (function (item)
        (prepend (map (record/get item 'reviews) (function (g) (record/get g 'rubric_ref)))
          (record/get (record/get item 'human) 'rubric_ref))))
      '((office-outcome-v2 office-outcome-v2 second-v1)
        (office-outcome-v2 office-outcome-v2 second-v1)
        (office-outcome-v2 office-outcome-v2 second-v1)))
    (scenarios/office/check--result 'same-outcome-shares-one-grade
      (list (cwr/next--case path)
        (length (record/get (record/get report 'ordinary) 'scores))
        (length (record/get (record/get report 'flawed) 'scores))
        (total 'missed) (total 'severe) (total 'ungradable) (total 'missing)
        (map cases (function (item) (map (record/get item 'reviews) (function (g) (record/get g 'score))))))
      '(nil 1 1 1 1 1 0 ((2 -1) (2 -1) (2 -1))))))
(export office/test--batch)
```

```sh
dir=$(mktemp -d)
./coworkers/bin/rbel --eval-with areas/cwr/scenarios/office/blind-check.rbel.md \
  "(scenarios/office/test--batch \"$dir/review.sqlite\")"
```

## Check both directions of disagreement

A human regret with no AI assessment still belongs in the denominator.
The missing assessment cannot count as a positive AI judgment.

```rbel code=disagreements
(define-function example (key human ai)
  (record/create 'id key 'evidence key 'origin 'ordinary 'human (record/create 'score human)
    'reviews (list (if ai (record/create 'score ai)))))
(let ordinary (record/get (cwr/compare--reviews
      (record/create 'cases (list (example 1 3 -2) (example 2 -1 nil)
                                  (example 3 -3 2) (example 4 -2 0)))) 'ordinary)
  (scenarios/office/check--result 'compare-every-regret
    (map '(missed-regrets regrets missed severe reverse ungradable missing)
      (function (key) (record/get ordinary key)))
    '(1 3 (3) (3) (1) (4) (2))))
```
