# Try the writing grader

Run `grade--writing` through an in-memory Coworker Runtime ([[CWR]]) and print
the recorded outcome. The default passage contains two active voice sentences.
Set `WRITING_GRADE_TEXT` to grade different text; Codex sends that text to its
configured model provider.

From the repository root, run:

```sh
./coworkers/bin/rbel projects/writing-graders/grade-writing-live.rbel.md
```

Create a graph with the writing grader and grants to request, execute, and read
the action. The graph exists only for this run.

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
```

Request a grade, run the invocation, and print the outcome. The check fails if
the action does not complete successfully.

```rbel code=live-invocation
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
