# RBel CI

RBel CI helps developers see the effects of a change while the work is
still fresh. When we choose which checks to run and when to run them,
we prioritize a fast development feedback loop first, correctness second,
and runtime performance third.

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
including when a name happens to look like a YAML boolean.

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
                   (map (record/get ci/names "jobs") ci/job-property))))))
(set written
  (rbel/write-text (snoc (std/json/encode ci/names ci/schema) \lf) rbel/stdout))
```

From the repository root, build the standard CLI and regenerate both files.

```sh
mkdir -p tmp
sh coworkers/rbel-bootstrap/build.sh tmp/rbel --standard
python3 config/ci.py tmp/rbel
python3 config/ci.py tmp/rbel --check
```

Edit [the workflow template](rbel-tests.yml.in) for job steps. Commit the
rendered workflow and [job names](../infra/github/ci.json) so GitHub,
Terraform and the runner can start without RBel. Regeneration changes files
locally. Coordinate a live rename with the ruleset update so pull requests
can still merge.
