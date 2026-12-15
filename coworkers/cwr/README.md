# Run a local coworker action

The repository's `.envrc` puts [the launcher](../bin/cwr) on PATH alongside
`rbel`. From the repository root with direnv active, run either example.
The launcher builds the host and interpreter on first use and rebuilds
when a source file is newer than the host.

```sh
cwr calendar find-time --minutes 30
cwr config check --target ci
```

Without direnv, use `coworkers/bin/cwr` directly or run
`export PATH="$PWD/coworkers/bin:$PATH"` from the repository root.
For a fresh build, enter the development shell with `nix develop`.
If another CLI shares the name, check `command -v cwr` before running it.

The first command asks a fictional calendar for a slot.
It returns `((start "Tuesday 10 am") (minutes 30))`. The second runs the
repository's existing read-only check using the RBel executable selected
by `RBEL` (defaults to the sibling `cwr-rbel` built alongside the host,
then `rbel` on PATH). A current checkout returns
`((target "ci") (exit_code 0))`. A stale output fails the command and
leaves both files untouched. The calendar needs no separate interpreter.

## Discover local actions

In a trusted project, start with the full list, then narrow it to one
coworker or action. Help loads the project without running any handlers.

```sh
cwr --help
cwr config --help
cwr config check --help
```

The list includes actions with a software handler on the default route
when the caller has the action capability and can read outcomes. Brackets
mark optional flags. Add a string `description` to the action contract and
an `(example "ci")` entry to each input field to show a complete example.
The project still validates the actual values at invocation time.

Put `--json` first to get an array of matching action descriptions or
a result object. The examples use flat result records with string and
integer values. Errors go to stderr and the exit status indicates failure.

```sh
cwr --json config check --help
cwr --json calendar find-time --minutes 30
```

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
