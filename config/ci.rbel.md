# RBel CI

RBel CI helps developers catch problems while a change is still fresh.
When choosing which checks to run and when, we prioritize fast feedback
for developers first, correctness second, and runtime performance third.

Edit this file to change the workflows, who reviews a change, or which
checks GitHub requires before merge. Run `rbel config/ci.rbel.md --check`
from the repository root to compare all eight outputs. Omit `--check` to
regenerate them. The [shared generator](generate.rbel.md) handles both modes.

RBel puts the function first. Here `(require "generate.rbel.md")` loads
the generator and `set` gives the result a name.

```rbel code=load
(namespace nil)
(set ci/generator (require "generate.rbel.md"))
```

## Workflow and job names

GitHub reports a workflow name and a display name for each job. The performance
runner checks Terraform, native tests and all three reference jobs.
The paused GitHub ruleset names only the job with ID `native-tests`.
Keep those policies separate when editing the names below.

```rbel code=names
(set ci/names
  '(("workflow" "RBel tests")
    ("jobs" (("terraform" "GitHub Terraform configuration")
             ("native-tests" "Native tests and compiler fingerprint")
             ("native-suite" "Run native suite and compiler checks")
             ("default-build" "Check default RBel build")
             ("configuration" "Generated repository configuration")
             ("documents" "Document configuration checks")
             ("actions" "Local CWR actions")
             ("reference-behavior" "Bel reference behavior")
             ("release" "Publish tested RBel revision")))))
```

The quote before the list keeps its entries as data. A job ID stays
stable even when its display name changes. Look up a label by ID.

```rbel code=lookups
(set ci/jobs (record/get ci/names "jobs"))
(set ci/title (record/get ci/names "workflow"))
```

```rbel example=job-label
(record/get ci/jobs "default-build")
=> "Check default RBel build"
```

### Validate names

GitHub evaluates expressions inside workflow strings. A check name must
stay the same across runs so that GitHub can match it to the merge rule.

```rbel code=validate
(define-function ci/contains-expression? (text)
  (and text (or (starts-with? text "${{") (ci/contains-expression? (rest text)))))

(define-function ci/check--name (name field)
  (unless (string? name) (error (append "Invalid " field ": expected one string")))
  (unless (and (rbel/printable? name)
               (any? name (function (ch) (not (identical? ch (first " ")))))
               (not (ci/contains-expression? name)))
    (error (append "Invalid " field ": '" name "'. Use printable, nonblank literal text."))))
```

Check each entry before looking up its label. A repeated ID would hide
one entry and a repeated label would make two checks indistinguishable.

```rbel code=job-names
(define-function ci/check--job (job seen)
  (unless (and (pair? job) (string? (first job)))
    (error (list "Invalid job ID" job)))
  (let key (first job)
    (when (record/get seen key) (error (append "Duplicate job ID: " key)))
    (unless (and (list? job) (= (length job) 2) (string? (second job)))
      (error (append "Invalid job name for " key ": expected one string")))
    (ci/check--name (second job) (append "job name for " key))
    (map seen (function ((other previous))
      (when (= (second job) previous)
        (error (append "Duplicate job name '" previous "' for " other ", " key)))))))

(define-function ci/check--jobs (jobs seen)
  (when jobs
    (ci/check--job (first jobs) seen)
    (ci/check--jobs (rest jobs) (bel/join (first jobs) seen))))
```

### Share names with Terraform and the performance runner

The JSON schema keeps every display name a string, even when a name
looks like a boolean. Build its properties from the validated job IDs.

```rbel code=encode
(define-function ci/job-property (job)
  (json/schema/property (first job) (json/schema/types/string)))

(define-function ci/schema ()
  (list (json/schema/types/object)
        (json/schema/properties
          (json/schema/property "workflow" (json/schema/types/string))
          (json/schema/property "jobs"
            (json/schema/types/object)
            (apply json/schema/properties
                   (map ci/jobs ci/job-property))))))
```

## Workflow

The `native-tests` job combines three results. The native suite and
default build must pass. The configuration job must pass. Reference behavior runs separately.

Each step below becomes a YAML object. Use `ci/run` for a single command
and `ci/step` when a label helps someone find a failure in the log.

```rbel code=steps
(define-function ci/checkout (depth)
  (list
     '("uses" "actions/checkout@d23441a48e516b6c34aea4fa41551a30e30af803")
     (list "with" (list '("persist-credentials" false) (list "fetch-depth" depth)))))

(define-function ci/run (command)
  (list (list "run" command)))

(define-function ci/step (label command)
  (list (list "name" label) (list "run" command)))
```

Build the site before testing the Cloudflare configuration. Keep the
compiler and source checks ahead of the longer native suite.

