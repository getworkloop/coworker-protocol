# GitHub rulesets

Edit [CI](../../config/ci.rbel.md#github-rulesets) and run
`rbel config/ci.rbel.md` from the repository root. Commit the generated
[rulesets](rulesets.tf.json), [check names](ci.json), [CODEOWNERS](../../.github/CODEOWNERS)
and workflows together. Keep the provider, backend and existing import in
[main.tf](main.tf). The separate Linear main history ruleset stays outside
Terraform because the provider cannot represent all its fields.

## Rollout

Confirm that the visible `@getworkloop/production-controls` team has explicit
write access before relying on CODEOWNERS. Once CODEOWNERS lands on main,
check that GitHub requests the team on a PR touching a protected file.
Review the plan for one new code owner rule and no replacement of existing
rules. After apply, verify that a covered PR waits for team approval, an
unrelated PR needs no approval, and the team can override review only via PR.

The `wlp-mono` Terraform R2 runner executes this root with its existing GitHub
App and a separate R2 state key. Merge the workflow and this configuration
first, then run the `coworker-protocol` target in plan mode. Confirm the plan
and GitHub App access before dispatching apply. The runner checks that this
checkout matches `coworker-protocol` main before planning and applying.

Changing this directory on main changes what the shared runner executes with
the GitHub App credential. Review these changes accordingly.
