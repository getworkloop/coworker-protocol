# Inspecting a running RBel process

On native Unix (tested on macOS ARM64), start the process with `RBEL_OBSERVE_DIR` set to a directory
owned by you with no group or other access. For example:

```sh
mkdir -m 700 /tmp/my-rbel-observers
RBEL_OBSERVE_DIR=/tmp/my-rbel-observers ./coworkers/bin/rbel
```

In another terminal, find the RBel PID with `ps` and request a snapshot:

```sh
python3 projects/rbel-live-observation/observe.py /tmp/my-rbel-observers PID
```

The process creates a private Unix socket named `rbel-PID.sock`. It removes the
socket on normal exit; after a crash the owner may remove a stale socket. The
socket is read-only and accepts connections only from users who can access the
private directory and socket. Do not put sensitive data in directory names.
Observation must be enabled before startup; existing processes cannot be
retrofitted. This implementation covers the native CLI, not embedded RBel
hosts; on unsupported hosts this interface is unavailable.

Snapshots show the submitted form’s operator name when available and the elapsed
monotonic time in an instrumented RBel evaluation
and in subprocess line reads and waits. A line read may be processing buffered
input rather than waiting on the OS. Evaluation may be executing or blocked in
an uninstrumented operation. Outside these boundaries activity is unavailable,
not necessarily idle. Calls within an evaluation, printing, other I/O and host
callbacks are not attributed. The snapshots contain no argument values,
results or message contents. Nesting is limited to 16 activities and omitted
levels are reported. This is complementary to in-process tracing; it does not
provide a full trace or identify the cause of a prior pause.

Observation adds a thread and a local socket. Each instrumented boundary takes
a lock when enabled; disabled sessions do not start a thread or socket. The
observer thread only holds the lock while copying the bounded snapshot and
never waits for a client while holding it. A slow observer can delay subsequent
observers briefly, but does not wait for the evaluator to finish.

## Initial measurements

Before rebasing onto the runtime tracing changes, on macOS ARM64, five fresh-process runs of a recursive Fibonacci calculation
(median about 1.32 seconds without observation and 1.47 seconds with it)
showed about 12% higher elapsed time in this small, noisy comparison. These
numbers include process startup and are not a general overhead estimate.
A separate process observed the calculation and a three-second subprocess
line read while each was still in progress; both returned their expected
results afterwards. A normal unobserved evaluation also succeeded.

A one-second macOS `sample` of the existing, uninstrumented REPL showed it
waiting in terminal input at the time of sampling. That later observation
does not establish the cause of the earlier printing pause.

Run `python3 projects/rbel-live-observation/check.py PATH_TO_BUILT_RBEL` to
repeat the separate-process checks.