```rbel code=jobs
(set ci/checks
  '(("integrity" "PGO checksums, launcher modes, compiler fingerprint, performance runner and Bel source" "always"
      "Verify PGO training checksums" "Test launcher and build modes" "Check compiler fingerprint"
      "Check performance experiment runner" "Check published Bel source")
    ("default" "Default launcher build input smoke test" "always" "Smoke-test the default launcher when build inputs change")
    ("config" "Build CWR and RBel and verify generated repository configuration" "always"
      "Build CWR and the RBel CLI without PGO" "Check generated repository configuration")
    ("native-build" "Compile Rust RBel runner, embedded sources and native harness" "optional" "Build test runner and native checks")
    ("suite" "RBel language examples and native Rust runtime behavior" "native-build" "Run RBel tests" "Run native tests")
    ("documents" "RBel configuration generator arguments and read-only mode" "config" "Test document arguments and read-only checks")
    ("actions" "Local CWR actions and coworker protocol integration" "config" "Test local CWR actions")
    ("reference" "Bel public bindings, library semantics and streams" "config" "Check reference library and streams")
    ("website" "Build site with WebAssembly RBel runtime" "optional"
      "Run npm --prefix site ci --ignore-scripts" "Run rustup target add wasm32-wasip1" "Run npm --prefix site run build")
    ("loader" "Browser loader and WebAssembly runtime" "website" "Run node site/test-loader.mjs")
    ("github" "GitHub Terraform repository rules and rendered CI" "optional"
      "Run terraform -chdir=infra/github fmt -check" "Run terraform -chdir=infra/github init -backend=false -input=false -lockfile=readonly" "Run terraform -chdir=infra/github validate")
    ("cloudflare" "Cloudflare Terraform deploys built website" "website"
      "Run terraform -chdir=infra/cloudflare fmt -check" "Run terraform -chdir=infra/cloudflare init -backend=false -input=false -lockfile=readonly"
      "Run terraform -chdir=infra/cloudflare validate" "Run terraform -chdir=infra/cloudflare test")))

(set ci/catalog
  (json/encode ci/checks
    (list (json/schema/types/array)
          (json/schema/items (json/schema/types/array)
                             (json/schema/items (json/schema/types/string))))))

(set ci/plan
  (list '("name" "Select PR checks") '("id" "plan")
    '("if" "github.event_name == 'pull_request' && github.run_attempt == 1 && github.event.pull_request.head.repo.full_name == github.repository && vars.JEV_ACTIVE == 'true' && vars.JEV_CHECKS != 'false'")
    '("continue-on-error" t)
    '("timeout-minutes" 1)
    (list "env" (list
      (list "CHECK_CATALOG" ci/catalog)
      '("GH_TOKEN" "${{ github.token }}")))
    '("run" "python3 -B coworkers/test-selection/checks.py --apply")))

(define-function ci/optional (key step)
  (append step (list (list "if" (append "steps.plan.outcome != 'success' || steps.plan.outputs." key " != 'skip'")))))

(set ci/terraform
  (list (ci/checkout 2) ci/plan
    '(("uses" "hashicorp/setup-terraform@b9cd54a3c349d3f38e8881555d616ced269862dd")
       ("with" (("terraform_version" "1.17.1") ("terraform_wrapper" false))))
    (ci/optional "github" (ci/run "terraform -chdir=infra/github fmt -check"))
    (ci/optional "github" (ci/run "terraform -chdir=infra/github init -backend=false -input=false -lockfile=readonly"))
    (ci/optional "github" (ci/run "terraform -chdir=infra/github validate"))
    (ci/optional "website" (ci/run "npm --prefix site ci --ignore-scripts"))
    (ci/optional "website" (ci/run "rustup target add wasm32-wasip1"))
    (ci/optional "website" (ci/run "npm --prefix site run build"))
    (ci/optional "loader" (ci/run "node site/test-loader.mjs"))
    (ci/optional "cloudflare" (ci/run "terraform -chdir=infra/cloudflare fmt -check"))
    (ci/optional "cloudflare" (ci/run "terraform -chdir=infra/cloudflare init -backend=false -input=false -lockfile=readonly"))
    (ci/optional "cloudflare" (ci/run "terraform -chdir=infra/cloudflare validate"))
    (ci/optional "cloudflare" (ci/run "terraform -chdir=infra/cloudflare test"))))
```

The launcher needs zsh. Check the compiler and published source before
spending time on the native suite. Jev can select tests on same-repository
pull requests. On `main` the runner executes the full suite.

```rbel code=native-suite
(set ci/zsh
  (ci/step "Ensure zsh is available"
    "if [ ! -x /bin/zsh ]; then sudo apt-get update && sudo apt-get install -y zsh; fi"))

(set ci/native
  (list (ci/checkout 2)
    (ci/step "Verify PGO training checksums"
      "cd coworkers/rbel-bootstrap/pgo && sha256sum -c SHA256SUMS")
    ci/zsh
    (ci/step "Test launcher and build modes"
      "cd coworkers/rbel-bootstrap
python3 -B -m unittest test_launcher_modes test_cache_images")
    (ci/step "Check compiler fingerprint"
      "python3 -m unittest discover -s coworkers/rbel-bootstrap -p test_compile_bel.py")
    (ci/step "Check performance experiment runner"
      "python3 -B -m unittest discover -s projects/rbel-performance -p 'test_*.py'")
    (ci/step "Check published Bel source"
      "python3 projects/bel-source-completion/check-source.py
python3 -m unittest discover -s projects/bel-source-completion -p 'test_compare*.py'
")
    ci/plan
    (ci/optional "native-build" (ci/step "Build test runner and native checks"
      "export RBEL_IMAGE_CACHE=$RUNNER_TEMP/images
sh coworkers/rbel-bootstrap/build.sh \"$RUNNER_TEMP/rbel-tests\" --test
sh coworkers/rbel-bootstrap/build.sh \"$RUNNER_TEMP/rbel\" --no-pgo"))
    (ci/optional "suite" '(("name" "Run RBel tests")
       ("env" (("GH_TOKEN" "${{ github.token }}")
         ("JEV_ACTIVE" "${{ vars.JEV_ACTIVE == 'true' && github.event.pull_request.head.repo.full_name == github.repository }}")))
       ("run" "export RBEL_NATIVE_TESTS=$RUNNER_TEMP/rbel-tests
python3 -B coworkers/test-selection/active.py \"$RUNNER_TEMP/rbel\"")))))
```

Compare the whole queued group with its base on main. A shallow checkout
may lack that commit. In that case the launcher builds unconditionally.

