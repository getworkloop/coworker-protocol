# RBel CI

RBel CI helps developers see the effects of a change while the work is
still fresh. When we choose which checks to run and when to run them,
we prioritize a fast development feedback loop first, correctness second,
and runtime performance third.

## Generate or check

Run this document from the repository root. With no arguments it writes
`.github/workflows/rbel-tests.yml` and `infra/github/ci.json`. Only
`--check` selects a read-only comparison. Reject other arguments before
rendering either output.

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
(def ci/expression (text)
  (and text (or (begins text "${{") (ci/expression (cdr text)))))

(def ci/check-name (field name)
  (unless (string name) (err (append "Invalid " field ": expected one string")))
  (unless (and (rbel/printable? name)
               (some (fn (ch) (no (id ch (car " ")))) name)
               (no (ci/expression name)))
    (err (append "Invalid " field ": '" name "'. Use printable, nonblank literal text."))))

(def ci/check-jobs (jobs seen)
  (when jobs
    (let job (car jobs)
      (unless (and (pair job) (string (car job)))
        (err (list "Invalid job ID" job)))
      (let key (car job)
        (when (record/get seen key) (err (append "Duplicate job ID: " key)))
        (unless (and (proper job) (= (len job) 2) (string (cadr job)))
          (err (append "Invalid job name for " key ": expected one string")))
        (let label (cadr job)
          (ci/check-name (append "job name for " key) label)
          (map seen (fn ((other previous))
            (when (= label previous)
              (err (append "Duplicate job name '" label "' for " other ", " key)))))
          (ci/check-jobs (cdr jobs) (join job seen)))))))

(set ci/jobs (record/get ci/names "jobs"))
(set ci/title (record/get ci/names "workflow"))
(set ci/valid (do (ci/check-name "workflow name" ci/title)
                  (ci/check-jobs ci/jobs nil)))
```

Encode the same ordered names for Terraform and the performance runner.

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

## Workflow

Every job checks out the same revision without persisting credentials.
The checkout and Terraform actions are pinned to v6 and v3 respectively.
The required native job fetches the parents of the pull request merge so
it can compare the proposed tree with the base. Every PR checks the training
checksums and tests both build modes. Changes to build inputs also run the
launcher with an empty cache and no mode override.

```rbel code=steps
(def ci/checkout (depth)
  (list 'object
     '("uses" "actions/checkout@d23441a48e516b6c34aea4fa41551a30e30af803")
     (list "with" (list 'object '("persist-credentials" false) (list "fetch-depth" depth)))))

