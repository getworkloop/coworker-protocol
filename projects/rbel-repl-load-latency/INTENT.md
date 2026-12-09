# Investigate RBel REPL delay after a traced load

## Purpose

Find and address the delay between an RBel document finishing its load and the REPL becoming responsive again. Make the cause measurable so we can distinguish evaluator work, result formatting, terminal output, and other REPL work.

## Observed behavior

On December 9, an interactive REPL loaded the [in-progress Codex app-server example](codex-app-server-example.rbel.md), including its examples. The [trace](load-trace.tsv) records the load finishing successfully in 2.09 seconds. Within that interval, two `io/wait-readable` spans account for about 1.10 and 0.93 seconds. The REPL remained busy with RBel using nearly one CPU core after the load span ended, then displayed the large thread result and returned to the prompt.

The trace does not capture the intervening work, and the time between the load ending and the later trace-stop command includes unmeasured human delay. It is not an elapsed-time measurement of the freeze. Formatting or printing the thread result is a hypothesis, not an established cause. The trace captures selected entry and host-operation spans, not every Bel call.

In a later run on the updated interpreter, we traced the receive loop while it printed the events from the example turn. The [receive-loop trace](receive-loop-trace.tsv) is a snapshot taken while the loop was still running; its outer spans are intentionally incomplete. In the event being printed when the REPL appeared to pause, `subprocess/read-line` finished in 37 µs and `json/decode` in 1.38 ms. The REPL displayed the beginning of a `thread/tokenUsage/updated` event containing large token counts, but the trace showed no further spans while the display remained partway through that event. The trace does not distinguish formatting, the printing implementation, terminal output, or other work between the decode and the next traced operation. No diagnosis is established.

## Reproduce and investigate

Use an isolated checkout and interactive REPL. The example is a snapshot of an active adapter, retained here as a workload; it is not intended to replace the adapter on main. It starts and stops a Codex app-server process, starts a new one, initializes it, creates a thread and sends a turn. Running it requires a configured Codex CLI and can contact the model service.

Start tracing to a new path, then load the example:

```lisp
(std/trace/start "/tmp/rbel-load-trace.tsv")
(load "projects/rbel-repl-load-latency/codex-app-server-example.rbel.md")
(std/trace/stop)
```

For the receive-loop case, start a separate trace to a new file after the load returns and run the same loop used in the observed session:

```lisp
(std/trace/start "/tmp/rbel-receive-loop-trace.tsv")
(while t (prn (codex-app-server/receive (rbel/deadline 10))))
```

Inspect the trace from another terminal while the REPL is busy. The loop prints each pending event and deliberately keeps reading after `turn/completed`; once no messages arrive, its next read raises `codex-app-server-timed-out`. Stop tracing from the REPL after the loop returns. The exact messages and token counts may vary with Codex configuration. Compare the time between a decode ending and the next traced read with the terminal display, and investigate the missing visibility in that interval. Add useful trace coverage for the actual bottleneck if it can be done without excessive overhead; distinguish an open or missing span from an attribution of cost.

Measure from submission to the next REPL prompt as well as the traced load. Preserve the example's behavior and output, and make any instrumentation overhead visible. A native CPU sample or targeted REPL phase timings may help locate time outside the existing spans. If the live Codex request is variable or unsuitable for repeated measurements, capture a representative input or create a deterministic workload that preserves the relevant shape and execution path. Confirm the suspected cause against the original workflow.

## End state

The source of the delay is identified with evidence, and the REPL returns promptly for this workload without changing evaluation, example checking, displayed results, or saved transcripts. Add a representative performance case or other durable reproduction where useful, and run focused correctness and terminal checks appropriate to the change. Report any remaining uncertainty or unsupported path.

Use a separate worktree so the active adapter editing session can continue. See the [RBel performance experiment protocol](../rbel-performance/experiment-protocol.md) and [REPL](../../areas/rbel/repl.rbel.md).
