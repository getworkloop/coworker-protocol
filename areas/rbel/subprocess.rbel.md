# Child processes

`subprocess/start` launches an executable and returns its process handle and
streams. Use it to communicate with a CLI from RBel. RBel chooses the program,
writes requests, reads responses, and waits for the child to finish. Arguments
are passed directly, without a shell.

These operations follow Racket's subprocess API, adapted to Bel lists and
streams. Native Unix hosts provide them at startup. The [TypeScript Wasm host](integrations/typescript/README.md)
can opt into a subset through the `subprocess` capability.

The Wasm host supports piped and inherited channels, `subprocess/read-line`,
`rbel/write-text`, `cls`, status, kill and wait. Launch requires explicit
host approval. The native host also supports existing stream redirects,
bit I/O and process IDs.

## Native operations

`rbel/subprocess` provides OS access: it creates processes and pipes, waits,
polls status, sends signals, and reads process IDs. The native host validates
handles and owns their OS resources. The functions below define the public
API in RBel.

The bridge returns PIDs, exit codes, and signal numbers as ordinary Bel
integers. RBel uses those values directly in arithmetic and status decisions.

## Starting a process

`subprocess/start` takes the child's stdout, stdin, and stderr destinations,
followed by the executable and its arguments. It returns a list containing
the process handle, a stream for reading stdout, a stream for writing stdin,
and a stream for reading stderr, in that order.

Supply `nil` for a channel to create a pipe or `'inherit` to use the corresponding
host channel. You can also supply an existing
stream of the appropriate direction: an input stream for the child's stdin,
or an output stream for its stdout or stderr. Redirected channels return `nil`
instead of a newly created stream. The supplied stream stays open in RBel;
the child uses a duplicate descriptor. Redirecting a stream already used for
line reads or with pending bits is rejected to avoid losing buffered data.

The executable and arguments are Bel strings. Normal OS executable lookup uses
PATH for a bare program name. The child inherits the current environment and
working directory. Environment overrides, directory overrides, and process
groups are not part of this first version.

```rbel code
(namespace nil)
(def subprocess/start (stdout stdin stderr executable . args)
  (rbel/subprocess (append (list 'start stdout stdin stderr executable) args)))
```

## Reading, writing, and closing streams

The pipe values are normal Bel streams: `rdb`, `wrb`, `rdc`, `prc`, and `cls`
work as usual, and `stat` reports `in`, `out`, or `closed`. Closing the child's
stdin signals EOF. Exiting does not close the parent-side streams; explicitly
close each pipe when finished.

`rbel/read-line` also works with a child output stream. It waits for a complete
UTF-8 line and includes the newline. It returns `nil` at EOF and reports an
error for a partial final line. Do not mix line and bit reads on the same
stream.

Bit reads poll a pipe: `rdb` returns `nil` while no data is ready and `eof`
once the pipe is drained and closed. Programs can interleave reads from stdout
and stderr. Drain both channels as the child runs: blocking on one channel,
writing a large request without reading responses, or waiting before draining
output can deadlock when a pipe fills. A line read does not multiplex streams.

## Waiting and checking status

`subprocess/wait` blocks until the child exits and returns `nil`. Waiting is
separate from closing the child's stdin and from closing the parent-side
streams. Repeated waits preserve the child's exit status.

A cooperative host can return the internal symbol `pending` while a wait or
read is unfinished. Retrying lets the Bel scheduler run other threads. The
host retains the outstanding operation across retries. Reads reuse the same
deadline and return a complete line including its newline, or the final
unterminated text at EOF.

```rbel code
(def subprocess/wait (process)
  (while (id (rbel/subprocess (list 'wait process)) 'pending) nil)
  nil)
```

`subprocess/status` returns `running` or an integer exit code. The native
bridge reports `nil` while the child is running, `(exit code)` on normal
exit, or `(signal number)` on signal termination. The code and signal number
are ordinary Bel integers. RBel returns the exit code directly and represents
signal termination as 128 plus the signal number. Repeated status queries preserve the exit code.

