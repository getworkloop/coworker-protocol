# Generate two jobs from one script

This experiment runs the same source checks on two hosts. Change the
runner list to add a job. The names exercise YAML quoting and the script
keeps its final line feed. Only the test harness consumes this workflow.

```rbel code=jobs
(set hosts '(("linux" "ubuntu-latest" "true")
             ("mac" "macos-latest" "Build: \"native\"")))

(set checks "python3 projects/bel-source-completion/check-source.py
python3 -m unittest discover -s projects/bel-source-completion -p 'test_compare*.py'
")

(define-function source-job ((key runner label))
  (list key
    (list
      (list "name" label)
      (list "runs-on" runner)
      (list "steps"
        (list
          '(("uses" "actions/checkout@d23441a48e516b6c34aea4fa41551a30e30af803")
             ("with" (("persist-credentials" false))))
          (list
            '("name" "Check published Bel source")
            (list "run" checks)))))))

(set workflow
  (list
    '("name" "Generated checks")
    '("on" (("pull_request" null)))
    '("permissions" (("contents" "read")))
    (list "jobs" (map hosts source-job))))

(set written (rbel/write-text (std/yaml/encode workflow) rbel/stdout))
```
