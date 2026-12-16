# Pick RBel tests for a pull request

Set the repository variable `JEV_ACTIVE=true` to select tests on first runs
of same-repository PRs targeting main. Set it to `false` to go back to full
PR runs. Main, forks and reruns always run every test.

While the PR builds, the Jev workflow on main reads the proposed merge as
Git objects. It extracts named examples without running candidate code.
Only the trusted job has model credentials. The PR runner looks for that
run’s completed decision, checks the merge SHA and sorted catalog digest,
and compares each native example ID and test body with the compiled harness.
Descriptions and ordering can change. Missing or inconsistent data runs the
full suite. A selected test failure still fails CI.

The PR job summary shows selection cost, decision latency and suite wall
time. Main compares failures and suite duration only when the PR and main
trees and catalogs match. The timing difference excludes build time and
can vary with runner load. Manual replays of older Rust logs match recorded
outcomes to current references by exact native name. A missing failure
invalidates the comparison.

Use the rooted references from `rbel test --catalog`. Each question includes
the test description and example. Sort the references so completion order
gives no hint about failures. Jev sees the merge diff against its first parent,
excluding archived benchmark results and the performance experiment log.
It receives no test output.
Only an explicit `skip` can remove a test from the proposed list. Keep
the document scanner, named code and shared-program smoke tests even then.
Send up to four Decisions requests concurrently with 64 questions per batch.
Select everything for an empty diff, over 96,000 bytes of diff, over 20
batches, no provider, or any incomplete batch. Exclude fallback runs from
accuracy measurements. Reject partial logs and filtered suites.

## Pick tests before a run

Run from the repository root with a diff in `tmp/change.diff`. This example
stays offline and falls back to every test. Add `--live` only in an approved
scoring environment. Inspect the catalog and diff first. Run the tests in
a separate environment without model credentials.

```sh
coworkers/bin/rbel test --catalog > tmp/catalog.json
python3 -I coworkers/test-selection/shadow.py --pick --catalog tmp/catalog.json \
  tmp/change.diff --output tmp/plan.json
python3 - <<'PY'
import json, subprocess
plan = json.load(open("tmp/plan.json"))
refs = plan["selected"]
subprocess.run(["coworkers/bin/rbel", "test", *([] if plan["fallback"] else refs)], check=True)
PY
```

A replay uses the same catalog with stdout from a full run. Timings count
the native batch once and sum the standalone examples. The runner reports
no individual native durations. Missing, duplicate or partial results fail
the comparison.

## Replay a PR

Run from the repository root with Python 3.11+, Git and authenticated GitHub
CLI. Run 49019618900 had three failing native tests. Try 49364110785 for
a passing suite. Logs must still be available from GitHub.

```sh
trial=coworkers/test-selection
out=tmp/jev-49019618900
python3 -I "$trial/prepare.py" 49019618900 "$out"
set --
if [ -f "$out/catalog.json" ]; then set -- --catalog "$out/catalog.json"; fi
python3 -I "$trial/shadow.py" "$@" "$out/suite.log" "$out/change.diff" --output "$out/report.json"
python3 -B -m unittest discover -s "$trial"
```

The default run stays offline after preparation. Inspect the public diff
before sending it to OpenRouter. For live scoring, set `OPENROUTER_API_KEY_REF`
to an approved 1Password field reference and run

```sh
OPENROUTER_API_KEY="$OPENROUTER_API_KEY_REF" op run -- python3 -I "$trial/shadow.py" \
  "$@" "$out/suite.log" "$out/change.diff" --output "$out/report.json" --live
```

Review missed failures, selected counts, latency and reported cost. Missing
cost means unknown. To measure execution time on a trusted, passing revision,
supply the matching RBel launcher locally, outside 1Password. For historical
native-only runs, supply the prebuilt Rust test binary instead.

```sh
python3 -B "$trial/measure.py" "$out/report.json" coworkers/bin/rbel
```

This runs the full binary and then the proposed exact names. Both must pass
and match their expected test lists. Repeat to check noise and cache effects.
Compare decision latency with compile time separately. Test count alone
cannot predict wall time.