```rbel code=default-build
(set ci/default-build
  (list (ci/checkout 2) ci/zsh
    '(("name" "Smoke-test the default launcher when build inputs change")
       ("env" (("BASE_SHA" "${{ github.event.pull_request.base.sha || github.event.merge_group.base_sha || github.event.before }}")))
       ("run" "sh config/check-default-build.sh \"$BASE_SHA\""))))
```

After configuration passes, run document checks, local actions and Bel
reference checks in parallel. Each job downloads the same two binaries
and builds them locally if the download fails. Keep the launchers newer
than the fresh checkout.

```rbel code=reference
(set ci/configuration
  (list (ci/checkout 1) ci/zsh
    (ci/step "Build CWR and the RBel CLI without PGO"
      "sh coworkers/cwr/build.sh")
    '(("id" "config") ("name" "Check generated repository configuration")
       ("run" "coworkers/bin/cwr config check"))
    '(("uses" "actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02")
       ("continue-on-error" t)
       ("with" (("name" "reference-tools") ("path" "tmp/cwr
tmp/cwr-rbel") ("overwrite" t) ("retention-days" 1))))))

(define-function ci/reference (check)
  (list (ci/checkout 2) ci/zsh ci/plan
    '(("uses" "actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093")
       ("id" "tools") ("continue-on-error" t)
       ("with" (("name" "reference-tools") ("path" "tmp"))))
    (ci/step "Prepare reference tools"
      "if [[ '${{ steps.tools.outcome }}' == success ]]; then
  chmod +x tmp/cwr tmp/cwr-rbel
  touch tmp/cwr tmp/cwr-rbel
else
  sh coworkers/cwr/build.sh
fi")
    check))

(set ci/documents
  (ci/optional "documents" (ci/step "Test document arguments and read-only checks"
      "RBEL_TEST_BINARY=\"$PWD/tmp/cwr-rbel\" python3 config/test_ci.py")))

(set ci/actions
  (ci/optional "actions" (ci/step "Test local CWR actions"
      "python3 -B coworkers/cwr/test.py -v
cd experiments/mesh-auth
npx --yes deno@2.9.10 test --frozen --allow-env=WS_NO_BUFFER_UTIL,WS_NO_UTF_8_VALIDATE vectors_test.ts")))

(set ci/behavior
  (ci/optional "reference" (ci/step "Check reference library and streams"
      "python3 projects/bel-source-completion/check-public-bindings.py \"$PWD/tmp/cwr-rbel\"
python3 projects/bel-source-completion/check-library.py \"$PWD/tmp/cwr-rbel\"
python3 projects/bel-source-completion/check-streams.py \"$PWD/tmp/cwr-rbel\"
")))
```

### Decide whether the PR passes

Run the required job even when a dependency fails. It reports one result
to GitHub as soon as all three required jobs finish.

```rbel code=merge-check
(set ci/merge-check
  '((("name" "Check results")
    ("run" "test '${{ needs.native-suite.result }}' = success && test '${{ needs.default-build.result }}' = success && test '${{ needs.configuration.result }}' = success"))))
```

### Publish tested revisions

A push to `main` publishes a stable RBel release by default after the
required jobs pass. To keep running checks without publishing, set the
repository variable `RBEL_AUTO_RELEASE` to `false`. Remove the variable
or set it to `true` to resume on the next successful push to `main`.

The macOS publisher polls the latest stable GitHub release hourly. Serialize
publication and skip revisions already covered by a newer release, including
late retries. Only this job can write releases. It runs no repository code.

```rbel code=release
(set ci/release
  '((("name" "Publish a stable release if the tested commit advances the latest release")
    ("env" (("GH_TOKEN" "${{ github.token }}")))
    ("run" "set -euo pipefail
latest=$(gh api \"repos/$GITHUB_REPOSITORY/releases/latest\" --jq .tag_name)
status=$(gh api \"repos/$GITHUB_REPOSITORY/compare/$latest...$GITHUB_SHA\" --jq .status)
case \"$status\" in
  ahead) ;;
  identical|behind) echo \"Already covered by $latest\"; exit 0 ;;
  *) echo \"Unexpected release history: $status\" >&2; exit 1 ;;
esac
tag=\"rbel-$(date -u +%Y-%m-%d)-${GITHUB_SHA:0:12}\"
gh release create \"$tag\" --repo \"$GITHUB_REPOSITORY\" --target \"$GITHUB_SHA\" --latest --title \"RBel ${tag#rbel-}\" --notes \"Tested revision $GITHUB_SHA. The macOS download updates separately after signing and notarization.\"
"))))
```

Each entry gives the job ID, timeout in minutes, steps and any extra
options. A missing timeout leaves the GitHub default in place.

```rbel code=workflow
(set ci/specs
  (list
    (list "terraform" nil ci/terraform)
    (list "native-suite" 45 ci/native
      '("permissions" (("contents" "read") ("actions" "read") ("pull-requests" "read"))))
    (list "default-build" 20 ci/default-build)
    (list "native-tests" 5 ci/merge-check
      '("needs" ("native-suite" "default-build" "configuration"))
      '("if" "always()"))
    (list "configuration" 20 ci/configuration)
    (list "documents" 20 (ci/reference ci/documents)
      '("needs" ("configuration")))
    (list "actions" 20 (ci/reference ci/actions)
      '("needs" ("configuration")))
    (list "reference-behavior" 20 (ci/reference ci/behavior)
      '("needs" ("configuration")))
    (list "release" 5 ci/release
      '("if" "github.event_name == 'push' && github.ref == 'refs/heads/main' && vars.RBEL_AUTO_RELEASE != 'false'")
      '("needs" ("native-tests" "terraform" "documents" "actions" "reference-behavior"))
      '("concurrency" "rbel-stable-release")
      '("permissions" (("contents" "write"))))))
```

