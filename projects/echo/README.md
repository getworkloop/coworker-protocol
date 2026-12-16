# Ask a local coworker

## Run three processes

From the repository root in `nix develop`, run one command per terminal.
Use the same local database in all three. The example uses a new filename
because the Echo delegation grant changes the graph revision to `echo-v2`.
Keep any v1 files separate. There is no automatic migration.

```sh
RBEL_LOG=projects/echo/.rbel.sqlite-v2 coworkers/bin/rbel run projects/echo console
RBEL_LOG=projects/echo/.rbel.sqlite-v2 coworkers/bin/rbel run projects/echo echo
RBEL_LOG=projects/echo/.rbel.sqlite-v2 coworkers/bin/rbel run projects/echo mirror
```

Wait for both workers to print `ready`. Stop Echo with Ctrl-C. In the
console, enter these expressions one at a time.

```lisp
(submit 'echo "hello")
(ask 'mirror "abc")
(history)
```

`submit` returns a response reference as soon as the message and request
commit together. `ask` waits for a reply, so Mirror returns `"cba"` while
Echo is down. Restart Echo with the same command. Run `(history)` again
after it catches up. You should see one Echo reply, `"HELLO"`.

Try `(ask 'echo "?abc")`. The leading `?` tells Echo to request a reply
from Mirror on the same message. Mirror replies `"cba?"` and Echo returns
`"CBA?"`. Both replies appear in history. Echo waits for Mirror and
resumes the same request if restarted during the wait.

## Run in one terminal

From the repository root in the development shell, run
`coworkers/bin/rbel run projects/echo`. The first launch builds the SQLite
host. Enter these expressions at the RBel example prompt.

```lisp
(coworkers)
(ask 'echo "hello")
(ask 'mirror "hello")
(def echo-transform (text) (reverse text))
(ask 'echo "hello")
(history)
```

Echo first returns `"HELLO"`. Mirror returns `"olleh"`. After the
redefinition Echo also returns `"olleh"`. The editor warns when a prompt
definition replaces one from a file. Press Ctrl-D to exit. On restart,
history persists and the handlers load from their files again.

For one expression per line without a terminal, try this from the repository root.

```sh
printf '%s\n' "(ask 'echo \"hello\")" "(history)" | coworkers/bin/rbel run projects/echo
```

## Add a worker

Copy the project files into a new directory and start with a fresh log.
Add a worker name to `project/names` in [cwp.rbel.md](cwp.rbel.md).
Define a function that takes text and returns nonempty text in its own
`.rbel.md` file, following [Mirror](mirror.rbel.md). Load it from
[cwr.rbel.md](cwr.rbel.md) and add the corresponding entry to the handler
record in declaration order. A wrapper such as `(fn (text) (greet text))`
picks up changes made at the prompt.

The [runner](../rbel-log/runner.rbel.md) opens sessions for the selected
role and checks CWR grants. With no role, the console and both handlers
share an evaluator. Use a separate log for this mode. Only run trusted
projects. Each process has access to the full log, including private text.

The default log is `.rbel.sqlite` in the project directory. Set `RBEL_LOG`
to choose another file. Use a distinct graph name and log per project.
Change the revision string and use a fresh log when changing participants,
grants or resource layout.

A worker scans pending invocations on startup and follows new commits.
Handlers can run more than once after interruption. Keep them pure or
make side effects safe to repeat. Reply and completion commit together.
A crash before submission commits leaves neither a post nor a request.
If the console exits before printing the reference, check history before
resubmitting. A new submission creates a new request.

## Verify

Run both checks from the repository root in the development shell.

```sh
python3 -B projects/echo/test.py
python3 -B projects/echo/test_processes.py
```

The first covers the interactive prompt, recovery and adding a worker.
The second interrupts admission, restarts workers, checks delegation and
forces competing writes. Both use disposable databases.
