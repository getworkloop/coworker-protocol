# RBel CI

RBel CI helps developers see the effects of a change while the work is
still fresh. When we choose which checks to run and when to run them,
we prioritize a fast development feedback loop first, correctness second,
and runtime performance third.

## Generate or check

Run this document from the repository root. With no arguments it writes
`.github/workflows/rbel-tests.yml` and `infra/github/ci.json`. Only
`--check` selects a read-only comparison. Reject other arguments before
starting the renderer.

```rbel code=mode
(set ci/mode
  (if (no rbel/args) "generate"
      (= rbel/args '("--check")) "check"
      (err "Usage: rbel config/ci.rbel.md [--check]")))
```

## Workflow and job names

GitHub reports a workflow name and a display name for each job. The performance
runner looks for all three under this workflow. The GitHub ruleset requires
only the job with ID `native-tests`. Keep those policies separate when editing
the names below.

```rbel code=names
(set ci/names
  '(("workflow" "RBel tests")
    ("jobs" (("terraform" "GitHub Terraform configuration")
             ("native-tests" "Native tests and compiler fingerprint")
             ("reference-behavior" "Bel reference behavior")))))
```

The job IDs connect the workflow to its consumers. The names are strings,
including when a name happens to look like a YAML boolean. Check IDs before
building the JSON schema so a repeated key can still be identified.

```rbel code=validate
(def ci/check-jobs (jobs seen)
  (if (no jobs) t
      (let job (car jobs)
        (if (no (pair job)) (err (list "Invalid job ID in entry" job))
            (let key (car job)
              (if (no (string key)) (err (list "Invalid job ID" key))
                  (mem key seen) (err (append "Duplicate job ID: " key))
                  (no (and (proper job) (= (len job) 2) (string (cadr job))))
                    (err (append "Invalid job name for " key ": expected one string"))
                  (ci/check-jobs (cdr jobs) (join key seen))))))))
(set ci/jobs (record/get ci/names "jobs"))
(set ci/valid (ci/check-jobs ci/jobs nil))
```

```rbel code=encode
(def ci/job-property (job)
  (std/json/schema/property (car job) (std/json/schema/types/string)))

(set ci/schema
  (list (std/json/schema/types/object)
        (std/json/schema/properties
          (std/json/schema/property "workflow" (std/json/schema/types/string))
          (std/json/schema/property "jobs"
            (std/json/schema/types/object)
            (apply std/json/schema/properties
                   (map ci/jobs ci/job-property))))))
(set ci/json (std/json/encode ci/names ci/schema))
```

Python still renders the YAML template and handles file access. Pass the
mode, JSON and CLI path separately. The renderer uses the CLI path to show
how to regenerate stale files. A failed comparison stops the document
with exit status 1 and leaves both files untouched.

```rbel code=render
(set ci/renderer
  (car (subprocess/start 'inherit 'inherit 'inherit
                         "python3" "config/render_ci.py" ci/mode ci/json rbel/executable)))
(set ci/status
  (do (subprocess/wait ci/renderer)
      (subprocess/status ci/renderer)))
(set ci/ok (or (= ci/status 0) (err "CI rendering failed")))
```

From the repository root, build the standard CLI and regenerate both files.

```sh
mkdir -p tmp
sh coworkers/rbel-bootstrap/build.sh tmp/rbel --standard
tmp/rbel config/ci.rbel.md
tmp/rbel config/ci.rbel.md --check
```

Edit [the workflow template](rbel-tests.yml.in) for job steps. Commit the
rendered workflow and [job names](../infra/github/ci.json) so GitHub,
Terraform and the runner can start without RBel. Regeneration changes files
locally. Coordinate a live rename with the ruleset update so pull requests
can still merge.
