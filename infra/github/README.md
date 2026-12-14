# GitHub ruleset

`main.tf` defines the required RBel test check in its own ruleset. The existing
Linear main history ruleset remains independently managed and is not imported
or changed. The check must run successfully on a pull request before the new
ruleset is applied.

The required name comes from [ci.json](ci.json). Edit the [RBel source](../../config/ci.rbel.md)
and regenerate both the workflow and JSON together.

The `wlp-mono` Terraform R2 runner executes this root with its existing GitHub
App and a separate R2 state key. Merge the workflow and this configuration
first, then run the `coworker-protocol` target in plan mode. Confirm the plan
and GitHub App access before dispatching apply. The runner checks that this
checkout matches `coworker-protocol` main before planning and applying.

Changing this directory on main changes what the shared runner executes with
the GitHub App credential. Review these changes accordingly.