```rbel code
(def subprocess/status (process)
  (let status (rbel/subprocess (list 'status process))
    (if (no status) 'running
        (id (car status) 'exit) (cadr status)
        (+ 128 (cadr status)))))
```

This example runs a shell with the fixed command `exit 7`. After waiting,
the status is seven. The example closes all three parent-side pipes.

```rbel example=exit-code
(let (p out in errors) (subprocess/start nil nil nil "/bin/sh" "-c" "exit 7")
  (cls in)
  (subprocess/wait p)
  (cls out)
  (cls errors)
  (subprocess/status p))
=> 7
```

## Interrupting or killing a child

`subprocess/kill` sends SIGINT when `force` is `nil`, or forcibly kills the
child otherwise. It returns `nil`; wait afterward to collect the child.
Calling it on an already exited child is a no-op. It acts on the immediate
child, not any descendants that child may have launched.

```rbel code
(def subprocess/kill (process force)
  (rbel/subprocess (list 'kill process force)))
```

The child below is initially running. Forced termination sends signal nine,
so its final status is 137. The example waits for the child and closes all
parent-side pipes.

```rbel example=signal-status
(let (p out in errors) (subprocess/start nil nil nil "/bin/sleep" "30")
  (let initial (subprocess/status p)
    (subprocess/kill p t)
    (subprocess/wait p)
    (cls in)
    (cls out)
    (cls errors)
    (list initial (subprocess/status p))))
=> (running 137)
```

## Process identity and lifetime

`subprocess/pid` returns the OS process ID as a Bel integer. Use it as a process
ID only while the child is running.

```rbel code
(def subprocess/pid (process)
  (rbel/subprocess (list 'pid process)))
```

A process handle has type `subprocess` and prints as `<subprocess>`. It cannot
be saved in a startup image. When the last process-handle reference is released,
the native host kills and waits for a remaining child. Keep the handle while
using its pipes. Unreachable reference cycles can delay cleanup; close streams
and wait explicitly in normal code.

## A complete round trip

The example below runs `/bin/cat`. It sends one character, closes stdin to
signal EOF, reads the echoed character, waits for exit, and closes the remaining
streams. The result contains the echoed character and exit code zero.

Run this document with `./coworkers/bin/rbel areas/rbel/subprocess.rbel.md` in
the development shell. Its examples create `/bin/cat`, a shell running the fixed
command `exit 7`, and a `/bin/sleep` child that the example forcibly terminates.

```rbel example=cat-roundtrip
(let (p from-child to-child errors)
     (subprocess/start nil nil nil "/bin/cat")
  (prc \a to-child)
  (cls to-child)
  (let answer (rdc from-child)
    (subprocess/wait p)
    (cls from-child)
    (cls errors)
    (list answer (subprocess/status p))))
=> (\a 0)
```

## Host I/O for requests

`rbel/deadline` makes an opaque deadline from a nonnegative number of seconds.
It measures elapsed time using the host monotonic clock. Pass it to
`subprocess/read-line` to bound a read. An incomplete line stays buffered
when the deadline expires. A blocking read can then finish it.

```rbel code
(def rbel/deadline (seconds)
  (rbel/subprocess (list 'deadline seconds)))

(def subprocess/read-line (input (o deadline))
  (let result 'pending
    (while (id result 'pending)
      (set result (rbel/subprocess (list 'read-line input deadline))))
    result))

(def rbel/getenv (name)
  (rbel/subprocess (list 'getenv name)))

(def rbel/temp-directory ()
  (rbel/subprocess '(temp-directory)))
```

A timed read returns `timeout` when the deadline expires, or `nil` at EOF.
`rbel/getenv` returns the text of a named environment variable or `nil` if
it is unset. `rbel/temp-directory` returns a private working directory
that the evaluator removes when it exits.
