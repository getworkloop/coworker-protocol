# Check active voice grades against examples

Compare the grader's active voice scores with six [labeled examples](active-voice-samples.rbel.md),
one for each grade from +3 to -3 except 0. Codex grades each passage in a
separate thread. The check prints each expected score, actual score, and reason,
then fails if any score differs. The expected scores are not sent to the model.

From the repository root, run:

```sh
./coworkers/bin/rbel projects/writing-graders/active-voice-samples-live.rbel.md
```

The passages go to the configured Codex provider. A passing run shows agreement
on these examples; it does not establish accuracy on other writing.

```rbel code=compare
(load "grade-writing-codex.rbel.md")
(load "active-voice-samples.rbel.md")
```

For each passage, ask the model for a grade and compare its score with the
label. Continue through all six so a mismatch does not hide later results.

```rbel code=compare-samples
(def writing/check-samples (samples)
  (if (no samples) nil
      (withs (sample (car samples)
              expected (car sample)
              actual (writing/model-grade 'sample (cadr sample))
              score (std/field actual 'score)
              mismatch (no (= score expected)))
        (rbel/write-text (prs (list (list 'expected expected) (list 'actual score)
                                   (list 'reason (std/field actual 'reason)))) rbel/stdout)
        (rbel/write-text (list \lf) rbel/stdout)
        (or (writing/check-samples (cdr samples)) mismatch))))
```

After the comparisons, close the Codex process and report whether every score
matched.

```rbel code=finish-comparison
(set writing/sample-mismatch (writing/check-samples writing/voice-samples))
(codex/shutdown)
(if writing/sample-mismatch (err 'writing-sample-mismatch))
'writing-samples-passed
```
