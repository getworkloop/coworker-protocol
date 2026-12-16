# Hosting Hello Assistant

[Hello Assistant](hello-assistant.rbel.md) creates a conversation before
it needs Codex. A host can show that conversation immediately and start
the app server when the person sends a message.

| Step | Required behavior | What to check |
|---|---|---|
| Open | Keep one evaluator per workspace. Load named RBel documents with namespaces, exports and nested loads. Resolve `~cwp`, `~cwr`, repository paths under `~@/` and file-relative imports, including the model-response adapter. Run code blocks and skip examples. | Loading creates a graph, session and conversation without starting Codex. Another workspace gets separate state. |
| Send | Pass user text as data to `hello/say` or its underlying `cwr/send--prompt` using the existing session and conversation. Preserve Unicode, quotes and newlines. | RBel owns the message history, grants, inbox and reply. GraphQL can read the stored messages and deliver updates. |
| Launch | On first use, support `subprocess/start nil nil 'inherit "codex" "app-server"`. Use the signed-in local CLI with normal PATH, environment and working directory. Only on launch failure try `/Applications/ChatGPT.app/Contents/Resources/codex-cli/bin/codex` with the same argument. | Return four values in order — process, stdout reader, stdin writer and nil for inherited stderr. Keep diagnostics separate from JSON. |
| Write | Accept the stdin writer in `rbel/write-text`. Preserve two ordered writes for the JSON payload and its LF. Make the line available before waiting for a response. | Codex receives exactly one complete UTF-8 line per message. |
| Read | Support `subprocess/read-line` on stdout and `rbel/deadline` using monotonic time. Buffer partial UTF-8 and lines. Return one line at a time, retaining extra lines. A wait must leave Desktop responsive. | Distinguish the symbol `timeout` from nil at EOF. Keep the same deadline across notifications. Initialization gets 30 seconds, thread creation and turn completion each get 300 seconds. |
| Reuse | Preserve process, stream and server-list identity. `subprocess/status` returns `running` or a stable integer exit status. Serialize turns on this connection. | Two successful turns use one initialization and one continuing Codex thread. Both turns receive context via matched synthetic calls and results. |
| Recover and close | Preserve catchable RBel errors. Support `subprocess/kill process t` even after exit, `subprocess/wait` to reap, and `cls` on both pipes. Call `hello/stop` on workspace close. | A failed turn clears server state. The next message starts a new server. Verify cleanup on timeout, EOF and workspace close during a pending read. |

## Check the host

Use the [scripted pipe tests](../../rbel/integrations/typescript/subprocess_test.ts)
to check partial Unicode lines, timeouts, EOF and closing during a pending read.
A waiting reader must let other RBel threads run so a writer can make progress.

With a signed-in Codex CLI, ask the assistant to remember a word, then
ask for it back. Check the server lifecycle above. Force a failed turn and
confirm the next call starts a fresh server. Call `hello/stop` and check
that the child and pipes close.

See the [TypeScript host commands](../../rbel/integrations/typescript/README.md).
