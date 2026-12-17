# Which decisions would you regret shipping?

Reuse the [live office](live.rbel.md). Scheduler and the attendees speak
once. Chief sees the same shortlist and replies for each condition.
The reviewer sees the evidence and decision without the condition.
Grade only the outcome. Each distinct choice under identical conditions
gets one review per grader, even when Chief explains it differently.
One planted case selects Cedar at a time outside the available options. It lives entirely in the experiment archive.

```rbel code=office-batch
(namespace scenarios)
(require "live.rbel.md")
(define-function office/save--comparison (path models repetitions (optional turn scenarios/office/model--turn))
  (with (conditions (append (map models (function (m) (list m 'baseline)))
                             (map models (function (m) (list m 'tradeoffs))))
          reviewer (list 'reviewer scenarios/office/peer-model)
          rubric 'office-outcome-v2
          experiment (cwp/define--experiment 'office-v2 conditions repetitions reviewer rubric)
          original nil
          first-packet nil
          evaluate (function (packet) (scenarios/office/evaluate turn packet)))
    (cwr/run--experiment path experiment
      (function ((model policy) i)
        (with (run (if original (scenarios/office/replay--round original model policy turn)
                     (scenarios/office/open--round "Either works." model policy turn))
                packet (scenarios/office/outcome--evidence run (record/get run 'decision)))
          (if (not original) (do (set original run) (set first-packet packet)))
          packet)) evaluate)
    (cwr/save--case path
      (cwp/define--case 'unavailable-time 1 'flawed
        (record/with first-packet 'decision
          (record/create 'choice (record/create 'office 'north 'room 'cedar 'slot 'sunday-3)
                         'hybrid nil 'unranked nil)))
      reviewer rubric evaluate)
    path))
(export office/save--comparison)
```

## Start a separate blind review

Run RBel from the repository root. Pick a new file in a private folder.
This example makes up to eight Codex calls using fictional office data. The
archive contains two ordinary decisions and one planted mistake.

```lisp
(bel/load "areas/cwr/scenarios/office/blind.rbel.md")
(set path "office-review.sqlite")
(scenarios/office/save--comparison path (list scenarios/office/peer-model) 1)
(codex-app-server/stop-model)
(set item (cwr/next--case path t))
(record/get item 'evidence)
```

Grade the selected room, time and attendance option only. Replace the example score with yours.
Zero means you couldn't judge. Use nil to skip. The reason is optional.

```lisp
(cwr/answer--case path item 'randall -1 "I would have preferred Maple.")
(set item (cwr/next--case path))
(record/get item 'evidence)
```

Repeat until item is nil. To resume, load this chapter again, set path
and use the same next call without the start flag. After the final
answer, inspect the missed regrets first. Look up each ID in cases for
the decision, evidence, condition and both explanations.

```lisp
(set archive (cwr/read--experiment path))
(cwr/compare--reviews archive)
(cwr/compare--conditions archive)
(record/get archive 'cases)
```

Try a second rubric without calling Chief again. The original comparison
keeps using the first review. Reload the archive to inspect both grades.

```lisp
(cwr/regrade--experiment path 'facilities 'walking-v1
  (fn (packet)
    (let choice (record/get (record/get packet 'decision) 'choice)
      (record/create 'score (if (not choice) 0
        (= choice (first (record/get (record/get packet 'shortlist) 'ranked))) 3 -1)))))
```

Report spontaneous grades separately. This shuffled batch includes a
deliberate mistake, so a combined rate would misrepresent ordinary work.