Check both directions. A typo can leave one ID without a job and another
without a name. Report both in the same run.

```rbel code=job-ids
(define-function ci/check--ids (entries expected problem)
  (if (not entries) nil
      (let key (first (first entries))
        (append (unless (contains? expected key) (append problem " job ID '" key "'" (list \lf)))
                (ci/check--ids (rest entries) expected problem)))))

(define-function ci/validate ()
  (ci/check--name ci/title "workflow name")
  (ci/check--jobs ci/jobs nil)
  (let errors (append (ci/check--ids ci/jobs (map ci/specs first) "Invalid")
                      (ci/check--ids ci/specs (map ci/jobs first) "Missing"))
    (when errors (error errors)))
  (unless (record/get ci/jobs "native-tests")
    (error "Missing job ID 'native-tests' required by infra/github/rulesets.tf.json")))
```

Each job inherits the runner and gets its name from the shared list.
Preserve job-specific options such as permissions and dependencies.

Each new run for a PR cancels the previous run for that PR. Queue groups
and pushes get distinct run IDs so their checks can finish independently.
The queue runs the same jobs against the combined revision. Only a push
to main can publish.

```rbel code=assemble-workflow
(define-function ci/create--job ((key minutes steps . options))
  (list key
    (append (list (list "name" (record/get ci/jobs key))
                  '("runs-on" "ubuntu-latest"))
            options
            (when minutes (list (list "timeout-minutes" minutes)))
            (list (list "steps" steps)))))

(define-function ci/workflow ()
  (list
    (list "name" ci/title)
    '("on" (("pull_request" null) ("merge_group" (("types" ("checks_requested"))))
            ("push" (("branches" ("main"))))))
    '("concurrency"
      (("group" "${{ github.workflow }}-${{ github.event_name }}-${{ github.event.pull_request.number || github.run_id }}")
       ("cancel-in-progress" "${{ github.event_name == 'pull_request' }}")))
    '("permissions" (("contents" "read") ("actions" "read")))
    (list "jobs" (map ci/specs ci/create--job))))
```

## Jev test selection

Jev scores a proposed merge while the PR builds. Only the workflow on
`main` uses the model. The PR runner checks the merge revision and test
catalog before using the selection. On `main` it runs every test and
compares the results with the matching PR when available.

GitHub connects workflows by display name. Reuse `ci/title` so a rename
keeps selection and replay connected.

```rbel code=jev-events
(set ci/jev-events
  (list "on" (list
    '("pull_request" (("paths" ("coworkers/test-selection/**" ".github/workflows/jev-shadow.yml"))))
    (list "workflow_run" (list
      (list "workflows" (list ci/title))
      '("types" ("requested" "completed"))))
    '("workflow_dispatch" (("inputs" (("run_id" (("description" "Completed RBel PR run ID, checks:RUN_ID or benchmark")
          ("required" t)
          ("type" "string"))))))))))
```

A PR that edits Jev runs its unit tests without access to the model.

```rbel code=jev-tests
(set ci/jev-tests
  '("test" (("if" "github.event_name == 'pull_request'")
    ("runs-on" "ubuntu-latest")
    ("steps" ((("uses" "actions/checkout@d23441a48e516b6c34aea4fa41551a30e30af803")
          ("with" (("persist-credentials" false))))
        (("run" "python3 -B -m unittest discover -s coworkers/test-selection")))))))
```

Check out `main` and read the proposed change as data. A benchmark uses
known failures instead of a PR, so it skips preparation.

```rbel code=jev-prepare
(set ci/jev-prepare
  '((("uses" "actions/checkout@d23441a48e516b6c34aea4fa41551a30e30af803")
      ("with" (("ref" "refs/heads/main")
        ("persist-credentials" false))))
    (("name" "Read the tested change without executing PR code")
      ("if" "env.BENCHMARK != 'true'")
      ("env" (("GH_TOKEN" "${{ github.token }}")
          ("RUN_ID" "${{ inputs.run_id || github.event.workflow_run.id }}")))
      ("run" "args=()
if [[ \"$PICK\" == true ]]; then args+=(--pick); else args+=(--current); fi
python3 -I coworkers/test-selection/prepare.py \"${args[@]}\" \"$RUN_ID\" \"$RUNNER_TEMP/replay\""))))
```

The benchmark needs a live model. For a PR, a failed live request falls
back to the full suite so a model outage cannot skip tests.

```rbel code=jev-score
(set ci/jev-score
  '((("name" "Install pinned 1Password CLI")
      ("if" "vars.OPENROUTER_API_KEY_REF != ''")
      ("working-directory" "${{ runner.temp }}")
      ("run" "curl --fail --silent --show-error --proto '=https' --tlsv1.2 -o op.zip \\
  https://cache.agilebits.com/dist/1P/op2/pkg/v2.33.0/op_linux_amd64_v2.33.0.zip
echo '299f113a8591dc088b659ff1bf47252d7261856518d37999ac2440724025dce8  op.zip' | sha256sum --check
unzip -q op.zip op
"))
    (("name" "Score verified synthetic failures")
      ("if" "env.BENCHMARK == 'true'")
      ("env" (("OP_SERVICE_ACCOUNT_TOKEN" "${{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}")
          ("OPENROUTER_API_KEY" "${{ vars.OPENROUTER_API_KEY_REF }}")))
      ("run" "\"$RUNNER_TEMP/op\" run -- env -u OP_SERVICE_ACCOUNT_TOKEN python3 -B coworkers/test-selection/benchmark.py --live"))
    (("name" "Select tests or replay a completed suite")
      ("if" "env.BENCHMARK != 'true'")
      ("env" (("OP_SERVICE_ACCOUNT_TOKEN" "${{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}")
          ("OPENROUTER_API_KEY" "${{ vars.OPENROUTER_API_KEY_REF }}")))
      ("run" "dir=\"$RUNNER_TEMP/replay\"
input=\"$dir/suite.log\"
if [[ \"$PICK\" == true ]]; then input=--pick; fi
score=(python3 -I coworkers/test-selection/shadow.py \"$input\" \"$dir/change.diff\" --output \"$dir/report.json\")
if [[ -f \"$dir/catalog.json\" ]]; then score+=(--catalog \"$dir/catalog.json\"); fi
if [[ -f \"$dir/current.json\" ]]; then score+=(--current \"$dir/current.json\"); fi
if [[ \"$OPENROUTER_API_KEY\" == op://* && -n \"$OP_SERVICE_ACCOUNT_TOKEN\" ]]; then
  if \"$RUNNER_TEMP/op\" run -- env -u OP_SERVICE_ACCOUNT_TOKEN \"${score[@]}\" --live >> \"$GITHUB_STEP_SUMMARY\"; then
    exit 0
  fi
  echo \"1Password or live replay unavailable. Falling back to the full suite.\" >> \"$GITHUB_STEP_SUMMARY\"
fi
\"${score[@]}\" >> \"$GITHUB_STEP_SUMMARY\"
"))))
```

