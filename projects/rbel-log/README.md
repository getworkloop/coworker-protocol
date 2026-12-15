# Follow an RBel log

Run these commands from the repository root in the development shell
(`nix develop`). The host embeds [the RBel library](log.rbel.md) and binds
the selected local SQLite file to the capability named `"log"`.

```sh
cd projects/rbel-log
cargo build --locked
python3 test.py
target/debug/rbel-log demo.sqlite follow.rbel.md
```

In a second terminal in the same directory, run
`target/debug/rbel-log demo.sqlite write.rbel.md`. On a fresh file the
writer prints `1` and the waiting reader prints `(1 (message "hello"))`.
Repeat the write to see `stale`. Repeat the read to replay the greeting.

## Using the log

- `(log/append "log" 0 'hello)` commits only if the current position is zero.
  Save the returned position. On `stale`, check what changed before retrying.
- `(log/read "log" 1)` returns the next pair of position and value, or nil.
  A stored nil still has a position.
- `(log/follow "log" 1)` waits for the next pair. The caller saves its own
  cursor and decides when to advance it. A lost acknowledgement requires
  checking the log before attempting another append.

The native host checks SQLite every 20 ms while waiting. This blocks that
evaluator. Use a separate reader process for now. Only run trusted documents
against a dedicated local file. No network service or CWR is required.

For large integer values use `(rbel/integer/from-text "9007199254740993")`.
The equivalent literal hit the bootstrap evaluator's depth limit during testing.
