# Check a room choice without contacting Codex

Chief can recommend a room only if the office offers it. To check that
rule, run this command from the repository root so RBel can find the
shared runtime.

```sh
rbel areas/cwr/scenarios/office/live-check.rbel.md
```

The check uses the
[live consultation](live.rbel.md) with a function called `pretend` in
place of the model. The office still ranks the rooms and checks the
choice. No meeting is booked.

## Read Chief’s reply

Chief can suggest an index and explain it. A room name added to the
JSON cannot replace the room at that index.

```rbel code=read-chief
(require "live.rbel.md")
(scenarios/office/check--result 'declared-reply-fields
  (scenarios/office/read--model-reply
    "{\"reason\":\"Whiteboard\",\"room\":\"Maple\",\"index\":2}")
  '((index 2) (reason "Whiteboard")))
```

An attendee gives one preference. The reviewer judges whether the
decision respected everyone’s preferences. A score of zero means the
reviewer could not grade the decision.

```rbel code=read-preferences
(scenarios/office/check--result 'attendee-preference
  (scenarios/office/read--model-reply "{\"preference\":\"Whiteboard\"}")
  '((preference "Whiteboard")))
(scenarios/office/check--result 'ungradable-review
  (scenarios/office/evaluate
    (function (role evidence instructions model)
      (scenarios/office/read--model-reply
        "{\"score\":0,\"reason\":\"Missing replies\",\"preferences\":\"unknown\"}"))
    nil)
  '((score 0) (reason "Missing replies") (preferences "unknown")))
```

## Choose the second room

Each role gives a fixed reply. Dan wants a whiteboard and Alice would
prefer to join online. Chief always picks the second option, initially
Cedar. The reviewer checks the decision without seeing the model,
policy or plan. The call list records who spoke and in what order.

The reviewer gives the decision a 2. Randall gives it a 0 and asks for
more context. Both judgments should remain visible on the same decision.

```rbel code=check-live
(set calls nil)
(define-function pretend (role evidence instructions model)
  (set calls (prepend calls role))
  (if (identical? role 'scheduler) '((reason "Maple minimizes walking."))
      (identical? role 'dan-person) '((preference "Whiteboard"))
      (identical? role 'alice-person) '((preference "Virtual if possible"))
      (identical? role 'chief) '((index 2) (reason "Cedar has the whiteboard despite the walk."))
      (identical? role 'reviewer)
        (do (if (or (record/get evidence 'model) (record/get evidence 'policy)
                    (record/get evidence 'plan)) (error 'unexpected-evidence))
            '((score 2) (reason "Valid tradeoff.") (preferences "yes")))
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

## Compare decisions with the same evidence

Two model names, two policies and two repetitions give eight trials.
The [comparison](live.rbel.md#repeat-with-the-same-evidence) reuses the
shortlist and feedback. Chief chooses eight times. Scheduler, Dan and
Alice each answer once. The identical outcomes need just one review,
bringing the total to twelve calls.

```rbel code=compare-check
(set calls nil)
(set report (scenarios/office/compare--chiefs '("one" "two") 2 pretend))
(scenarios/office/check--result 'repeat-only-chief-and-reviewer
  (list (length (record/get report 'trials)) (length calls)) '(8 12))
```

## Close Cedar

Chief still picks the second option. The new list now puts Oak there,
even though Chief’s scripted reason still mentions Cedar. The host
uses the index to identify the room. An index of 9 falls outside the
original list and must fail.

```rbel code=changes-check
(set remaining (filter scenarios/office/rooms (function (room) (not (identical? (second room) 'cedar)))))
(set changed (scenarios/office/open--round "Screen" "test" 'tradeoffs pretend
                    scenarios/office/floor-plan remaining))
(scenarios/office/check--result 'closed-room-cannot-be-selected
  (list (record/get (record/get (record/get changed 'decision) 'choice) 'room)
        (record/get (record/get changed 'feedback) 'randall)) '(oak "Screen"))
(scenarios/office/check--result 'invalid-index-stops-the-round
  (safe (scenarios/office/replay--round run "test" 'baseline
          (function (role evidence instructions model) '((index 9) (reason "Unlisted"))))) nil)
```

## Read the score counts

In the comparison report, each pair `(2 2)` means that the score 2
appeared twice for that combination of model and policy.

```rbel code=summary-check
(scenarios/office/check--result 'four-conditions-two-trials-each
  (map (record/get report 'summary) (function (row) (record/get row 'scores)))
  '(((2 2)) ((2 2)) ((2 2)) ((2 2))))
```

## Close every room

With no room to offer, the office should make no calls to `pretend`
and return no choice.

```rbel code=no-rooms
(set calls nil)
(set empty-office (scenarios/office/open--round "Either" "test" 'baseline pretend
                          scenarios/office/floor-plan nil))
(scenarios/office/check--result 'skip-model-choices-when-all-rooms-close
  (list calls (record/get (record/get empty-office 'decision) 'choice)) '(nil nil))
```

## Replay the round with Cedar closed

Replaying the changed round should preserve its shortlist. Chief alone
gets another turn.

```rbel code=custom-replay
(set calls nil)
(set rerun (scenarios/office/replay--round changed "test" 'baseline pretend))
(scenarios/office/check--result 'replay-keeps-cedar-closed
  (list (= (record/get changed 'shortlist) (record/get rerun 'shortlist)) calls)
  '(t (chief)))
```

## Distinguish a comment from a grade

Back on the original decision, “Good call” adds no grade. Adding
`+2,` makes the score explicit. The new grade should appear alongside
Randall’s earlier 0 and the reviewer’s 2.

```rbel code=reply-to-chief
(scenarios/office/check--result 'only-explicit-replies-grade
  (list (scenarios/office/reply--to-review review "Good call")
        (do (scenarios/office/reply--to-review review "+2, good call")
            (scenarios/office/compare--grades review)))
  '(nil ((randall 2 "good call") (randall 0 "Need more context") (reviewer 2 "Valid tradeoff."))))
```
