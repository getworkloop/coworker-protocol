# Run a local coworker action

The repository's `.envrc` puts [the launcher](../bin/cwr) on PATH alongside
`rbel`. From the repository root with direnv active, try these read-only examples.
The launcher builds the host and interpreter on first use and rebuilds
when a source file is newer than the host.

```sh
cwr calendar find-time --minutes 30
cwr config check
cwr config check --target ci
```

Without direnv, use `coworkers/bin/cwr` directly or run
`export PATH="$PWD/coworkers/bin:$PATH"` from the repository root.
For a fresh build, enter the development shell with `nix develop`.
If another CLI shares the name, check `command -v cwr` before running it.

The calendar returns `((start "Tuesday 10 am") (minutes 30))` offline.
`cwr config check` compares all [generated files](../../config/README.md)
and returns `((target "all") (exit_code 0))` when they match. Add
`--target ci` to check only the workflows, CODEOWNERS and GitHub Terraform outputs. A stale
or missing file fails the check and leaves the checkout unchanged.

Run `cwr config generate` to update the generated files. Review the diff before
committing. The local caller has a separate `write-config` grant for this
action. Removing that grant keeps checking available and hides generation
from help.

Both actions use the RBel executable selected by `RBEL` (defaults to the
sibling `cwr-rbel` built alongside the host, then `rbel` on PATH).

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

## Duplicate and edit a coworker on a saved graph

The [offline example](../../projects/runtime-coworkers/cwr.rbel.md) starts
with one message in an existing conversation. From the repository root in
the development shell, build the SQLite host and try these commands.

```sh
cargo build --locked --manifest-path projects/rbel-log/Cargo.toml --config 'profile.dev.package.rbel-host.opt-level=3'
cd projects/runtime-coworkers
db="$(mktemp -d)/graph.sqlite"
cwr() { ../../coworkers/bin/cwr --graph "$db" --json graph "$@"; }
cwr edit-coworker --name assistant --default alternate --instructions "Run the tests"
cwr duplicate-coworker --name reviewer --from assistant
cwr show-coworker reviewer
cwr edit-coworker --name reviewer --instructions "Check restart behavior" --model C
cwr show-coworker reviewer
cwr show-coworker assistant
cwr list-coworkers
python3 test.py
```

Reviewer starts with both integrations and selects `reviewer/alternate`.
The second edit changes only Reviewer. Each command reopens the saved graph.
The example uses offline adapters and model names A, B and C.

Any graph member can duplicate a coworker or edit any coworker’s instructions,
model and default integration, including Assistant’s. CWR records who made
each change. Edits leave grants and review rules in place.
Use `--default` to select an integration before
applying any instructions and model in the same edit. `show-coworker`
requires access to the declaration and shows the default, integration
names, adapters, instructions and models. The roster is available to all
members. Conversation membership stays the same.

CWR saves the configuration in the graph. The host supplies adapter code
and registers custom action contracts and handlers in `action_code`.
See the [Office example](../../projects/runtime-coworkers/office.rbel.md).
The built-in reply action needs no extra setup.

Use a trusted project with a `project/graph-session` function that opens
the single-writer log with `graph-log/open` and returns the caller's
session. Each process loads the project from the current directory.
Use a dedicated file for each graph. Rebuild the log host after changing
the runtime or terminal adapter.

### Run a file of RBel requests

[builder.rbel](../../projects/runtime-coworkers/builder.rbel) copies Assistant,
gives the copy its own instructions, and lists the coworkers on the graph.
The CLI and the [connected test client](../../projects/teamworkloop/coworker-requests.rbel.md)
can run the same file.

```rbel
(duplicate-coworker (from assistant) (name builder))
(edit-coworker (name builder) (instructions "Run the tests after each change."))
(list-coworkers)
```

In each request, the operation comes first. The remaining pairs name the
fields, so `(from assistant)` always identifies the source, even if it
comes after `(name builder)`.

After [building the log host](#duplicate-and-edit-a-coworker-on-a-saved-graph),
run the file on a fresh graph from `projects/runtime-coworkers`.

```sh
db="$(mktemp -d)/graph.sqlite"
../../coworkers/bin/cwr --graph "$db" --rbel graph run builder.rbel
```

The CLI returns one RBel array in request order. The first two replies
each contain `(object ("ref" "builder"))`. Look for `builder` and its
`respond_to--message` action in the final roster. Use `--rbel` with any
graph command to read structured RBel data. Existing scripts can still
use `--json` or omit the flag for the original output.

Reopen the graph to check that Builder kept the new instructions and
Assistant kept its original ones.

```sh
../../coworkers/bin/cwr --graph "$db" graph show-coworker builder
../../coworkers/bin/cwr --graph "$db" graph show-coworker assistant
```

#### Edit a different integration

To use model C on Builder’s other integration, add this request before
`(list-coworkers)` and run the file on a fresh graph.

```rbel
(edit-coworker (name builder) (default builder/alternate) (model "C"))
```

CWR selects the integration before applying the model or instructions.
Each field can appear once, in any order.

| Field | What to write |
| --- | --- |
| `name` | A lowercase ASCII letter followed by up to 63 lowercase ASCII letters, digits, underscores, or hyphens. CWR reserves `nil`. |
| `from` | The source coworker’s symbol, up to 128 ASCII letters, digits, underscores, periods, slashes, or hyphens. |
| `default` | An integration symbol on the coworker being edited. |
| `instructions`, `model` | Quoted text with at least one nonspace character. |

#### If a request fails

Both clients check the whole file before making changes. A repeated field
in the last request prevents the first request from running.

Once execution begins, each successful change stays on the graph. If
the edit fails after Builder was created, fix the edit and run it on its
own. Repeating the original file would try to create Builder again.

#### Compare the two clients

From the repository root with Deno 2.9 or newer on PATH, run the test
that compares replies and saved settings after a restart.

```sh
python3 projects/teamworkloop/test_coworkers.py Discovery.test_same_rbel_file -v
```

### Read a saved roster as JSON

Use `--json` after the database path. Each successful command writes one
JSON value to standard output. Errors go to standard error and return a
nonzero exit status. From the example directory, try a fresh graph.

```sh
db="$(mktemp -d)/graph.sqlite"
../../coworkers/bin/cwr --graph "$db" --json graph duplicate-coworker --name reviewer --from assistant
../../coworkers/bin/cwr --graph "$db" --json graph list-coworkers
```

Creation returns `{"ref":"reviewer"}`. Listing returns an array with a
stable reference and the declared action names for each coworker. A
coworker with no actions has an empty array.

```json
[
  {"ref":"person","actions":[]},
  {"ref":"assistant","actions":["respond_to--message"]},
  {"ref":"clock","actions":[]},
  {"ref":"reviewer","actions":["respond_to--message"]}
]
```

Use the reference to identify each coworker. The action list describes
what the coworker can do. CWR checks permission when a caller requests
an action.
