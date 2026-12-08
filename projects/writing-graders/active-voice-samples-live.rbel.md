# Compare the grader with the active voice samples

Run this from the repository root with `./coworkers/bin/rbel
projects/writing-graders/active-voice-samples-live.rbel.md`. The six public
samples are sent to the configured Codex provider in separate threads. Expected
labels stay outside the model input. A mismatch fails the check after all six
grades have been printed.

```rbel code=compare
(load "grade-writing-codex.rbel.md")
(load "active-voice-samples.rbel.md")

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

(set writing/sample-mismatch (writing/check-samples writing/voice-samples))
(codex/shutdown)
(if writing/sample-mismatch (err 'writing-sample-mismatch))
'writing-samples-passed
```
