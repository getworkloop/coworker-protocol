# Hello Assistant in Desktop

The first milestone is a two-message conversation in the existing Desktop UI. Load [Hello Assistant](https://github.com/getworkloop/coworker-protocol/blob/1a64647e/areas/cwr/scenarios/hello-assistant.rbel.md) unchanged, ask Codex to remember a word, then ask for it back. Both replies should appear once through the existing GraphQL subscription. Closing the workspace should leave no Codex child running.

## What the host must provide

| Step | Required behavior | What to check |
|---|---|---|
| Open | Keep one evaluator per workspace. Load named RBel documents with namespaces, exports and nested loads. Resolve `~cwp`, `~cwr`, repository paths under `~@/` and file-relative imports, including the model-response adapter. Run code blocks and skip examples. | Loading creates a graph, session and conversation without starting Codex. Another workspace gets separate state. |
| Send | Pass user text as data to `hello/say` or its underlying `cwr/send--prompt` using the existing session and conversation. Preserve Unicode, quotes and newlines. | RBel owns the message history, grants, inbox and reply. GraphQL can read the stored messages and deliver updates. |
| Launch | On first use, support `subprocess/start nil nil 'inherit "codex" "app-server"`. Use the signed-in local CLI with normal PATH, environment and working directory. Only on launch failure try `/Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex` with the same argument. | Return four values in order — process, stdout reader, stdin writer and nil for inherited stderr. Keep diagnostics separate from JSON. |
| Write | Accept the stdin writer in `rbel/write-text`. Preserve two ordered writes for the JSON payload and its LF. Make the line available before waiting for a response. | Codex receives exactly one complete UTF-8 line per message. |
| Read | Support `subprocess/read-line` on stdout and `rbel/deadline` using monotonic time. Buffer partial UTF-8 and lines. Return one line at a time, retaining extra lines. A wait must leave Desktop responsive. | Distinguish the symbol `timeout` from nil at EOF. Keep the same deadline across notifications. Initialization gets 30 seconds, thread creation and turn completion each get 300 seconds. |
| Reuse | Preserve process, stream and server-list identity. `subprocess/status` returns `running` or a stable integer exit status. Serialize turns on this connection. | Two successful turns use one initialization and two fresh Codex threads. The second prompt contains the conversation history. |
| Recover and close | Preserve catchable RBel errors. Support `subprocess/kill process t` even after exit, `subprocess/wait` to reap, and `cls` on both pipes. Call `hello/stop` on workspace close. | A failed turn clears server state. The next message starts a new server. Verify cleanup on timeout, EOF and workspace close during a pending read. |

## Where the work lies

- **RBel embedding** — Native [subprocess support](https://github.com/getworkloop/coworker-protocol/blob/1a64647e/coworkers/rbel-bootstrap/subprocess.rs#L295-L299) rejects launch on non-Unix targets including Wasm. The [RBel wrappers](https://github.com/getworkloop/coworker-protocol/blob/1a64647e/areas/rbel/subprocess.rbel.md) call `rbel/subprocess`. Registering a named JSON callback alone will not redirect these calls or make its handles valid for stream writes and closes. Verify that document loading, persistent state and asynchronous waits work together in one evaluator. The experimental dispatcher can resume waits, but a host error can terminate evaluation before RBel cleanup runs.
- **Codex adapter** — Keep [wire handling](https://github.com/getworkloop/coworker-protocol/blob/1a64647e/areas/cwr/adapters/codex-app-server.rbel.md) and [turn handling](https://github.com/getworkloop/coworker-protocol/blob/1a64647e/areas/cwr/adapters/codex-model.rbel.md) in RBel. They already initialize the server, match IDs, handle early notifications and select the final non-commentary assistant text. Server-initiated requests currently fail. Test with a simple text prompt that requires no tools.
- **CWR and Desktop** — The scenario opens a REPL session as `you`. Confirm Desktop uses that identity and conversation without creating duplicates. The helper returns final text. Verify the subscription against actual CWR records, including author and reply linkage. No token stream is required for this check.

## Verification order

1. Load the unchanged scenario in Wasm and inspect the conversation before sending. Verify the local document loader independently of process access.
2. Exercise the pipe boundary with a scripted child. Split a Unicode line across reads, combine two lines in one read, then simulate EOF and a timeout. Use the existing [reuse check](https://github.com/getworkloop/coworker-protocol/blob/1a64647e/areas/cwr/adapters/codex-reuse-check.rbel.md) for expected lifecycle behavior. Its mocks bypass real pipes.
3. Run the two-turn Desktop check above with a signed-in Codex installation. Repeat after a forced child exit and verify cleanup.

This catalog covers the operations called by Hello Assistant. It leaves the bridge design, general command execution, cancellation UI, parallel turns, persistence and packaging open.

## Local evidence

Inspected the coworker-protocol checkout at 1a64647e with local async changes. In the local Python Wasmtime bridge, creating a 30-second deadline succeeded. A launch probe with a nonexistent program returned “subprocesses require a native Unix host” before executable lookup. Direct file load could not see the scenario. Supplying the scenario as a named document reached its imports and failed at line 23 on the nested Codex app-server document. The default Python host has no repository directory mounted. This establishes a source access requirement, not a parser diagnosis. No live Codex request or Desktop test was run.
