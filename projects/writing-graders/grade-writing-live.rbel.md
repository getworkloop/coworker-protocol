# Try the writing grader

Run this from the repository root with `./coworkers/bin/rbel
projects/writing-graders/grade-writing-live.rbel.md`. It sends this public
example to the configured Codex model and prints the recorded CWR outcome.
Set `WRITING_GRADE_TEXT` to grade different text. The model provider receives
the text; use material appropriate to that provider.

```rbel code=live
(load "../../areas/cwr/runtime.rbel.md")
(load "../../areas/cwr/adapters/software.rbel.md")
(load "grade-writing-codex.rbel.md")
(set writing/live-setup
  '((ref writing-live) (runtime_ref writing-live-runtime) (owner_ref coworker)
    (parameters nil)
    (grants ((read coworker (read-resource)) (grade coworker (grade--writing))
             (execute coworker (execute--invocation complete--invocation))))
    (execution_grants (((coworker coworker/integration/software) (execute))))))
(set writing/live-graph
  (cwr/create-graph writing/pack writing/live-setup
    (list (list 'cwr/adapters/software 'action cwr/adapters/software))))
(set writing/live-session
  (cwr/open-session 'writing-live-runtime writing/live-graph 'coworker 'coworker/integration/software))
(set writing/live-invocation
  (cwr/request-invocation writing/live-session 'coworker 'grade--writing
    (list '(request_id "live-writing-grade")
          (list 'input (list (list 'text (or (rbel/getenv "WRITING_GRADE_TEXT")
                "The team shipped the release. The designer wrote the guide."))))) '(grade)))
(set writing/live-outcome (cwr/run-invocation writing/live-session writing/live-invocation '(execute)))
(set writing/live-data (std/field (cwr/read-resource writing/live-session writing/live-outcome 'latest '(read)) 'data))
(rbel/write-text (prs writing/live-data) rbel/stdout)
(rbel/write-text "\n" rbel/stdout)
(codex/shutdown)
(if (no (= 200 (std/field writing/live-data 'status_code))) (err 'writing-grade-failed))
```
