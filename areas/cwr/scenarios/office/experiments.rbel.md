# Would Chief choose differently?

Run from the repository root with
`./coworkers/bin/rbel areas/cwr/scenarios/office/experiments.rbel.md`.
These experiments use scripted participants. Each graph lasts for the
duration of this program. Keep the version labels with the results.

## Change the rubric on the same outcome

Randall reads one saved recommendation twice. One rubric values the
shortest maximum walk. The other values the requested whiteboard.
A missing choice gets zero. No one has to answer another question.

```rbel code=regrade
(namespace scenarios)
(require "consultation.rbel.md")
(set replies '((randall pass) (dan-person whiteboard) (alice-person virtual)))
(set baseline (scenarios/office/run--consultation replies))
(set reviewer (record/get baseline 'organizer))
(set subject (record/get baseline 'recommendation))
(define-function grade--walk (decision)
  (let choice (record/get decision 'choice)
    (if (not choice) 0 (= choice (record/get decision 'walking_favorite)) +3 -1)))
(define-function grade--equipment (decision)
  (let choice (record/get decision 'choice)
    (if (not choice) 0 (identical? (record/get choice 'equipment) 'whiteboard) +3 -1)))
(define-function regrade (session ref rubric evaluate)
  (let saved (cwr/read--resource-version session ref 'latest (cwr/get--session-grants session))
    (cwr/grade--resource session ref
      (evaluate (record/get (record/get saved 'data) 'result)) nil rubric
      (record/get saved 'checkpoint_ref))))
(define-function requests (session)
  (third (cwr/get--graph-state (second (cwr/resolve--session session)))))
(set before (requests reviewer))
(regrade reviewer subject 'walk-v1 grade--walk)
(regrade reviewer subject 'whiteboard-v1 grade--equipment)
(set history (cwr/list--grades reviewer subject))
(scenarios/office/check--result 'new-rubric-same-work
  (list (= before (requests reviewer))
    (map history (function (item) (list (record/get item 'rubric_ref) (record/get item 'score)))))
  '(t ((whiteboard-v1 3) (walk-v1 -1))))
```

Chief can read the feedback on its recommendation. The two grades
disagree because they answer different questions. Chief can use both
to explain the tradeoff next time without changing anybody's preferences.

```rbel code=feedback-context
(define-function explain--tradeoff (grades)
  (let scores (map grades (function (grade)
                (list (record/get grade 'rubric_ref) (record/get grade 'score))))
    (if (and (< (record/get scores 'walk-v1) 0)
             (> (record/get scores 'whiteboard-v1) 0))
        "Show the walking cost alongside the whiteboard benefit.")))
(scenarios/office/check--result 'chief-can-use-randalls-feedback
  (explain--tradeoff (cwr/list--grades (record/get baseline 'chief) subject))
  "Show the walking cost alongside the whiteboard benefit.")
```

## Change one reply

Use the same room inventory, routes and calendars. This time Dan passes.
Chief has no reason to override Maple's shorter maximum walk. Run in
a new graph so that the original proposal and grades remain available.

```rbel code=vary-one-preference
(set variant (scenarios/office/run--consultation (record/with replies 'dan-person 'pass)))
(define-function get--chosen-room (decision)
  (record/get (record/get decision 'choice) 'room))
(scenarios/office/check--result 'dans-preference-changes-the-decision
  (list (= (record/get baseline 'shortlist) (record/get variant 'shortlist))
        (get--chosen-room (record/get baseline 'decision))
        (get--chosen-room (record/get variant 'decision))
        (= history (cwr/list--grades reviewer subject)))
  '(t cedar maple t))
```

## Repeat the decision 100 times

Hold the shortlist and feedback fixed. Each trial calls Chief's decision
function again. The evaluator below uses the walking rubric. The script
is deterministic, so any variation here would be surprising. To measure
a different decision maker, supply another function of the same inputs
and change its version label. A missing grade is distinct from a zero.

```rbel code=repeat-decisions
(define-function numbers (n) (if (> n 0) (prepend (numbers (- n 1)) n)))
(define-function distribution (values)
  (map (unique values) (function (value)
    (list value (length (filter values (function (v) (= v value))))))))
(define-function office/repeat--decision (n scenario decide policy evaluate rubric shortlist feedback)
  (let samples (map (reverse (numbers n))
                 (function (i)
                   (let decision (decide shortlist feedback)
                     (let score (evaluate decision)
                       (if (and score (not (cwp/score? score))) (error 'invalid-score))
                       (list i (get--chosen-room decision) (or score 'missing))))))
    (record/create 'scenario scenario 'policy policy 'rubric rubric 'trials samples
      'shortlist shortlist 'feedback feedback
      'rooms (distribution (map samples second)) 'scores (distribution (map samples third)))))
(export office/repeat--decision)
(set report
  (scenarios/office/repeat--decision 100 'office-v1 scenarios/office/decide--room 'chief-v1
    grade--walk 'walk-v1 (record/get baseline 'shortlist) (record/get baseline 'feedback)))
(list (record/get report 'rooms) (record/get report 'scores))
(scenarios/office/check--result 'same-inputs-same-scripted-decision
  (list (record/get report 'rooms) (record/get report 'scores)) '(((cedar 100)) ((-1 100))))
(scenarios/office/check--result 'report-missing-and-ungradable-separately
  (distribution '(missing 0 0)) '((missing 1) (0 2)))
```