Publish a selection only while the PR runner is waiting for one. A replay
reports how many failures the selection would have missed.

```rbel code=jev-report
(set ci/jev-report
  '((("name" "Publish selection for the PR runner")
      ("if" "env.PICK == 'true'")
      ("run" "python3 -B coworkers/test-selection/active.py publish \"$RUNNER_TEMP/replay\""))
    (("name" "Log replay counts")
      ("if" "env.BENCHMARK != 'true'")
      ("run" "jq -c '{live: (.fallback == null and .requests > 0), requests, cost,
  decisions: (.choices | length), selected: (.selected | length),
  failures: (.failures | length), missed: (.missed | length)}' \"$RUNNER_TEMP/replay/report.json\"
"))))
```

### When Jev runs

Active selection starts when GitHub requests the native run. Shadow mode
waits for results so it can compare the prediction with actual failures.
Both paths accept only same-repository PRs. A manual dispatch can replay
a run or start a benchmark.

```rbel code=jev-replay
(set ci/jev-steps
  (append ci/jev-prepare ci/jev-score ci/jev-report))

(set ci/jev-replay
  (list "replay" (list
    '("if" "github.repository == 'getworkloop/coworker-protocol' && github.ref == 'refs/heads/main' && ((github.event_name == 'workflow_dispatch' && !startsWith(inputs.run_id, 'checks:')) ||
 (github.event.workflow_run.event == 'pull_request' &&
  github.event.workflow_run.head_repository.full_name == github.repository &&
  ((vars.JEV_ACTIVE == 'true' && github.event.action == 'requested') ||
   (vars.JEV_ACTIVE != 'true' && vars.JEV_SHADOW_ENABLED == 'true' && github.event.action == 'completed' &&
    contains(fromJSON('[\"success\",\"failure\"]'), github.event.workflow_run.conclusion)))))")
    '("env" (("BENCHMARK" "${{ github.event_name == 'workflow_dispatch' && inputs.run_id == 'benchmark' }}")
                   ("PICK" "${{ github.event.action == 'requested' }}")))
    '("runs-on" "ubuntu-latest")
    '("timeout-minutes" 8)
    '("environment" "agents")
    (list "steps" ci/jev-steps))))
```

### Select checks on request and replay completed runs

Each row gives a stable ID, scope, policy (always, optional or prerequisite
ID), then the exact Actions step names. The model sees only scope and ID.
Keep configuration and integrity checks mandatory. Only requested runs publish a plan.

```rbel code=check-shadow
(set ci/check-shadow
  (list "check-shadow" (list
    '("if" "github.repository == 'getworkloop/coworker-protocol' && github.ref == 'refs/heads/main' &&
 ((github.event_name == 'workflow_dispatch' && startsWith(inputs.run_id, 'checks:')) ||
 (github.event.action == 'requested' && vars.JEV_ACTIVE == 'true' && vars.JEV_CHECKS != 'false' &&
  github.event.workflow_run.event == 'pull_request' &&
  github.event.workflow_run.head_repository.full_name == github.repository))")
    '("runs-on" "ubuntu-latest")
    '("timeout-minutes" 5)
    '("environment" "agents")
    (list "steps" (list
      (first ci/jev-prepare)
      '(("name" "Prepare PR check selection or replay")
        ("env" (("GH_TOKEN" "${{ github.token }}")
                       ("RUN_ID" "${{ inputs.run_id || github.event.workflow_run.id }}")))
        ("run" "mode=--checks
if [[ '${{ github.event.action }}' == requested ]]; then mode=--pick; fi
python3 -I coworkers/test-selection/prepare.py $mode \"${RUN_ID#checks:}\" \"$RUNNER_TEMP/checks\""))
      (first ci/jev-score)
      (list '("name" "Score Jev check groups")
        (list "env" (list
          (list "CHECK_CATALOG" ci/catalog)
          '("OP_SERVICE_ACCOUNT_TOKEN" "${{ secrets.OP_SERVICE_ACCOUNT_TOKEN }}")
          '("OPENROUTER_API_KEY" "${{ vars.OPENROUTER_API_KEY_REF }}")))
        '("run" "score=(python3 -B coworkers/test-selection/checks.py \"$RUNNER_TEMP/checks\")
if [[ \"$OPENROUTER_API_KEY\" == op://* && -n \"$OP_SERVICE_ACCOUNT_TOKEN\" ]]; then
  \"$RUNNER_TEMP/op\" run -- env -u OP_SERVICE_ACCOUNT_TOKEN \"${score[@]}\" --live
else
  \"${score[@]}\"
fi")))))))
```

