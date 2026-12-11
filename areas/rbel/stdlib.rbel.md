# Standard library

The standard library provides reusable functions for working with files,
records, and other RBel values. Load it when a program needs these helpers.

## Read a text file

`std/io/read-text` opens a file and returns its contents as a string, preserving
newlines and a final line without a newline. An empty file returns `nil`, Bel's
empty string. The path is resolved as an ordinary file path by the host. The
function reads text as data; it does not evaluate RBel code in the file.

This uses Bel's character stream operations, so its performance depends on the
current implementation. The caller should choose a file appropriate for the
available memory. Opening or reading a file can raise an error. For example,
`(std/io/read-text "notes.txt")` returns the file's text.

```rbel code
(def std/io/read-text (path)
  (from path (drain (rdc))))
```

`std/field` retrieves the first matching value from a record represented as a list of `(key value)` entries. An absent key returns the optional default, which is `nil` when omitted. An entry whose value is `nil` retains that value. Bel’s `get` supplies the entry lookup.

```rbel code
(def std/field (record key (o default))
  (let entry (get key record)
    (if entry (cadr entry) default)))
```

```rbel example=field
(std/field '((state completed)) 'state)
=> completed

(std/field '((state completed)) 'missing)
=> nil

(std/field nil 'state 'pending)
=> pending

(std/field '((state nil)) 'state 'pending)
=> nil

(std/field '((state completed) (state pending)) 'state)
=> completed

(std/field (std/field '((result ((message_ref "message-123")))) 'result) 'message_ref)
=> "message-123"
```

The child-process library supplies the `subprocess/` functions at startup.
Loading the library defines functions without opening any OS resources.

```rbel code
(load "subprocess.rbel.md")
```

## JSON values

The JSON library reads and writes ordinary RBel values using schemas to describe
their representation at the interchange boundary. The deprecated helpers retain
the bridge representation: objects and arrays use `object` and `array` tags,
and JSON literals use `t`, `false`, and `null`.

```rbel code
(load "stdlib/json/json.rbel.md")

(def deprecated/json/decode (text)
  (rbel/json (list 'decode text)))

(def deprecated/json/encode (value)
  (rbel/json (list 'encode value)))

; Keep the old names available to existing callers.
(def json/decode (text) (deprecated/json/decode text))
(def json/encode (value) (deprecated/json/encode value))
```

## Live runtime trace

Run `(std/trace/start "/path/to/new-trace.tsv")` in the REPL, then run
the operation to inspect. Omit the path to return the trace text from
`(std/trace/stop)` instead. Follow the file from another terminal with
`tail -f /path/to/new-trace.tsv`. A `begin` row without a matching
`end` row is still in progress. Rows carry monotonic microsecond timestamps,
span and parent IDs, names, status, and completed duration. A pending
`io/wait-readable` under `subprocess/read-line` identifies a pipe poll.
`(std/trace/stop)` closes the session.

This trace records REPL evaluation entries, compiled and reference entry
paths, JSON conversion, text writes, and selected subprocess operations.
Individual Bel calls inside those entries are not recorded. Argument values,
response contents, and error messages are omitted. The file must be new.
After 1,024 spans, a `truncated` row marks that new spans were skipped.

```rbel code
(def std/trace/start ((o path))
  (rbel/trace (list 'start path)))

(def std/trace/stop ()
  (rbel/trace '(stop)))
```

## REPL profiling

Use `(std/profile/start)` and `(std/profile/stop)` around REPL evaluations to
return a TSV summary. Profiling begins with the next evaluation; work in the
same expression as `start` is not included. Pass a new file path to start to write the summary there.
The profiler observes named global Bel functions and follows the reference
execution path; its measurements include instrumentation overhead and waits.
A nonzero `pending` or `crossings`, or `truncated=true`, means attribution is
incomplete; do not rely on those timings. Definitions are discovered at the
start of each evaluation. Function aliases share one reported name; anonymous
functions are not reported separately. Session elapsed time includes time spent
waiting at the prompt. A file receives the summary when profiling stops.

```rbel code
(def std/profile/start ((o path))
  (rbel/trace (list 'profile-start path)))

(def std/profile/stop ()
  (rbel/trace '(profile-stop)))
```
