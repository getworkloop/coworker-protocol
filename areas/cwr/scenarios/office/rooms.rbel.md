# Maple or Cedar?

Randall asks Chief for a convenient meeting. [Facilities](facilities.rbel.md)
compares routes privately. [Chief](consultation.rbel.md) asks each person
about the same shortlist once. This run ends with a recommendation.

```rbel code=office-decision
(require "consultation.rbel.md")
(set run (scenarios/office/run--consultation
  '((randall pass) (dan-person whiteboard) (alice-person virtual))))
(record/get run 'decision)
```

> **Chief** — North office, Tuesday at 10. Maple keeps everyone's walk
> to four minutes or less, with twelve minutes total. Cedar cuts the
> total to ten but someone walks eight. I'd choose Cedar for Dan's
> whiteboard. Alice asked to join virtually and has that option.

Oak ties Cedar on the longest walk and loses on total time. The booth
is too small. The lounge is free only when the group cannot meet.
Friday stays unranked. Nobody has reserved anything.

```rbel code=check-room-choice
(set shortlist (record/get run 'shortlist))
(set decision (record/get run 'decision))
(set chief (record/get run 'chief))
(set graph (second (cwr/resolve--session chief)))
(define-function compare--walks (list-of-rooms)
  (map list-of-rooms (function (x) (list (record/get x 'room) (record/get x 'longest) (record/get x 'total)))))
(set ordered (compare--walks (record/get shortlist 'ranked)))
(scenarios/office/check--result 'maple-wins-and-cedar-breaks-the-tie
  ordered '((maple 4 12) (cedar 8 10) (oak 8 21)))
(scenarios/office/check--result 'friday-stays-unranked
  (map (record/get shortlist 'unranked) (function (x) (record/get x 'slot))) '(friday-3))
(scenarios/office/check--result 'cedar-wins-after-feedback
  (list (record/get (record/get decision 'choice) 'room)
        (record/get (record/get decision 'runner_up) 'room)
        (record/get decision 'virtual_requests) (record/get decision 'hybrid))
  '(cedar maple (alice-person) (((office north) (room cedar) (slot tuesday-10) (may_join_virtually (alice-person))))))
(scenarios/office/check--result 'opt-in-and-strict-threshold
  (list (scenarios/office/offer--virtual 5 '(t 5))
        (scenarios/office/offer--virtual 6 '(nil 5))
        (scenarios/office/offer--virtual nil '(t 5))) '(nil nil nil))
(scenarios/office/check--result 'only-facilities-can-read-starts
  (map '(chief scheduler randall) (function (person)
    (safe (cwr/read--resource (cwr/open--session graph person) (cwr/get--graph-resource-ref graph 'plan)))))
  '(nil nil nil))
(define-function inspect--requests (office)
  (let requests (third (cwr/get--graph-state office))
    (list (length (filter requests (function (item) (identical? (first (first item)) 'share--preference))))
          (filter requests (function (item) (contains? '(book--meeting reserve--room) (first (first item))))))))
(scenarios/office/check--result 'ask-once-and-never-book (inspect--requests graph) '(3 nil))
```

## Grade two decisions independently

Chief grades the ordering against known routes. Randall can give his
own judgment on the recommendation without seeing private locations.

```rbel code=two-grades
(set ranking-grade (cwr/grade--resource chief (record/get run 'ranking)
  (if (= ordered '((maple 4 12) (cedar 8 10) (oak 8 21))) +3 -2) nil 'walking-v1))
(set choice-grade (cwr/grade--resource (record/get run 'organizer)
  (record/get run 'recommendation) +2 "The whiteboard makes the longer walk worthwhile."))
(scenarios/office/check--result 'separate-grades
  (map (list ranking-grade choice-grade)
    (function (ref) (record/get (cwr/read--resource chief ref) 'score))) '(3 2))
```

## If Alice stays silent

Chief still recommends Maple, reports the gap and leaves Alice's choice
open. When every starting point is unknown, there is no walking winner.

```rbel code=missing-information
(set quiet (scenarios/office/run--consultation '((randall pass) (dan-person pass))))
(set fallback (record/get quiet 'decision))
(scenarios/office/check--result 'silence-is-not-consent
  (list (record/get (record/get fallback 'choice) 'room) (record/get fallback 'missing_replies)
        (record/get fallback 'virtual_requests)
        (inspect--requests (second (cwr/resolve--session (record/get quiet 'chief)))))
  '(maple (alice-person) nil (3 nil)))
(set unknown
  (scenarios/office/decide--room
    (scenarios/office/rank--rooms (scenarios/office/assess--rooms
      (record/with scenarios/office/floor-plan 'locations nil)
      scenarios/office/calendars scenarios/office/rooms)) nil))
(scenarios/office/check--result 'unknown-walks-never-count-as-zero
  (list (record/get unknown 'choice) (record/get unknown 'reason)
        (length (record/get unknown 'unranked)) (record/get unknown 'hybrid))
  '(nil "Walking information is missing." 4 nil))
```
