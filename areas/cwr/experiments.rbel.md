# Save an experiment and review it later

Use one new local SQLite file per experiment. The file belongs to the
operator. The blind view prevents accidental spoilers during review.
Anyone with direct file access can inspect it. Use simulated data only.

## Preserve saved evidence

The adapter stores data as JSON without evaluating saved text. Tag
symbols and lists to distinguish a room name from a person's words.

```rbel code=experiment-store
(namespace cwr)
(require "runtime.rbel.md")
(define-function pack (x)
  (if (not x) '(array)
      (string? x) x
      (identical? (type x) 'symbol) (list 'array "s" (symbol-to-text x))
      (integer? x) x
      (list? x) (prepend (prepend (map x pack) "l") 'array)
      (error 'unsupported-experiment-data)))
(define-function unpack (x)
  (if (or (not x) (string? x) (integer? x)) x
      (= (first x) "s") (text-to-symbol (second x))
      (= (first x) "l") (map (rest x) unpack)
      (error 'invalid-experiment-data)))
(define-function encode (x) (std/json/encode-tagged (pack x)))
(define-function arrays (value)
  (if (and (pair? value) (identical? (first value) 'array)) (map (rest value) arrays) value))
(define-function parse (text) (arrays (std/json/decode-tagged text)))
(define-function decode (text) (if text (unpack (parse text))))
```

## Ask the archive for one transaction

Send one named RBel call to the [adapter](adapters/review_store.py).
For example, `(next "review.sqlite")` returns a token and the saved
evidence, or `()` when the review is complete. The adapter passes saved
text through unchanged. Only the archive reader decodes that text.
SQLite case IDs come back as decimal text so even large IDs become
ordinary RBel integers.

```rbel code=experiment-transaction
(define-function store (path command args)
  (with (request (rbel/capability "write-call" (prepend (prepend args path) command))
         (process output input _) (subprocess/start nil nil 'inherit
                                   "python3" "-B" "-m" "areas.cwr.adapters.review_store"))
    (rbel/write-text request input)
    (rbel/write-text (list \lf) input)
    (bel/cls input)
    (let line (subprocess/read-line output nil)
      (subprocess/wait process)
      (bel/cls output)
      (unless line (error 'experiment-store-failed))
      (let result (rbel/capability "read-value" line)
        (if (identical? result 'empty-list) nil
            (and (pair? result) (= (first result) "error")) (error (second result))
            result)))))
```

## Run each condition with the same inputs

The caller supplies the decision and independent evaluation functions.
Save each complete trial before starting the next. An interrupted run
leaves the completed cases available for inspection.

```rbel code=experiment-run
(define-function once--per-outcome (evaluate)
  (let seen nil
    (function (packet)
      (let prior (get packet seen)
        (if prior (second prior)
          (let assessment (evaluate packet)
            (bel/push (list packet assessment) seen)
            assessment))))))
(export once--per-outcome)
(define-function save--case (path item grader rubric evaluate)
  (with (evidence (record/get item 'evidence)
          metadata (record/with item 'evidence nil)
          assessment (evaluate evidence))
    (if (and assessment (not (cwp/score? (record/get assessment 'score)))) (error 'invalid-score))
    (rbel/integer/from-text
      (store path "add" (list (encode evidence) (encode metadata)
        (encode (list grader rubric assessment)))))))
(export save--case)
(define-function run--experiment (path experiment decide evaluate)
  (store path "create" (list (encode experiment)))
  (bel/with (i 1 assess (once--per-outcome evaluate))
    (while (<= i (record/get experiment 'repetitions))
      (map (record/get experiment 'conditions)
        (function (condition)
          (save--case path (cwp/define--case condition i 'ordinary (decide condition i))
            (record/get experiment 'reviewer) (record/get experiment 'rubric) assess)))
      (set i (+ 1 i))))
  path)
(export run--experiment)

(define-function grade (key entry (optional experiment-rubric))
  (let (grader rubric assessment) (decode entry)
    (if assessment
      (record/with (cwp/define--grade key 1 grader (record/get assessment 'score)
                     (record/get assessment 'reason) (or experiment-rubric rubric)) 'assessment assessment))))
(define-function read--experiment (path)
  (with ((definition saved) (store path "archive" nil)
         rows (unless (identical? saved 'empty-list) saved)
         experiment (decode definition))
    (record/create 'definition experiment
      'cases (map rows (function ((id evidence metadata answer reviews))
        (let key (rbel/integer/from-text id)
          (record/with (decode metadata) 'id key 'evidence (decode evidence)
            'human (if answer (grade key answer (record/get experiment 'rubric)))
            'reviews (map reviews (function (entry) (grade key entry))))))))))
(export read--experiment)
(define-function regrade--experiment (path grader rubric evaluate)
  (let assess (once--per-outcome evaluate)
    (map (record/get (read--experiment path) 'cases)
      (function (item)
        (let assessment (assess (record/get item 'evidence))
          (if (not (cwp/score? (record/get assessment 'score))) (error 'invalid-score))
          (store path "regrade" (list (record/get item 'id)
            (encode (list grader rubric assessment)))))))))
(export regrade--experiment)
```

