# Check the writing grade action

This check calls `grade--writing` through the Coworker Runtime ([[CWR]])
using a substitute grader. It verifies that the action records active, passive,
and ungradable results, rejects invalid grades, and does not repeat completed
work. It does not measure model accuracy or contact a model provider.

Run it from the repository root with:

```sh
./coworkers/bin/rbel projects/writing-graders/grade-writing-check.rbel.md
```

The substitute returns a fixed result for each passage. The call count lets the
check detect an invocation that runs twice.

```rbel code=check-setup
(load "../../areas/cwr/runtime.rbel.md")
(load "../../areas/cwr/adapters/software.rbel.md")
(load "grade-writing.rbel.md")

(set writing/test-calls 0)
(def writing/model-grade (invocation text)
  (set writing/test-calls (+ writing/test-calls 1))
  (if (= text "The team shipped it.")
      '((score 3) (confidence 1) (reason "All active."))
      (= text "It was shipped.")
      '((score -3) (confidence 1) (reason "None active."))
      '((score 0) (confidence 1) (reason "Ungradable."))))
```

Create an in-memory graph with grants to request the action, run it, and read
its recorded outcome. The helper checks the result and then reads the completed
invocation again through `cwr/run-invocation`.

```rbel code=check-graph
(set writing/check-setup
  '((ref writing-check) (runtime_ref writing-runtime) (owner_ref coworker)
    (parameters nil)
    (grants ((read coworker (read-resource)) (grade coworker (grade--writing))
             (execute coworker (execute--invocation complete--invocation))))
    (execution_grants (((coworker coworker/integration/software) (execute))))))
(set writing/check-graph
  (cwr/create-graph writing/pack writing/check-setup
    (list (list 'cwr/adapters/software 'action cwr/adapters/software))))
(set writing/check-session
  (cwr/open-session 'writing-runtime writing/check-graph 'coworker 'coworker/integration/software))

(def writing/check-one (request text expected)
  (withs (invocation (cwr/request-invocation writing/check-session 'coworker 'grade--writing
                        (list (list 'request_id request) (list 'input (list (list 'text text)))) '(grade))
          outcome (cwr/run-invocation writing/check-session invocation '(execute))
          data (std/field (cwr/read-resource writing/check-session outcome 'latest '(read)) 'data)
          result (std/field data 'result))
    (if (no (and (= 200 (std/field data 'status_code))
                 (= expected (std/field (car (std/field result 'grades)) 'score))
                 (writing/output-valid nil result)))
        (err 'wrong-writing-grade))
    (if (no (= outcome (cwr/run-invocation writing/check-session invocation '(execute))))
        (err 'writing-action-repeated))))
```

The three passages exercise the action contract. Invalid scores and confidence
values must fail validation; a JSON decimal confidence must pass.

```rbel code=check-results
(writing/check-one "one" "The team shipped it." 3)
(writing/check-one "two" "It was shipped." -3)
(writing/check-one "three" "Title" 0)
(if (no (= writing/test-calls 3)) (err 'unexpected-model-call-count))
(if (writing/output-valid nil '((grades (((dimension "active voice") (score 4) (confidence 1) (reason "bad"))))))
    (err 'accepted-invalid-score))
(if (writing/output-valid nil '((grades (((dimension "active voice") (score 1) (confidence 2) (reason "bad"))))))
    (err 'accepted-invalid-confidence))
(if (no (writing/grade-valid (list '(score 1) (list 'confidence (json/decode "0.85")) '(reason "ok"))))
    (err 'rejected-valid-decimal-confidence))
'writing-grade-check-passed
```