## Replay on GitHub

Use the **Jev test selection trial** workflow on main with a completed
same-repository RBel PR run ID. It checks out main and reads the PR as
Git objects. The job summary reports the comparison. The PR job runs only
offline unit tests.

For live scoring, use the shared `agents` environment restricted to `main`.
Use a read-only 1Password service account scoped to the vault needed by
the approved workflows. Store its service account token in
the environment secret `OP_SERVICE_ACCOUNT_TOKEN` and the field reference in
the environment variable `OPENROUTER_API_KEY_REF`. No OpenRouter key goes
in GitHub settings. After manual validation, set the repository variable
`JEV_SHADOW_ENABLED=true` to score completed same-repository PR runs when active selection is off.
Leave it unset to keep automatic replay off.

## Check Jev against known failures

Run `python3 -B coworkers/test-selection/benchmark.py` to validate the
fixtures offline. To request live predictions, dispatch the Jev workflow on
main with `run_id=benchmark`. This uses the current catalog and makes one
prediction per change. It has no effect on PR selection.

The 30 synthetic changes in `regressions.jsonl` each force a different Rust
function to return None. At d9cc1502 we tested the functions individually
using a test-only switch in an isolated build. We chose one failing test per
change before scoring, using distinct tests and covering 22 source files.
To reproduce one pair, use a disposable checkout of that revision, build with
`sh coworkers/rbel-bootstrap/build.sh /tmp/jev-tests --test`, and run
`/tmp/jev-tests --exact '<witness>'` with the row's Rust name. Apply the row's
diff with `git apply -C1`, rebuild and repeat. The test should pass then fail.

Jev receives only the diff and the catalog. A skipped witness is a missed
failing test. Other selected tests might still catch the change. Count
full selections and incomplete predictions separately. These examples probe
one kind of regression and cannot establish the miss rate on real PRs.

### Check predictions

When CI starts, main's check-shadow job publishes JEV_CHECK_PLAN for a
same-repository PR. Each consuming job checks the run, merge SHA, complete
catalog and dependencies before emitting skip outputs. A missing plan, rerun,
fork, main push, or change to CI configuration or the selector runs all check
groups. The existing per-test picker still applies inside a selected suite.
A skipped suite also skips its smoke tests. Runtime input changes force the
native build and suite. Configuration, integrity and default build checks
remain required. Set repository variable JEV_CHECKS to false to disable group
selection independently of JEV_ACTIVE. Manual replay remains available.

To replay a historical run from main, use

    gh workflow run jev-shadow.yml --ref main -f run_id=checks:49715826350

Read JEV_CHECKS in the job log. A null fallback with nonzero requests means a
live prediction. Count failures by check group. Unmapped failures (such as setup)
and unobserved groups provide no evidence of accuracy. The aggregate gate is
excluded to avoid counting a failure twice. Omitted step seconds sum observed
durations across parallel jobs and exclude setup. They measure potential runner
savings only. The native suite reflects the tests actually run on the PR.

### Completed check feedback

The read-only check-feedback job in Jev test selection trial runs after
same-repository PR and main CI. Look for JEV_CHECK_FEEDBACK and the job
summary. Only groups recorded by a consuming job and actually skipped by
Actions count. If a preceding step fails, subsequent skips provide no evidence.

On main the reporter matches the merged PR head, source tree and check catalog.
Missed groups failed on main after a PR skip. Unverified groups lack a complete
main result. Unknown or unmatched runs provide no overall accuracy claim.
Gate seconds run from workflow creation through the required gate succeeding.
The delta is main minus PR, including queue time and normal runner variation.
It is unavailable if either gate did not pass or the timing involves a rerun.

Run `python3 -B coworkers/test-selection/feedback.py --recent` with GitHub CLI
access to summarize the latest 100 Jev workflow_run events. Count each PR
workflow run once. Full fallback rate excludes policy, inactive and unknown
runs. Partial fallback means some jobs used a prediction while others fell
back. Logs are subject to GitHub retention.
