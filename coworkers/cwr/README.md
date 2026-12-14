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
[terminal adapter](../../areas/cwr/adapters/terminal.rbel.md). For software actions, the project
defines `project/open`, returning a fresh graph with a `person` participant.
The host opens that session. The example uses local fixture grants and
synchronous software handlers. These example software actions run in memory.

Use `cwr COWORKER ACTION [--field value ...]` with exact declared names.
The adapter reads the contract's `input` fields, currently strings and
decimal integers. It rejects unknown, duplicate and missing required flags.
CWR checks the grants and validates the resulting record. The command
prints the result record and fails on a request error or nonzero
`exit_code`. Only the project defines the actions and their execution routes.

## Continue a local conversation

In this checkout, the first post creates a graph with one conversation.
Two terminals on the same machine can use different declared participants.

```sh
cwr conversation send --text "Ready for review" --request-id review-1
cwr --as assistant conversation send --text "Reading now"
cwr --json conversation history
cwr graph status
```

The default chat participant is `you`. Anyone who controls this trusted
local account can select either participant. CWR checks that participant's
grants and resource access. This example offers no login or isolation
between operators of the same local account.

Use the same request ID and text to recover a receipt after restart.
Reusing the ID with different text fails. Without an ID each post is new.
To share a graph with another trusted checkout on this host, run
`cwr graph bind --id ID` there with the ID printed by `graph status`.
This replaces that checkout's selection and keeps its previous database.

The host keeps checkout paths in `bindings.json` and databases in
`graphs/<id>/graph.sqlite` under `$XDG_DATA_HOME/coworker-protocol/cwr`
(default `~/.local/share/coworker-protocol/cwr`). Reusing the same canonical
directory path reuses its binding. A missing bound database is an error.
Keep SQLite files on a local filesystem. The host serializes graph changes,
stores the latest records and receipts together, and restores them over
the project's initial declarations. The adapter currently loads the complete
local conversation and its work records on each command.

## Ask Hello Assistant

Use a signed-in Codex CLI. If CWR cannot launch `codex` on PATH, it tries
`/Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex`.
Each command starts a fresh provider
session with the visible conversation through the source message.

```sh
cwr assistant say --text "Remember the word pineapple." --request-id first
# Close the terminal, reopen the same checkout and run
cwr assistant say --text "What word did I ask you to remember?" --request-id second
cwr --json conversation history
```

The `you` participant can request a turn. The assistant can post but cannot
request another turn. To select an available model for these calls, set
`CWR_CODEX_MODEL`. Otherwise Codex uses its configured model.

CWR commits the question and pending invocation before calling Codex and
releases the graph lock during the call. Other clients can post meanwhile.
On completion the reply links to the question even if someone posted later.
A retry with the same ID and text returns the recorded answer. An interrupted
invocation can remain pending. Recovery never automatically calls Codex
again. Use a new ID to request another turn after a failure.

## Interactive chat

Run `cwr assistant chat` as `you`. The terminal displays the current
conversation. Type a message and press Return to stream the answer.
Use `/history` to refresh the transcript, including messages from other
clients. Use `/quit` or Ctrl-D to exit. Opening chat alone creates no graph.

Press Ctrl-C during a reply to stop that turn and keep chatting. Only
finished replies enter the transcript. If the question was saved before
interruption, `/history` and the next session show a pending request with
a command such as `/retry 3`. Run that command to ask Codex again using
the original question and its history. CWR refuses retries of active or
completed replies. A retry starts a new provider call and cannot undo or
deduplicate external effects from the interrupted call.

## Verify

With the host built, use a compiled RBel interpreter for the isolated tests.

```sh
python3 -B coworkers/cwr/test.py -v
python3 -B coworkers/cwr/test_local.py -v
python3 -B coworkers/cwr/test_assistant.py -v
```
