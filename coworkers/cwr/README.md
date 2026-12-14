# Run a local coworker action

From the repository root in the development shell, build the dedicated
Rust host and run either example. Use the explicit path to avoid picking
up another installed command named `cwr`.

```sh
sh coworkers/cwr/build.sh
tmp/cwr calendar find-time --minutes 30
tmp/cwr config check --target ci
```

The first command after the build asks a fictional calendar for a slot.
It returns `((start "Tuesday 10 am") (minutes 30))`. The second runs the
repository's existing read-only check using the RBel executable selected
by `RBEL` (defaults to the sibling `cwr-rbel` built alongside the host,
then `rbel` on PATH). A current checkout returns
`((target "ci") (exit_code 0))`. A stale output fails the command and
leaves both files untouched. The calendar needs no separate interpreter.

## Project contract

Running the executable loads [cwr.rbel.md](../../cwr.rbel.md) in the
current directory as trusted code with your local access. Only run it in a
project you trust. It does not search parent directories or ask for confirmation.

The [host](main.rs) embeds RBel, CWP, CWR, the software adapter and the
[terminal adapter](../../areas/cwr/adapters/terminal.rbel.md). The project
defines `project/open`, returning a fresh graph with a `person` participant.
The host opens that session. The example uses local fixture grants and
synchronous software handlers. No graph history survives exit.

Use `cwr COWORKER ACTION [--field value ...]` with exact declared names.
The adapter reads the contract's `input` fields, currently strings and
decimal integers. It rejects unknown, duplicate and missing required flags.
CWR checks the grants and validates the resulting record. The command
prints the result record and fails on a request error or nonzero
`exit_code`. Only the project defines the actions and their execution routes.

## Verify

With the host built, use a compiled RBel interpreter for the isolated tests.

```sh
python3 -B coworkers/cwr/test.py -v
```
