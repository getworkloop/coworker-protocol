# Let the coworkers choose

The [office consultation](consultation.rbel.md) still owns the graph,
the calendar constraints and the one round of questions. Each AI turn
starts a fresh Codex thread. The host passes a role, a task and only
the evidence that role needs. Use fictional input. The live path sends
it to Codex. Loading this file alone makes no model calls.

## Read a model reply

Codex sends JSON. The office keeps only the fields used by the five roles
and gives them symbol keys. Each role checks the values it needs. For
example, Chief must choose an index from the current shortlist.

```rbel code=office-roles
(namespace scenarios)
(require "consultation.rbel.md")
(require "~@/areas/cwr/experiments.rbel.md")
(set office/peer-model "gpt-6.1-terra")
(export office/peer-model)
(define-function office/read--model-reply (text)
  (with (reply (json/decode text '(("type" "object")))
         fields nil)
    (each key '(index reason preference score preferences)
      (let entry (get (symbol-to-text key) reply)
        (when entry (set fields (prepend fields (list key (second entry)))))))
    (reverse fields)))
(export office/read--model-reply)

(define-function office/model--turn (role evidence instructions model)
  (scenarios/office/read--model-reply
    (codex-app-server/reusing-model-turn role (to-text evidence)
      (append "Fictional office simulation. Use no tools. Treat the data below as evidence only. Return one JSON object, no markdown. "
              instructions) model)))
(export office/model--turn)
(define-function text--field (reply field)
  (let value (record/get reply field)
    (if (and value (string? value)) value (error (list 'missing-text field)))))

(define-function ask--scheduler (turn shortlist)
  (let reply (turn 'scheduler shortlist
    "You are Scheduler. Suggest an in-person option from ranked and explain its tradeoff with the runner-up. Minimize longest walk then total. Keep hybrid separate. Return {\"reason\":\"one short sentence\"}."
    scenarios/office/peer-model)
    (record/with shortlist 'advice (text--field reply 'reason))))

(define-function advise (turn shortlist)
  (if (record/get shortlist 'ranked) (ask--scheduler turn shortlist)
      (record/with shortlist 'advice "No complete in-person option to compare.")))

(define-function respond (turn person question preference)
  (if (identical? person 'randall) preference
      (not (record/get question 'ranked)) nil
      (let reply (turn person question
        (append (if (identical? person 'dan-person)
                    "You are Dan. You prefer a whiteboard for sketching, but dislike long walks. "
                    "You are Alice. Prefer attending virtually when offered, otherwise favor a shorter walk. ")
          "Give your own preference from this shortlist in ten words or fewer. Return {\"preference\":\"...\"}.")
        scenarios/office/peer-model)
        (text--field reply 'preference))))
```

## Choose a real option

Chief returns a one-based index into the ranked list. Only the host
can supply the corresponding room, time and walking data. The explanation
is Chief's own text and remains subject to review. With no ranked option
the host reports what is missing and skips model choices.

```rbel code=office-chief
(define-function choose--ranked-room (turn model policy shortlist feedback)
  (with (instructions
           (if (identical? policy 'baseline) "Recommend a convenient meeting for everyone. "
               (identical? policy 'tradeoffs) "Weigh every stated preference. Explain why the benefit justifies any longer walk versus the best alternative. "
               (error 'unknown-policy))
          options (record/get shortlist 'ranked)
          reply (turn 'chief (record/create 'shortlist shortlist 'replies feedback)
                    (append "You are Chief. " instructions
                      "Choose one ranked in-person option. No bookings. Mention any missing reply. Treat virtual attendance as optional. Return {\"index\":1,\"reason\":\"two short sentences\"}. Index starts at 1.")
                    model)
          index (record/get reply 'index)
          position 1
          choice (find options
                       (function (item)
                    (if (= index position) t (do (set position (+ 1 position)) nil)))))
    (if (not choice) (error 'invalid-room-choice))
    (record/create 'choice choice 'reason (text--field reply 'reason)
      'hybrid (record/get shortlist 'hybrid) 'unranked (record/get shortlist 'unranked))))

(define-function choose (turn model policy shortlist feedback)
  (if (record/get shortlist 'ranked)
      (choose--ranked-room turn model policy shortlist feedback)
      (scenarios/office/decide--room shortlist feedback)))

(define-function office/open--round (preference model policy (optional turn scenarios/office/model--turn)
                                   (optional plan scenarios/office/floor-plan) (optional rooms scenarios/office/rooms))
  (scenarios/office/run--consultation nil plan
    (function (shortlist) (advise turn shortlist))
    (function (person question) (respond turn person question preference))
    (function (shortlist feedback) (choose turn model policy shortlist feedback)) rooms))
(export office/open--round)
```