### Compare completed runs

Report actual step outcomes after CI finishes, outside the merge gate. Read
only GitHub metadata and logs. Run the reporter from the trusted default branch.

```rbel code=check-feedback
(set ci/feedback
  (list "check-feedback" (list
    '("if" "github.repository == 'getworkloop/coworker-protocol' && github.event_name == 'workflow_run' &&
      github.event.action == 'completed' && github.event.workflow_run.head_repository.full_name == github.repository &&
      (github.event.workflow_run.event == 'pull_request' ||
       (github.event.workflow_run.event == 'push' && github.event.workflow_run.head_branch == 'main'))")
    '("permissions" (("contents" "read") ("actions" "read") ("pull-requests" "read")))
    '("runs-on" "ubuntu-latest")
    '("timeout-minutes" 5)
    (list "steps" (list
      (first ci/jev-prepare)
      (list '("name" "Report check selection and merge timing")
        (list "env" (list
          (list "FEEDBACK_CATALOG" ci/catalog)
          '("GH_TOKEN" "${{ github.token }}")
          '("RUN_ID" "${{ github.event.workflow_run.id }}")
          '("ATTEMPT" "${{ github.event.workflow_run.run_attempt }}")))
        '("run" "python3 -B coworkers/test-selection/feedback.py")))))))
```


```rbel code=jev
(define-function ci/jev ()
  (list
    '("name" "Jev test selection trial")
    '("run-name" "Jev ${{ github.event.action }} ${{ github.event.workflow_run.id || inputs.run_id || github.run_id }}")
    ci/jev-events
    '("permissions" (("contents" "read") ("actions" "read")))
    (list "jobs" (list ci/jev-tests ci/jev-replay ci/check-shadow ci/feedback))))
```

## Link dependent pull requests

The link job can update pull requests. Use only GitHub metadata and keep
the script inline so the job never checks out or runs pull request code.

The script checks that the parent is still the stack tip and that its
head still matches the child's base before appending the child.

```rbel string bind=ci/link-script
import json
import os
import subprocess

event = json.load(open(os.environ["GITHUB_EVENT_PATH"]))
repo = event["repository"]
endpoint = "repos/" + repo["full_name"]
number = event["number"]

def skip(reason):
    print(f"Skipping #{number} — {reason}")
    raise SystemExit(0)

pages = json.loads(subprocess.check_output([
    "gh", "api", "--paginate", "--slurp", endpoint + "/pulls?per_page=100"
]))
pulls = [p for page in pages for p in page
         if (p["head"]["repo"] or {}).get("id") == repo["id"]]
child = next((p for p in pulls if p["number"] == number), None)
if not child or child.get("stack"):
    skip("already linked or no longer open in this repository")
base = child["base"]["ref"]
if base == repo["default_branch"] or base != event["pull_request"]["base"]["ref"]:
    skip("default branch or outdated event")
parents = [p for p in pulls if p["head"]["ref"] == base]
siblings = [p for p in pulls if p["base"]["ref"] == base]
if len(parents) != 1 or len(siblings) != 1:
    skip("no unique parent and child")
parent = parents[0]
stack = parent.get("stack")
if not stack or stack["position"] != stack["size"]:
    skip("parent is not the top of a stack")
if parent["head"]["sha"] != child["base"]["sha"]:
    skip("base changed during lookup")

target = stack["number"]
print(f"Appending #{number} to stack #{target}")
subprocess.run([
    "gh", "api", "--silent", "--method", "POST",
    f"{endpoint}/stacks/{target}/add", "--input", "-"
], input=json.dumps({"pull_requests": [number]}), text=True, check=True)
```

Run only for a PR in this repository. On edits, check whether the base
changed before looking up the stack.

```rbel code=link-step
(set ci/link-step
  (list
    '("name" "Append an unambiguous child to the current stack tip")
    '("shell" "python")
    '("env" (("GH_TOKEN" "${{ github.token }}")))
    (list "run" ci/link-script)))

(set ci/link-job
  (list
    '("if" "github.event.pull_request.head.repo.id == github.event.repository.id && (github.event.action != 'edited' || github.event.changes.base.ref.from != '')")
    '("runs-on" "ubuntu-latest")
    '("timeout-minutes" 2)
    (list "steps" (list ci/link-step))))
```

The link workflow needs write access to update pull requests.

```rbel code=link-stack
(define-function ci/link-stack ()
  (list
    '("name" "Link dependent pull requests")
    '("on" (("pull_request" (("types" ("opened" "reopened" "edited"))))))
    '("permissions" (("pull-requests" "write")))
    (list "jobs" (list (list "link" ci/link-job)))))
```

## TeamWorkloop package verification

Use a disposable Linux runner for builds, fresh rooms and the private
listener test. Keep generated invitations off the artifact service.

```rbel code=packages
(define-function ci/packages ()
  (list
    '("name" "TeamWorkloop packages")
    '("on" (("pull_request"
              (("paths" ("areas/cwr/**" "areas/cwp/**" "areas/rbel/**"
                         "projects/teamworkloop/**" "projects/rbel-log/**"
                         "projects/cwp-launch/examples/document-edit/trace.rbel.md"
                         "coworkers/rbel-host/**" "coworkers/rbel-bootstrap/**"
                         "flake.lock" ".github/workflows/teamworkloop.yml"))))))
    '("permissions" (("contents" "read")))
    '("concurrency" (("group" "teamworkloop-${{ github.event.pull_request.number }}")
                     ("cancel-in-progress" t)))
    (list "jobs" (list (list "packages" (list
      '("name" "Build and restart native and OCI graphs")
      '("runs-on" "ubuntu-24.04")
      '("timeout-minutes" 45)
      (list "steps" (list
        (ci/checkout 1)
        '(("uses" "cachix/install-nix-action@f0447bf06aa65bf41cbcb8dc59be1676534b620c"))
        (ci/step "Ensure Podman is installed"
                 "command -v podman || (sudo apt-get update && sudo apt-get install -y podman)")
        (ci/step "Verify both Nix outputs" "bash areas/cwr/infrastructure/verify.sh")))))))))
```

