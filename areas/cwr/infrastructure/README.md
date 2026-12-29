## Change the service

Edit [service.rbel.md](service.rbel.md) to change how the CWR chat host
starts or which files it needs. From the repository root, run
`bin/codegen` with Python 3 and `rbel` on your `PATH`. It updates the
[manifest](service.generated.json) and other registered outputs.
Use `--check` to compare without writing. Review the diff and commit
the generated files with their sources.

```sh
bin/codegen
bin/codegen --check
git diff -- areas/cwr/infrastructure/service.generated.json
```