(def ci/run (command)
  (list 'object (list "run" command)))

(def ci/step (label command)
  (list 'object (list "name" label) (list "run" command)))
```

Build the site before testing the Cloudflare configuration. Keep the
compiler and source checks ahead of the longer native suite.

```rbel code=jobs
(set ci/terraform
  (list 'array (ci/checkout 1)
    '(object
       ("uses" "hashicorp/setup-terraform@b9cd54a3c349d3f38e8881555d616ced269862dd")
       ("with" (object ("terraform_version" "1.17.1") ("terraform_wrapper" false))))
    (ci/run "terraform -chdir=infra/github fmt -check")
    (ci/run "terraform -chdir=infra/github init -backend=false -input=false -lockfile=readonly")
    (ci/run "terraform -chdir=infra/github validate")
    (ci/run "npm --prefix site ci --ignore-scripts")
    (ci/run "rustup target add wasm32-wasip1")
    (ci/run "npm --prefix site run build")
    (ci/run "node site/test-loader.mjs")
    (ci/run "terraform -chdir=infra/cloudflare fmt -check")
    (ci/run "terraform -chdir=infra/cloudflare init -backend=false -input=false -lockfile=readonly")
    (ci/run "terraform -chdir=infra/cloudflare validate")
    (ci/run "terraform -chdir=infra/cloudflare test")))

(set ci/native
  (list 'array (ci/checkout 2)
    (ci/step "Verify PGO training checksums"
      "cd coworkers/rbel-bootstrap/pgo && sha256sum -c SHA256SUMS")
    (ci/step "Test launcher and build modes"
      "if [ ! -x /bin/zsh ]; then sudo apt-get update && sudo apt-get install -y zsh; fi
cd coworkers/rbel-bootstrap
python3 -B -m unittest test_launcher_modes test_cache_images")
    (ci/step "Check compiler fingerprint"
      "python3 -m unittest discover -s coworkers/rbel-bootstrap -p test_compile_bel.py")
    (ci/step "Check performance experiment runner"
      "python3 -B -m unittest discover -s projects/rbel-performance -p 'test_*.py'")
    (ci/step "Check published Bel source"
      "python3 projects/bel-source-completion/check-source.py
python3 -m unittest discover -s projects/bel-source-completion -p 'test_compare*.py'
")
    (ci/step "Build native test binary"
      "sh coworkers/rbel-bootstrap/build.sh \"$RUNNER_TEMP/rbel-tests\" --test")
    (ci/step "Run native tests" "\"$RUNNER_TEMP/rbel-tests\"")
    '(object
       ("name" "Smoke-test the default launcher when build inputs change")
       ("env" (object ("BASE_SHA" "${{ github.event.pull_request.base.sha || github.event.before }}")))
       ("run" "sh config/check-default-build.sh \"$BASE_SHA\""))))

(set ci/reference
  (list 'array (ci/checkout 1)
    (ci/step "Build native CLI without PGO"
      "sh coworkers/rbel-bootstrap/build.sh \"$RUNNER_TEMP/rbel\" --no-pgo")
    (ci/step "Check generated CI configuration"
      "\"$RUNNER_TEMP/rbel\" config/ci.rbel.md --check")
    (ci/step "Test document arguments and read-only checks"
      "RBEL_TEST_BINARY=\"$RUNNER_TEMP/rbel\" python3 config/test_ci.py")
    (ci/step "Check reference library and streams"
      "python3 projects/bel-source-completion/check-public-bindings.py \"$RUNNER_TEMP/rbel\"
python3 projects/bel-source-completion/check-library.py \"$RUNNER_TEMP/rbel\"
python3 projects/bel-source-completion/check-streams.py \"$RUNNER_TEMP/rbel\"
")))
```

Match each job to its display name before emitting either output. A typo can
both introduce an unknown job and leave a required job without a name.

```rbel code=workflow
(set ci/specs (list (list "terraform" nil ci/terraform)
                    (list "native-tests" 30 ci/native)
                    (list "reference-behavior" 20 ci/reference)))

(def ci/check-ids (entries expected problem)
  (if (no entries) nil
      (let key (car (car entries))
        (append (unless (mem key expected) (append problem " job ID '" key "'" (list \lf)))
                (ci/check-ids (cdr entries) expected problem)))))

(set ci/errors (append (ci/check-ids ci/jobs (map ci/specs car) "Invalid")
                       (ci/check-ids ci/specs (map ci/jobs car) "Missing")))
(set ci/checked
  (do (when ci/errors (err ci/errors))
      (unless (record/get ci/jobs "native-tests")
        (err "Missing job ID 'native-tests' required by infra/github/main.tf"))))

(def ci/job ((key minutes steps))
  (list key
    (append (list 'object (list "name" (record/get ci/jobs key))
                  '("runs-on" "ubuntu-latest"))
            (when minutes (list (list "timeout-minutes" minutes)))
            (list (list "steps" steps)))))

(set ci/workflow
  (list 'object
    (list "name" ci/title)
    '("on" (object ("pull_request" null) ("push" (object ("branches" (array "main"))))))
    '("permissions" (object ("contents" "read")))
    (list "jobs" (cons 'object (map ci/specs ci/job)))))

(set ci/yaml (append "# Generated from config/ci.rbel.md." (list \lf)
                     (std/yaml/encode ci/workflow)))
```

## Publish or compare

The host operation `rbel/replace-files` takes a list of path and UTF-8 text
pairs. It stages each file beside its destination and keeps a hard link to
each original for rollback if a later rename fails. This requires hard link
support and a single writer. Readers can see individual replacements.

In check mode, `rbel/file-matches?` compares bytes without writing and
returns false for a missing file. Both operations reject symlinks and
non-regular destinations. Report all stale
paths together and quote the executable so the command works with spaces
and apostrophes in the path.

```rbel code=outputs
(set ci/outputs (list (list "infra/github/ci.json" (append ci/json (list \lf)))
                      (list ".github/workflows/rbel-tests.yml" ci/yaml)))

(def ci/escape (path)
  (if (no path) nil
      (id (car path) (car "'")) (append "'\"'\"'" (ci/escape (cdr path)))
      (join (car path) (ci/escape (cdr path)))))

(def ci/stale (outputs)
  (when outputs
    (let (path content) (car outputs)
      (let rest (ci/stale (cdr outputs))
        (if (rbel/file-matches? path content) rest
            rest (append path ", " rest)
            path)))))

(set ci/result
  (if (= ci/mode "generate") (rbel/replace-files ci/outputs)
      (let stale (ci/stale ci/outputs)
        (when stale
          (rbel/warn (append "Stale: " stale (list \lf)
                             "Regenerate from the repository root: '"
                             (ci/escape rbel/executable) "' config/ci.rbel.md"))
          (err "CI configuration is stale")))))
```

From the repository root, build the CLI without PGO and regenerate both files.

```sh
mkdir -p tmp
sh coworkers/rbel-bootstrap/build.sh tmp/rbel --no-pgo
tmp/rbel config/ci.rbel.md
tmp/rbel config/ci.rbel.md --check
```

Edit job steps in this document. Commit the
rendered workflow and [job names](../infra/github/ci.json) so GitHub,
Terraform and the runner can start without RBel. Regeneration changes files
locally. Coordinate a live rename with the ruleset update so pull requests
can still merge.