## One blind review per archive

Start explicitly. Continue with next after a restart. An opaque token
ties the reply to the displayed case even if a command is repeated.
Human answers inherit the experiment rubric when the archive is read.
Independent reviews retain the rubric recorded with each assessment.

```rbel code=blind-batch
(define-function next--case (path (optional start))
  (let packet (store path (if start "start" "next") nil)
    (if packet (record/create 'token (first packet) 'evidence (decode (second packet))))))
(export next--case)
(define-function answer--case (path packet reviewer score (optional reason))
  (if (and score (not (cwp/score? score))) (error 'invalid-score))
  (store path "answer" (list (record/get packet 'token)
    (encode (list reviewer nil (if score (record/create 'score score 'reason reason)))))))
(export answer--case)
```

## Where did the reviewer miss a regret?

Compare the first independent review with the human judgment once
per distinct outcome and context in each group. Repeated trials retain
their individual records in the condition report. Use all
human regrets as the denominator. A missing or ungradable review never
counts as agreement. Keep original work and planted mistakes separate.

```rbel code=compare-reviewers
(define-function classify (item)
  (with (human (record/get (record/get item 'human) 'score)
          ai (record/get (first (record/get item 'reviews)) 'score)
          comparable (and human ai (not (= human 0)) (not (= ai 0))))
    (record/create 'id (record/get item 'id) 'human human 'ai ai
      'regret (and human (< human 0))
      'missed (and comparable (< human 0) (> ai 0))
      'reverse (and comparable (> human 0) (< ai 0))
      'severe (or (= human -3) (= ai -3))
      'missing (or (not human) (not ai))
      'ungradable (or (= human 0) (= ai 0))
      'gap (if comparable (abs (- human ai))))))
(define-function compare--group (items origin)
  (with (rows (map (filter items (function (item) (identical? origin (record/get item 'origin)))) classify)
          ids (function (key) (map (filter rows (function (row) (record/get row key)))
                            (function (row) (record/get row 'id)))))
    (record/create 'missed-regrets (length (ids 'missed)) 'regrets (length (ids 'regret))
      'missed (ids 'missed) 'severe (ids 'severe) 'reverse (ids 'reverse)
      'ungradable (ids 'ungradable) 'missing (ids 'missing) 'scores rows)))
(define-function compare--reviews (archive)
  (let items (bel/dedup (record/get archive 'cases)
               (function (a b) (and (= (record/get a 'origin) (record/get b 'origin))
                              (= (record/get a 'evidence) (record/get b 'evidence)))))
    (record/create 'ordinary (compare--group items 'ordinary)
                   'flawed (compare--group items 'flawed))))
(export compare--reviews)
```

## Compare instructions

Group ordinary cases by condition. Keep scores in trial order so the
reader can distinguish explicit zeroes from skipped judgments and
compare paired decisions across conditions.

```rbel code=compare-conditions
(define-function compare--conditions (archive)
  (map (record/get (record/get archive 'definition) 'conditions)
    (function (condition)
      (let rows (filter (record/get archive 'cases)
                  (function (item)
                    (and (identical? (record/get item 'origin) 'ordinary)
                         (= condition (record/get item 'condition)))))
        (record/create 'condition condition
          'trials (map rows (function (item)
            (let result (classify item)
              (list (record/get item 'repetition) (record/get item 'id)
                    (record/get result 'human) (record/get result 'ai)))))
          'missed-regrets (record/get (compare--group rows 'ordinary) 'missed-regrets))))))
(export compare--conditions)
```
