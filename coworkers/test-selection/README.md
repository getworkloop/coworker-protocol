# Would Jev have caught the regression?

This coworker evaluates a proposed test selection against a completed native
suite. The required CI workflow still runs every test. No prediction can
change a check or merge a PR.

Use the module-qualified Rust test names as the catalog. Sort the names so
completion order gives no hint about failures. By default Jev sees those names and
the tested merge diff against its first parent, excluding archived benchmark
results and the performance experiment log. It receives no test output.
The trial runs after CI so it can include generated tests and work without a
second build or a model credential on the PR runner. It cannot save CI time
yet.

Only an explicit `skip` can remove a test from the proposed list. Keep
the document scanner, named code and shared-program smoke tests even then.
Send up to four Decisions requests concurrently with 64 questions per batch.
Select everything for an empty diff, over 96,000 bytes of diff, over 20
batches, no provider, or any incomplete batch. Exclude fallback runs from
accuracy measurements. Reject partial logs and filtered suites.

## Include RBel examples

For a checkout matching the tested revision, run
`coworkers/bin/rbel --test --catalog > tmp/examples.json` and add
`--catalog tmp/examples.json` to the shadow command below. Jev receives
the description and executable example for each uniquely matching native
test name. Inspect the examples along with the diff before live scoring.
The catalog is optional and never changes the list of native tests.

To score standalone examples (including cases with no Rust counterpart),
supply stdout from the full `coworkers/bin/rbel --test` run as the log
and its matching catalog. The reported time sums the individual example
times and excludes discovery. A partial run or mismatched name list fails.

## Replay a PR

Run from the repository root with Python 3.11+, Git and authenticated GitHub
CLI. Run 49019618900 had three failing native tests. Try 49364110785 for
a passing suite. Logs must still be available from GitHub.

```sh
trial=coworkers/test-selection
out=tmp/jev-49019618900
python3 -I "$trial/prepare.py" 49019618900 "$out"
python3 -I "$trial/shadow.py" "$out/suite.log" "$out/change.diff" --output "$out/report.json"
python3 -B -m unittest discover -s "$trial"
```

The default run stays offline after preparation. Inspect the public diff
before sending it to OpenRouter. For live scoring, set `JEV_OPENROUTER_REF`
to an approved 1Password field reference and run

```sh
OPENROUTER_API_KEY="$JEV_OPENROUTER_REF" op run -- python3 -I "$trial/shadow.py" \
  "$out/suite.log" "$out/change.diff" --output "$out/report.json" --live
```

Review missed failures, selected counts, latency and reported cost. Missing
cost means unknown. To measure execution time on a trusted, passing revision,
supply its matching prebuilt Rust test binary locally, outside 1Password.

```sh
python3 -B "$trial/measure.py" "$out/report.json" /path/to/rbel-tests
```

This runs the full binary and then the proposed exact names. Both must pass
and match their expected test lists. Repeat to check noise and cache effects.
Compare decision latency with compile time separately. Test count alone
cannot predict wall time.

## GitHub trial

Use the **Jev test selection trial** workflow on main with a completed
same-repository RBel PR run ID. It checks out main and reads the PR as
Git objects. The job summary reports the comparison. The PR job runs only
offline unit tests.

For live scoring, restrict the `jev-shadow` environment to main. Give a
dedicated read-only 1Password service account access only to a trial vault
with a spending-limited OpenRouter key. Store its service account token in
the environment secret `OP_JEV_READ_TOKEN` and the field reference in
the environment variable `JEV_OPENROUTER_REF`. No OpenRouter key goes
in GitHub settings. After manual validation, set the repository variable
`JEV_SHADOW_ENABLED=true` to score completed same-repository PR runs.
Leave it unset to keep automatic replay off.
