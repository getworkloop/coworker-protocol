# Standard library

The standard library provides reusable functions for working with files,
records, and other RBel values. RBel loads it at startup. The
[language reference](rbel.rbel.md#default-vocabulary) defines the names
available without a prefix.

## Read a text file

`std/io/read-text` opens a file and returns its contents as a string, preserving
newlines and a final line without a newline. An empty file returns `nil`, Bel's
empty string. Ordinary paths such as `"notes.txt"` use Bel character streams.
A leading `~` selects a document-local resource. For example, in a pack:

```rbel code pending
(bind-resources '((~prototype prototype-html-asset)))
(set prototype-html (std/io/read-text "~prototype"))
```

Supply `--resource prototype-html-asset prototype.html` before the native
pack path, or map the ID to a supplied browser source. The active document's
override wins. Missing bindings fail without a filesystem or URL fallback.
The asset must be UTF-8 and is read as data, without evaluating code blocks.
The entire string must fit in memory.

```rbel code
(namespace std)
(def io/read-text (path)
  (if (id (car path) \~)
      (rbel/loader/read-resource path)
      (from path (drain (rdc)))))
(export io/read-text)
```

## Records

Load the [record operations](stdlib/record.rbel.md)
before the JSON reader uses `record/get`.

```rbel code
(require "stdlib/record.rbel.md")
```

## Child processes

The child-process library supplies the `subprocess/` functions at startup.
Loading the library defines functions without opening any OS resources.

```rbel code
(require "subprocess.rbel.md")
```

## JSON values

Use [json/encode and json/decode](stdlib/json-aliases.rbel.md) at a JSON
boundary. Pass [schemas](stdlib/json/schema.rbel.md) directly to the host.
A host without native JSON can run `(slow-json/install)` once at startup.

```rbel code
(require "stdlib/json/json.rbel.md")
(require "stdlib/json-aliases.rbel.md")
```

## YAML output

[Encode ordered configuration values](stdlib/yaml.rbel.md) with
`std/yaml/encode`. The result is a string ready to write. Load the helpers
on the first call so other programs can reload the standard library without
parsing the YAML implementation.

```rbel code
(set yaml/encode
  (let loaded nil
    (fn (value)
      (unless loaded
        (require "stdlib/yaml.rbel.md")
        (set loaded t))
      (std/yaml/node value nil nil (std/yaml/excluded-characters)))))
(export yaml/encode)
```

```rbel example=yaml-types
(= (std/yaml/encode '(("on" "true") ("steps" empty-list)))
   (append "\"on\": \"true\"" (list \lf) "\"steps\": []" (list \lf)))
=> t
```

## TOML output

[Encode an ordered record](stdlib/toml.rbel.md) with `std/toml/encode`.
Load the writer on first use, just like the YAML writer.

```rbel code
(set toml/encode
  (let loaded nil
    (fn (value)
      (unless loaded
        (require "stdlib/toml.rbel.md")
        (set loaded t))
      (std/toml/document value))))
(export toml/encode)
```

```rbel example=toml-types
(= (std/toml/encode '(("name" "demo") ("build" (("debug" false)))))
   (append "name = \"demo\"" (list \lf \lf) "[build]" (list \lf) "debug = false" (list \lf)))
=> t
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
(def trace/start ((o path))
  (rbel/trace (list 'start path)))

(def trace/stop ()
  (rbel/trace '(stop)))
(export trace/start)
(export trace/stop)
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
(def profile/start ((o path))
  (rbel/trace (list 'profile-start path)))

(def profile/stop ()
  (rbel/trace '(profile-stop)))
(export profile/start)
(export profile/stop)
```
