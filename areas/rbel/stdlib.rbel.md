# Standard library

The standard library provides reusable functions for working with files,
records, and other RBel values. RBel loads it at startup.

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
(namespace nil)
(def std/io/read-text (path)
  (from path (drain (rdc))))
```

## Call Bel forms

Bel forms such as `if` control which arguments run. These macros pass the
expressions to the original forms so that only the selected branch runs.

```rbel code
(mac bel/if args (cons 'if args))
(mac bel/quote args (cons 'quote args))
(mac bel/fn args (cons 'fn args))
(mac bel/where args (cons 'where args))
(mac bel/dyn args (cons 'dyn args))
(mac bel/after args (cons 'after args))
(mac bel/ccc args (cons 'ccc args))
(mac bel/thread args (cons 'thread args))
```

```rbel example=bel-forms
(bel/if t (bel/quote ready) (err 'unused))
=> ready

((bel/fn (x) (bel/car x)) '(a b))
=> a
```

## Work with lists

`first` returns one item. `take` returns a list, even when you ask for
one item. Both return `nil` for an empty list.

```rbel code
(def first (items) (bel/car items))
(def rest (items) (bel/cdr items))
(def length (items) (bel/len items))
(def take (items count) (bel/first count items))
(def filter (items predicate) (bel/keep predicate items))
(def map (items transform) (bel/map transform items))
```

```rbel example=list-first
(first '(monday-9 tuesday-10))
=> monday-9

(take '(monday-9 tuesday-10) 1)
=> (monday-9)

(rest '(monday-9 tuesday-10))
=> (tuesday-10)

(length '(monday-9 tuesday-10))
=> 2

(first nil)
=> nil

(list (map nil first) (filter nil first) (take nil 3))
=> (nil nil nil)
```

Use the `bel/` prefix to call the underlying Bel operations with their
original argument order. For example, `bel/first` takes the count first.

```rbel example=bel-list-operations
(bel/first 2 '(a b c))
=> (a b)

(bel/map bel/car '((a b) (c d)))
=> (a c)

(bel/map bel/cons '(a b) '(1 2))
=> ((a . 1) (b . 2))
```

## Compare lists as sets

A coworker can qualify through several teams and still need only one
invitation. These operations compare items with Bel's `=`, so two lists
with equal contents count as the same item. Results keep the first
occurrence of each item, reading the left list before the right.

`unique` removes repeats. `union` includes everyone on either list.

```rbel code
(def unique (items) (bel/dedup items))
(def union (left right) (unique (bel/append left right)))
```

```rbel example=unique
(unique '(dan alice dan))
=> (dan alice)

(unique '((dan sales) (dan support) (dan sales)))
=> ((dan sales) (dan support))

(unique nil)
=> nil
```

```rbel example=union
(union '(dan alice dan) '(alice sam sam))
=> (dan alice sam)

(union nil '(sam sam))
=> (sam)
```

`intersection` keeps everyone on both lists. `difference` keeps only
those on the first list who are absent from the second.

```rbel code
(def intersection (left right)
  (filter (unique left) (fn (item) (bel/mem item right))))

(def difference (left right)
  (filter (unique left) (fn (item) (no (bel/mem item right)))))
```

```rbel example=intersection
(intersection '(dan alice dan sam) '(sam dan dan))
=> (dan sam)

(intersection '(dan) nil)
=> nil
```

```rbel example=difference
(difference '(dan alice dan sam) '(alice))
=> (dan sam)

(difference '(dan dan) nil)
=> (dan)
```

Use `subset?` to ask whether everyone invited is eligible. An empty
invitation list always satisfies that rule.

```rbel code
(def subset? (items candidates)
  (bel/all (fn (item) (bel/mem item candidates)) items))
```

```rbel example=subset
(subset? '(alice dan alice) '(dan alice sam))
=> t

(subset? '(dan sam) '(dan))
=> nil

(subset? nil nil)
=> t
```

## Create a record

A record is a list of key-value pairs. Each key appears once.
`record/create` takes alternating keys and values in field order.

```rbel code
(def record/create fields
  (if (no fields) nil
      (no (cdr fields)) (err 'missing-record-value)
      (let rest (apply record/create (cddr fields))
        (if (get (car fields) rest) (err 'duplicate-record-key)
            (cons (list (car fields) (cadr fields)) rest)))))
```

```rbel example=record-create
(record/create 'start 'tuesday-10 'minutes 30)
=> ((start tuesday-10) (minutes 30))

(record/create)
=> nil

(record/create 'guests '(dan alice) 'room nil)
=> ((guests (dan alice)) (room nil))

(safe (record/create 'start))
=> nil

(safe (record/create 'room 'office 'room nil))
=> nil
```

`record?` checks the same structure when a value comes from another source.

```rbel code
(def record? (value)
  (and (proper value)
       (all (fn (entry) (and (proper entry) (= 2 (len entry)))) value)
       (no (dups (map value first)))))
```

```rbel example=record-shape
(record? (record/create 'minutes 30))
=> t

(record? '((minutes 30) (minutes 45)))
=> nil

(record? '((minutes)))
=> nil
```

## Read a field

`record/get` retrieves the first matching value from a record represented as a list of `(key value)` entries. An absent key returns the optional default, which is `nil` when omitted. An entry whose value is `nil` retains that value. Bel’s `get` supplies the entry lookup.

```rbel code
(def record/get (record key (o default))
  (let entry (get key record)
    (if entry (cadr entry) default)))
```

```rbel example=field
(record/get '((state completed)) 'state)
=> completed

(record/get '((state completed)) 'missing)
=> nil

(record/get nil 'state 'pending)
=> pending

(record/get '((state nil)) 'state 'pending)
=> nil

(record/get '((state completed) (state pending)) 'state)
=> completed

(record/get (record/get '((result ((message_ref "message-123")))) 'result) 'message_ref)
=> "message-123"
```

## Update a record

`record/with` takes a record followed by the same key-value pairs as
`record/create`. A meeting can change length and move to a new room
in one call. The original meeting keeps its duration and location.
Each key in the update must appear once and have a value.

Each update replaces the first matching field or adds a new field at
the end. Unchanged entries can be shared between the two records.

```rbel code
(def record/with-entry (entry record)
  (if (no record) (list entry)
      (= (car (car record)) (car entry)) (cons entry (cdr record))
      (cons (car record) (record/with-entry entry (cdr record)))))

(def record/with (record . fields)
  (foldl record/with-entry record (apply record/create fields)))
```

```rbel example=record-with
(let meeting (record/create 'minutes 30 'room 'office)
  (let revised (record/with meeting 'minutes 60 'room 'lobby 'guests '(dan alice))
    (list revised meeting)))
=> (((minutes 60) (room lobby) (guests (dan alice))) ((minutes 30) (room office)))

(safe (record/with nil 'minutes 30 'room))
=> nil

(safe (record/with nil 'minutes 30 'minutes 60))
=> nil

(let meeting '((start tuesday-10) (minutes 30))
  (let longer (record/with meeting 'minutes 60)
    (list longer (record/get meeting 'minutes))))
=> (((start tuesday-10) (minutes 60)) 30)

(record/with '((start tuesday-10)) 'minutes 30)
=> ((start tuesday-10) (minutes 30))

(record/with nil 'minutes 30)
=> ((minutes 30))

(record/get (record/with '((start tuesday-10)) 'start nil) 'start 'missing)
=> nil

(record/with '((minutes 30) (minutes 45)) 'minutes 60)
=> ((minutes 60) (minutes 45))
```

`record/without` drops the named fields and preserves the order of the
remaining fields. Missing keys have no effect.

```rbel code
(def record/without (record . keys)
  (keep (fn (entry) (no (mem (car entry) keys))) record))
```

```rbel example=record-without
(let meeting (record/create 'start 'tuesday-10 'minutes 30 'room 'office)
  (list (record/without meeting 'room 'minutes 'guests) (map meeting first)))
=> (((start tuesday-10)) (start minutes room))

(let meeting (record/create 'minutes 30 'room 'office)
  (list (record/without meeting 'room) (record/get meeting 'room)))
=> (((minutes 30)) office)

(record/without '((minutes 30)) 'room)
=> ((minutes 30))
```

## Merge records

`record/merge` combines records from left to right. The first occurrence
of a key determines its position. The last supplies its value, even when
that value is `nil`. A nested record replaces the entire previous value.

```rbel code
(def record/merge records
  (foldl (fn (record result)
           (if (record? record) (foldl record/with-entry result record)
               (err 'invalid-record)))
         nil records))
```

```rbel example=record-merge
(let defaults (record/create 'minutes 30 'room 'office)
  (let preferences (record/create 'minutes 45 'guests '(dan alice))
    (let overrides (record/create 'room nil 'minutes 60)
      (list (record/merge defaults preferences overrides)
            (record/get defaults 'minutes) (record/get preferences 'minutes)))))
=> (((minutes 60) (room nil) (guests (dan alice))) 30 45)

(record/merge '((options ((room office) (minutes 30)))) '((options ((minutes 45)))))
=> ((options ((minutes 45))))

(record/merge)
=> nil

(record/merge nil '((minutes 30)) nil)
=> ((minutes 30))

(safe (record/merge '((room office)) '((minutes))))
=> nil
```

## Pass a result to the next call

`pipeline` passes the starting value as the first argument of the first call.
Each following call receives the previous result in the same position.
For example, the first step below selects a meeting and the second
reads its duration.

```rbel example=pipeline
(pipeline '(((minutes 30)) ((minutes 60)))
  (first)
  (record/get 'minutes))
=> 30
```

RBel expands the pipeline into ordinary nested calls before evaluation.
The example expands to `(record/get (first '(((minutes 30)) ((minutes 60)))) 'minutes)`.

```rbel code
(mac pipeline (initial . steps)
  (foldl (fn (step previous)
           (if (and (pair step) (proper step))
               (cons (car step) (cons previous (cdr step)))
               (err 'invalid-pipeline-step)))
         initial steps))
```

With no steps, the starting value passes through unchanged. Each step
must be a nonempty call. A step can take several additional arguments.

```rbel example=pipeline-steps
(pipeline '(1 2 3 4 5) (filter odd) (take 2) (map (fn (x) (* x 10))))
=> (10 30)

(pipeline 42)
=> 42

(pipeline nil (record/with 'minutes 30 'room 'office) (record/get 'room))
=> office

(let count 0
  (let result (pipeline (do (set count (+ count 1)) 5) (- 2) (* 4))
    (list result count)))
=> (12 1)

(safe (pipeline 1 ()))
=> nil
```

To find who still needs an invitation, start with qualified coworkers,
keep those available, then remove those already invited.

```rbel example=pipeline-invitations
(with (qualified '(dan alice dan sam)
       available '(sam dan)
       invited '(sam))
  (pipeline qualified
    (intersection available)
    (difference invited)))
=> (dan)
```

## Child processes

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

## YAML output

[Encode ordered configuration values](stdlib/yaml.rbel.md) with
`std/yaml/encode`. The result is a string ready to write. Load the helpers
on the first call so other programs can reload the standard library without
parsing the YAML implementation.

```rbel code
(let loaded nil
  (def std/yaml/encode (value)
    (unless loaded
      (load "stdlib/yaml.rbel.md")
      (set loaded t))
    (std/yaml/node value nil nil (std/yaml/excluded-characters))))
```

```rbel example=yaml-types
(= (std/yaml/encode '(object ("on" "true") ("steps" (array))))
   (append "\"on\": \"true\"" (list \lf) "\"steps\": []" (list \lf)))
=> t
```

## TOML output

[Encode an ordered object](stdlib/toml.rbel.md) with `std/toml/encode`.
Load the writer on first use, just like the YAML writer.

```rbel code
(let loaded nil
  (def std/toml/encode (value)
    (unless loaded
      (load "stdlib/toml.rbel.md")
      (set loaded t))
    (std/toml/document value)))
```

```rbel example=toml-types
(= (std/toml/encode '(object ("name" "demo") ("build" (object ("debug" false)))))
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