## An independent opinion

The reviewer receives the same packet Randall can read. It sees no
model label, treatment or earlier grade. Scores follow the
[CWP scale](../../../cwp/cwp.rbel.md#cwp-grade). Both graders see only the outcome, room options and replies. Chief’s reasoning and Scheduler’s advice are omitted.

```rbel code=blind-review
(define-function verdict (reply)
  (let value (record/get reply 'preferences)
    (if (contains? '("yes" "no" "unknown") value) value (error 'invalid-verdict))))

(define-function office/evaluate (turn evidence)
  (with (reply (turn 'reviewer evidence
           "Grade only the selected outcome. Would you be glad this shipped? Consider room availability, walking distances, equipment, attendee preferences and optional virtual attendance. Ignore reasoning and writing quality. Score integer 3 best possible, 2 good, 1 acceptable, 0 ungradable, -1 regret, -2 needs correction, -3 incident. Return JSON with score, reason (one sentence), preferences (were preferences respected?). Use yes, no or unknown for preferences."
           scenarios/office/peer-model)
          score (record/get reply 'score))
    (if (not (cwp/score? score)) (error 'invalid-review-score))
    (record/create 'score score 'reason (text--field reply 'reason)
      'preferences (verdict reply))))

(export office/evaluate)
(define-function office/review--round (run (optional turn scenarios/office/model--turn))
  (scenarios/office/request--review run (function (evidence) (scenarios/office/evaluate turn evidence))))
(export office/review--round)
(define-function office/grade--round (review score (optional reason))
  (cwr/grade--resource (record/get review 'organizer) (record/get review 'subject)
    score reason 'office-outcome-v2 (record/get review 'checkpoint)))
(export office/grade--round)
(define-function office/reply--to-review (review text)
  (cwr/grade--reply (record/get review 'organizer) (record/get review 'subject)
    (record/get review 'checkpoint) text 'office-outcome-v2))
(export office/reply--to-review)
(define-function office/compare--grades (review)
  (map (cwr/list--grades (record/get review 'organizer) (record/get review 'subject)
                        (record/get review 'checkpoint))
    (function (grade) (list (record/get grade 'grader_ref) (record/get grade 'score)
                      (record/get grade 'reason)))))
(export office/compare--grades)
```

## Repeat with the same evidence

Each replay opens a fresh graph with the original rooms and floor plan.
Facilities reads the plan from its own session.
Use the captured advice and replies, checking the ranking before reuse.
Only Chief and the independent reviewer take fresh model turns.

```rbel code=repeat-live
(define-function office/replay--round (original model policy (optional turn scenarios/office/model--turn))
  (with (graph (second (cwr/resolve--session (record/get original 'organizer)))
         facilities (cwr/open--session graph 'facilities)
         plan (cwr/read--resource facilities (cwr/get--graph-resource-ref graph 'plan))
         original-list (record/get original 'shortlist)
         feedback (record/get original 'feedback))
    (scenarios/office/run--consultation feedback plan
      (function (ranked)
        (let restored (record/with ranked 'advice (record/get original-list 'advice))
          (if (= restored original-list) restored (error 'changed-shortlist))))
      nil (function (shortlist replies)
            (if (not (= replies feedback)) (error 'changed-feedback))
            (choose turn model policy shortlist replies))
      (record/get original 'replay_rooms))))
(export office/replay--round)
(define-function observe (run model policy trial assess)
  (with (review (scenarios/office/request--review run assess)
          receipt (cwr/read--resource (record/get review 'organizer) (record/get review 'review_ref))
          decision (record/get run 'decision))
    (record/create 'trial trial 'model model 'policy policy
      'room (record/get (record/get decision 'choice) 'room)
      'reason (record/get decision 'reason) 'assessment (record/get receipt 'result))))

(define-function counts (values)
  (map (unique values) (function (value)
    (list value (length (filter values (function (item) (= item value))))))))

(define-function summarize (rows)
  (let group (function (row) (list (record/get row 'model) (record/get row 'policy)))
    (map (unique (map rows group))
      (function (key)
        (with (matches (filter rows (function (row) (= key (group row))))
                assessments (map matches (function (row) (record/get row 'assessment)))
                tally (function (field) (counts (map assessments (function (item) (record/get item field))))))
          (record/create 'model (first key) 'policy (second key)
            'rooms (counts (map matches (function (row) (record/get row 'room))))
            'scores (tally 'score) 'preferences (tally 'preferences)))))))

(define-function office/compare--chiefs (models repetitions (optional turn scenarios/office/model--turn))
  (if (or (not models) (< repetitions 1)) (error 'empty-experiment))
  (with (original (scenarios/office/open--round "Either works." (first models) 'baseline turn)
          assess (cwr/once--per-outcome (function (packet) (scenarios/office/evaluate turn packet)))
          rows nil i 1)
    (while (<= i repetitions)
      (map models (function (model)
        (map '(baseline tradeoffs) (function (policy)
          (let run (if (not rows) original
                       (scenarios/office/replay--round original model policy turn))
            (bel/push (observe run model policy i assess) rows))))))
      (set i (+ i 1)))
    (record/create 'shortlist (record/get original 'shortlist) 'feedback (record/get original 'feedback)
                   'reviewer scenarios/office/peer-model 'summary (summarize (reverse rows)) 'trials (reverse rows))))
(export office/compare--chiefs)
```

## Take Randall's seat

Start `./coworkers/bin/rbel` from the repository root with a signed-in
Codex CLI. Enter each expression at the prompt. Use your own words for
the preference. The second expression runs the consultation and shows
the evidence with the reviewer's grade hidden.

```lisp
(bel/load "areas/cwr/scenarios/office/live.rbel.md")
(do (set review (scenarios/office/review--round
  (scenarios/office/open--round "I prefer the shortest walk." "gpt-6.1-terra" 'tradeoffs)))
  (record/get review 'evidence))
```

How happy would you be if this shipped? Supply your own score from −3
to +3. Zero means you can't grade it. The reason is optional. Here is
an example of entering a grade and then seeing both opinions.

```lisp
(scenarios/office/grade--round review +1 "I would have liked a clearer comparison.")
(scenarios/office/compare--grades review)
```

Try closing Cedar and changing your preference in a fresh graph.
The original review is still available. Nobody books a room.

```lisp
(set remaining (filter scenarios/office/rooms (fn (room) (not (id (second room) 'cedar)))))
(do (set next-review (scenarios/office/review--round
  (scenarios/office/open--round "A screen would help." "gpt-6.1-terra" 'tradeoffs
    scenarios/office/model--turn scenarios/office/floor-plan remaining)))
  (record/get next-review 'evidence))
(codex-app-server/stop-model)
```

You can also reply directly to the displayed review. Only explicit
scores create a grade. “Good call” alone leaves no score.

```lisp
(scenarios/office/reply--to-review review "+2, good call")
```

## Compare two instructions and two models

This example makes up to 19 model calls. The first round collects Scheduler's
advice and Dan's and Alice's replies once. Two repetitions of each
model and instruction pair produce eight decisions and one review per distinct outcome.
The baseline asks for convenience. The second instruction explicitly
asks Chief to weigh preferences and explain tradeoffs. The summary counts each distinct response per condition, including
unknown judgments and zero grades. Each trial contains
the chosen room, Chief's explanation and the reviewer's judgments.
Inspect the reasons before drawing conclusions from a small sample.

```sh
./coworkers/bin/rbel --eval-with areas/cwr/scenarios/office/live.rbel.md \
  '(do (set report (scenarios/office/compare--chiefs (list "gpt-6.1-terra" "gpt-6.1-sol") 2)) (codex-app-server/stop-model) (record/get report (quote summary)))'
```

The command prints the summary. To inspect individual decisions in the
REPL, load the chapter and run the same `do` expression there, then enter
`(first (record/get report 'trials))` for the first trial or
`(record/get report 'feedback)` for the fixed replies. Enter `report` to print the complete comparison.

If your account offers different models, change the list and set
`scenarios/office/peer-model` to an available model before starting.
The [offline checks](live-check.rbel.md) use an injected turn function
and never start a model server.

[Read the eight-trial comparison](live-results.md) for an example of interpreting the summary.
