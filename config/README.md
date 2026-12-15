# Repository configuration

Use RBel by default for new repository configuration. Define shared values
once and generate the files each tool reads. For example, changing the
workflow name in [CI](ci.rbel.md#workflow-and-job-names) updates the native
workflow, Jev’s replay trigger and the names Terraform reads together.

| Edit | Generated files |
| --- | --- |
| [CI](ci.rbel.md) | `.github/workflows/rbel-tests.yml`, `.github/workflows/jev-shadow.yml`, `infra/github/ci.json` |
| [Worker](wrangler.rbel.md) | `experiments/async-host/wrangler.toml` |
| [Website](../site/site.rbel.md) | `site/site.json` |

From the repository root, run the document you edited. For example, to
regenerate CI and then check it without writing files, run

```sh
rbel config/ci.rbel.md
rbel config/ci.rbel.md --check
```

Commit the source and generated files together. If a check reports a stale
file, run the regeneration command it prints and review the diff.

For a new configuration, follow the [Worker example](wrangler.rbel.md).
Return the output paths and contents from a function that validates the
settings without writing files. Pass it to [`config/run`](generate.rbel.md)
and run the document with `--check` in CI.