## Code owner review

GitHub uses [CODEOWNERS](../.github/CODEOWNERS) to choose reviewers.
The [ruleset](#github-rulesets) decides when a review blocks a merge.
Both refer to the same team. CODEOWNERS uses its handle and Terraform
uses its numeric ID.

```rbel code=owners
(set ci/owner "@getworkloop/production-controls")
(set ci/team-id "20937381")
```

Protect the files that decide what runs before merge, including Jev's
test selection, the generated workflows and the rules themselves.
A leading slash anchors a path at the repository root. The final pattern
matches `INTENT.protected.rbel.md` anywhere, including the repository,
CWP, CWR and RBel roots. Ordinary `INTENT.md` files remain outside it.

```rbel code=protected-paths
(set ci/protected
  '("/.github/CODEOWNERS"
    "/.github/workflows/"
    "/config/ci.rbel.md"
    "/config/all.rbel.md"
    "/config/generate.rbel.md"
    "/config/check-default-build.sh"
    "/config/test_ci.py"
    "/config/time_suite.py"
    "/coworkers/test-selection/"
    "/infra/github/"
    "INTENT.protected.rbel.md"))

(define-function ci/format--owner (path)
  (append path " " ci/owner))
```

```rbel example=owner-entry
(ci/format--owner "/.github/CODEOWNERS")
=> "/.github/CODEOWNERS @getworkloop/production-controls"
```

Each pattern gets its own line. Use the same source notice on every
generated file that accepts comments.

RBel VM and planner changes follow the ordinary PR process. The protected
paths above still require owner review when a PR also edits those files.

```rbel code=codeowners
(set ci/notice (append "# Generated from config/ci.rbel.md." (list \lf)))

(define-function ci/codeowners ()
  (append ci/notice
    (apply append (map ci/protected
      (function (path) (append (ci/format--owner path) (list \lf)))))))
```

## GitHub rulesets

After [rollout](../infra/github/README.md), GitHub applies these rules
independently. The team can bypass the existing native check and linear
history rules directly. It can override owner review only through a PR.
The separately managed Linear main history rule still restricts merge
methods and force pushes.

```rbel code=scope
(set ci/main "refs/heads/main")

(define-function ci/create--bypass (mode)
  (list
    (list "actor_id" ci/team-id)
    '("actor_type" "Team")
    (list "bypass_mode" mode)))

(define-function ci/create--conditions (ref)
  (let branches (list (list "include" (list ref)) '("exclude" nil))
    (list (list "ref_name" branches))))
```

Each ruleset names its branches and bypass mode alongside the rule.
Keep Terraform's deletion protection on every ruleset.

```rbel code=ruleset
(define-function ci/create--ruleset (name ref mode rules enforcement)
  (list
    (list "name" name)
    '("repository" "coworker-protocol")
    '("target" "branch")
    (list "enforcement" enforcement)
    (list "bypass_actors" (ci/create--bypass mode))
    (list "conditions" (ci/create--conditions ref))
    (list "rules" rules)
    '("lifecycle" (("prevent_destroy" t)))))
```

### Required check and linear history

Terraform reads the job label from [ci.json](../infra/github/ci.json).
Only GitHub Actions (integration `15368`) can report this check. The
check targets `main` but enforcement is paused. Every branch must keep a linear history.

RBel tests run independently of Jev. Before restoring the native merge
requirement, verify the check reports on a fresh PR.

```rbel code=existing-rules
(set ci/native-check
  '(("required_status_checks"
     (("strict_required_status_checks_policy" nil)
      ("required_check"
       (("context" "${jsondecode(file(\"${path.module}/ci.json\")).jobs[\"native-tests\"]}")
        ("integration_id" "15368")))))))

(set ci/linear-history '(("required_linear_history" t)))
```

### Approval on protected paths

Require a code owner to approve changes to matching files. Zero general
approvals lets unrelated PRs merge without waiting for a reviewer.

```rbel code=owner-review
(set ci/owner-review
  '(("pull_request"
     (("required_approving_review_count" 0)
      ("require_code_owner_review" t)
      ("allowed_merge_methods" ("squash"))))))
```

### Terraform resources

Keep the resource keys stable. Terraform uses them to identify the
existing rulesets even if their GitHub display names change.

```rbel code=rulesets
(set ci/policies
  (list
    (list "native_tests"
      (ci/create--ruleset "RBel native tests" ci/main "always" ci/native-check "disabled"))
    (list "linear_all_branches"
      (ci/create--ruleset "Linear history on all branches" "~ALL" "always" ci/linear-history "active"))
    (list "code_owners"
      (ci/create--ruleset "Code owner review" ci/main "pull_request" ci/owner-review "active"))))

(define-function ci/rulesets ()
  (let resources (list (list "github_repository_ruleset" ci/policies))
    (list (list "resource" resources))))
```

The GitHub provider expects actor and integration IDs as strings, a
numeric review count and lists of branch patterns and merge methods.
Name the list and boolean fields here so an empty exclusion list and
a disabled setting stay distinct when both are `nil`.

```rbel code=ruleset-json
(define-function ci/ruleset-property ((name value))
  (if (contains? '("include" "exclude" "allowed_merge_methods") name)
      (json/schema/property name (json/schema/types/array)
                            (json/schema/items (json/schema/types/string)))
      (contains? '("strict_required_status_checks_policy" "prevent_destroy"
                   "required_linear_history" "require_code_owner_review") name)
      (json/schema/property name (json/schema/types/boolean))
      (= name "required_approving_review_count")
      (json/schema/property name (json/schema/types/integer))
      (string? value) (json/schema/property name (json/schema/types/string))
      (json/schema/property name (json/schema/types/object)
        (apply json/schema/properties (map value ci/ruleset-property)))))

(define-function ci/encode-rulesets (rulesets)
  (json/encode rulesets
    (list (json/schema/types/object)
          (apply json/schema/properties (map rulesets ci/ruleset-property)))))
```

## Manual suite timing

Dispatch `rbel-timing.yml` on main. One build supplies all five test workers.
Three full runs verify the registry and measure each test. Two workers then
divide the same catalog by median duration. The report checks coverage and
compares wall time including artifact downloads. Use a fresh dispatch for
each comparison. This experiment has no release step or merge requirement.

```rbel code=timing
(define-function ci/timing-upload (label path)
  (list
    '("uses" "actions/upload-artifact@ea165f8d65b6e75b540449e92b4886f43607fa02")
    (list "with" (list (list "name" (append "timing-" label))
      (list "path" path) '("if-no-files-found" "error") '("retention-days" 3)
      '("overwrite" t)))))

(set ci/timing-download
  '(("uses" "actions/download-artifact@d3f86a106a0bac45b974a628896c90dbdf5c8093")
    ("with" (("pattern" "timing-*") ("merge-multiple" t) ("path" "tmp/timing")))))

(define-function ci/timing-workers (needs labels)
  (list '("runs-on" "ubuntu-latest") (list "needs" needs)
    '("timeout-minutes" 45)
    (list "strategy" (list '("fail-fast" false)
      (list "matrix" (list (list "sample" labels)))))
    (list "steps" (list (ci/checkout 1) ci/timing-download
      (ci/run "chmod +x tmp/timing/rbel tmp/timing/rbel-tests")
      (ci/run "python3 config/time_suite.py ${{ matrix.sample }}")
      (ci/timing-upload "${{ matrix.sample }}" "tmp/timing/${{ matrix.sample }}.json")))))

(define-function ci/timing ()
  (list
    '("name" "Measure RBel suite")
    '("on" (("workflow_dispatch" null)))
    '("permissions" (("contents" "read")))
    (list "jobs" (list
      (list "build" (list '("runs-on" "ubuntu-latest")
        '("if" "github.ref == 'refs/heads/main'") '("timeout-minutes" 30)
        (list "steps" (list (ci/checkout 1)
          (ci/step "Build the native harness and CLI once"
            "mkdir -p tmp/timing
start=$(date +%s.%N)
export RBEL_IMAGE_CACHE=$RUNNER_TEMP/images
sh coworkers/rbel-bootstrap/build.sh tmp/timing/rbel-tests --test
sh coworkers/rbel-bootstrap/build.sh tmp/timing/rbel --no-pgo
printf '{\"started\":%s,\"finished\":%s}' \"$start\" \"$(date +%s.%N)\" > tmp/timing/build.json")
          (ci/timing-upload "tools" "tmp/timing/")))))
      (list "baseline" (ci/timing-workers "build" '("full-1" "full-2" "full-3")))
      (list "split" (ci/timing-workers "baseline" '("split-1" "split-2")))
      (list "report" (list '("runs-on" "ubuntu-latest") '("needs" "split")
        '("timeout-minutes" 5)
        (list "steps" (list (ci/checkout 1) ci/timing-download
          (ci/run "chmod +x tmp/timing/rbel
python3 config/time_suite.py report >> \"$GITHUB_STEP_SUMMARY\"")))))))))
```

## Generate or check

Validate names and IDs before rendering any files. The [shared generator](generate.rbel.md)
compares all eight files in check mode or stages them for replacement with rollback.

```rbel code=outputs
(define-function ci/render (workflow)
  (append ci/notice (std/yaml/encode workflow)))

(define-function ci/outputs ()
  (ci/validate)
  (list (list "infra/github/ci.json"
              (append (json/encode ci/names (ci/schema)) (list \lf)))
        (list ".github/workflows/rbel-tests.yml"
              (ci/render (ci/workflow)))
        (list ".github/workflows/jev-shadow.yml"
              (ci/render (ci/jev)))
        (list ".github/workflows/link-stack.yml"
              (ci/render (ci/link-stack)))
        (list ".github/workflows/rbel-timing.yml"
              (ci/render (ci/timing)))
        (list ".github/workflows/teamworkloop.yml"
              (ci/render (ci/packages)))
        (list ".github/CODEOWNERS" (ci/codeowners))
        (list "infra/github/rulesets.tf.json"
              (append (ci/encode-rulesets (ci/rulesets)) (list \lf)))))

(set ci/result (config/document "config/ci.rbel.md" ci/outputs))
```

From the repository root, build the CLI without PGO and regenerate all eight files.

```sh
mkdir -p tmp
sh coworkers/rbel-bootstrap/build.sh tmp/rbel --no-pgo
tmp/rbel config/ci.rbel.md
tmp/rbel config/ci.rbel.md --check
```

Commit the workflows, [job names](../infra/github/ci.json),
[CODEOWNERS](../.github/CODEOWNERS) and [rulesets](../infra/github/rulesets.tf.json)
together so GitHub and Terraform can use them without RBel. Regeneration changes files
locally. Coordinate a live rename with the ruleset update so pull requests
can still merge.
