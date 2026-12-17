# Check the live office without contacting Codex

```rbel code=check-live
(require "live.rbel.md")
(set calls nil)
(define-function pretend (role evidence instructions model)
  (set calls (prepend calls role))
  (if (identical? role 'scheduler) '(("reason" "Maple minimizes walking."))
      (identical? role 'dan-person) '(("preference" "Whiteboard"))
      (identical? role 'alice-person) '(("preference" "Virtual if possible"))
      (identical? role 'chief) '(("index" 2) ("reason" "Cedar has the whiteboard despite the walk."))
      (identical? role 'reviewer)
        (do (if (or (record/get evidence 'model) (record/get evidence 'policy)
                    (record/get evidence 'plan)) (error 'unexpected-evidence))
            '(("score" 2) ("reason" "Valid tradeoff.") ("preferences" "yes") ("explanation" "yes")))
      (error 'unknown-role)))
(set run (scenarios/office/open--round "Either" "test" 'baseline pretend))
(set review (scenarios/office/review--round run pretend))
(scenarios/office/check--result 'one-turn-each (reverse calls)
  '(scheduler dan-person alice-person chief reviewer))
(scenarios/office/check--result 'chief-chooses-listed-room
  (record/get (record/get (record/get run 'decision) 'choice) 'room) 'cedar)
(scenarios/office/grade--round review 0 "Need more context")
(scenarios/office/check--result 'same-subject-independent-grades
  (scenarios/office/compare--grades review)
  '((randall 0 "Need more context") (reviewer 2 "Valid tradeoff.")))
```

```rbel code=compare-check
(set calls nil)
(set report (scenarios/office/compare--chiefs '("one" "two") 2 pretend))
(scenarios/office/check--result 'repeat-only-chief-and-reviewer
  (list (length (record/get report 'trials)) (length calls)) '(8 12))
```

```rbel code=changes-check
(set remaining (filter scenarios/office/rooms (function (room) (not (identical? (second room) 'cedar)))))
(set changed (scenarios/office/open--round "Screen" "test" 'tradeoffs pretend
                    scenarios/office/floor-plan remaining))
(scenarios/office/check--result 'closed-room-cannot-be-selected
  (list (record/get (record/get (record/get changed 'decision) 'choice) 'room)
        (record/get (record/get changed 'feedback) 'randall)) '(oak "Screen"))
(scenarios/office/check--result 'invalid-index-stops-the-round
  (safe (scenarios/office/replay--round run "test" 'baseline
          (function (role evidence instructions model) '(("index" 9) ("reason" "Unlisted"))))) nil)
```

```rbel code=summary-check
(scenarios/office/check--result 'four-conditions-two-trials-each
  (map (record/get report 'summary) (function (row) (record/get row 'scores)))
  '(((2 2)) ((2 2)) ((2 2)) ((2 2))))
```

```rbel code=no-rooms
(set calls nil)
(set empty-office (scenarios/office/open--round "Either" "test" 'baseline pretend
                          scenarios/office/floor-plan nil))
(scenarios/office/check--result 'skip-model-choices-when-all-rooms-close
  (list calls (record/get (record/get empty-office 'decision) 'choice)) '(nil nil))
```

```rbel code=custom-replay
(set calls nil)
(set rerun (scenarios/office/replay--round changed "test" 'baseline pretend))
(scenarios/office/check--result 'replay-keeps-cedar-closed
  (list (= (record/get changed 'shortlist) (record/get rerun 'shortlist)) calls)
  '(t (chief)))
```

```rbel code=reply-to-chief
(scenarios/office/check--result 'only-explicit-replies-grade
  (list (scenarios/office/reply--to-review review "Good call")
        (do (scenarios/office/reply--to-review review "+2, good call")
            (scenarios/office/compare--grades review)))
  '(nil ((randall 2 "good call") (randall 0 "Need more context") (reviewer 2 "Valid tradeoff."))))
```
