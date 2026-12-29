# Repository configuration

Use RBel by default for new repository configuration. Define shared values
once and generate the files each tool reads. For example, changing the
workflow name in [CI](ci.rbel.md#workflow-and-job-names) updates the native
workflow, Jev’s replay trigger and the names Terraform reads together.

[bin/codegen](../bin/codegen) regenerates the files below and the
[CWR chat host manifest](../areas/cwr/infrastructure/README.md).
When the checkout includes the CWR package definition, the command
also generates `areas/cwr/infrastructure/default.nix` from
`package.rbel.md`. Use `bin/codegen --check` to check all outputs
without writing.

To work on configuration alone, use [the local config coworker](../coworkers/cwr/README.md)
to check or regenerate the files from the repository root.
`cwr config check` is read-only and
`cwr config generate` updates the files listed below. Add `--target ci` to the
check command to limit it to the workflows, CODEOWNERS and GitHub Terraform outputs.

To use RBel directly, run `rbel config/all.rbel.md` to regenerate the
files listed below. Run `rbel config/all.rbel.md --check` for the same read-only
comparison CI uses. A failed check lists every stale or missing file.

| Edit | Generated files |
| --- | --- |
| [CI](ci.rbel.md) | `.github/workflows/rbel-tests.yml`, `.github/workflows/jev-shadow.yml`, `.github/workflows/link-stack.yml`, `.github/workflows/rbel-timing.yml`, `.github/workflows/teamworkloop.yml`, `infra/github/ci.json`, `.github/CODEOWNERS`, `infra/github/rulesets.tf.json` |
| [Worker](wrangler.rbel.md) | `experiments/async-host/wrangler.toml` |
| [Website](../site/site.rbel.md) | `site/site.json` |
| [TypeScript Wasm build](../areas/rbel/integrations/typescript/build-wasm.rbel.md) | `areas/rbel/integrations/typescript/build-wasm.sh` |

Run a single document to update or check just its outputs. For CI, use

```sh
rbel config/ci.rbel.md
rbel config/ci.rbel.md --check
```

The required PR check fails when generated files are stale or missing.
Run `cwr config generate`, review the diff, and commit the updated files
alongside the RBel source.

For a new configuration, follow the [Worker example](wrangler.rbel.md).
Return the output paths and contents from a function that validates the
settings without writing files. Pass it to [`config/document`](generate.rbel.md).
Load the document in [all.rbel.md](all.rbel.md) and include its outputs in
`config/outputs` so CI checks them too.

Include the document and its output paths in `CONFIG` in
[bin/codegen](../bin/codegen) so `--paths` lists both sides of a change.

For a document that writes one file to standard output, add a
`(source, output)` pair to `STDOUT_GENERATORS` in the same script.
Follow the [service example](../areas/cwr/infrastructure/service.rbel.md).
The script compares the exact bytes, including the final newline.
