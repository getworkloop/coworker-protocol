# Observables in RBel

An observable carries a sequence of values over time. RBel programs use
observables to coordinate computations, receive input, and watch resources
change while other work proceeds.

The `std/observables/...` library provides operations for publishing values,
subscribing to updates, and awaiting completion. Subscribe with a handler to
process values as they arrive. Await completion when a computation needs the
result before continuing. Each subscriber chooses how to use the values:
print them, collect them, or update a display.

```rbel code=observable-language pending
(load "rbel.rbel.md")
```

## Sources and values

A producer publishes values through a source. Programs observe those values
through the source's observable. Create a source, then obtain its observable.

```rbel code=create-observable-source pending
(set observables-demo/source (std/observables/source))
(set observables-demo/values
  (std/observables/observe observables-demo/source))
```

Publish a value by passing it to the source. Values can be any Bel objects,
including `nil`. Here a producer publishes two symbols followed by a number.

```rbel code=publish-observable-values pending
(std/observables/publish observables-demo/source 'started)
(std/observables/publish observables-demo/source 'working)
(std/observables/publish observables-demo/source 42)
```

The producer controls when it starts and publishes. It continues working
with any number of subscribers, including zero. Creating a subscription
attaches an observer to that work.

## Subscriptions

A subscription connects an observable to a function and returns promptly
with a handle for detaching it. As values arrive, the library calls the
function with each value. The runtime schedules handlers alongside other
computations and services updates while waiting for external input. Each
subscription processes its values in publication order.

This helper collects values in a Bel queue. Call it twice to attach two
collectors to the same observable.

```rbel code=collect-observable-values pending
(def observables-demo/collect (values queue)
  (std/observables/subscribe values
    (fn (value) (enq value queue))))

(set observables-demo/first-queue (newq))
(set observables-demo/second-queue (newq))

(set observables-demo/first
  (observables-demo/collect observables-demo/values
    observables-demo/first-queue))

(set observables-demo/second
  (observables-demo/collect observables-demo/values
    observables-demo/second-queue))
```

Both collectors receive subsequent publications. The source above delivers
values published after each subscription attaches. Later sections introduce
retention for subscribers that need an earlier value.

Detach a collector with its subscription handle. The other collector keeps
receiving values, and the producer continues its work.

```rbel code=detach-observable-subscriber pending
(std/observables/unsubscribe observables-demo/first)
```

Each subscription has its own lifetime. If a handler signals an error, the
library records the error and detaches that subscription. The producer and
other subscribers continue. Unsubscribing also supports cleanup after a
subscription has already ended.

## Completion and errors

A subscription accepts a value handler and optional completion and error
handlers, in that order. The value handler takes one value, the completion
handler takes no arguments, and the error handler takes an error reason.

```rbel code=observe-subscription-lifecycle pending
(set observables-demo/error-source (std/observables/source))
(set observables-demo/error-values
  (std/observables/observe observables-demo/error-source))

(set observables-demo/lifecycle
  (std/observables/subscribe observables-demo/error-values
    (fn (value) (prn value))
    (fn () (prn "Finished"))
    (fn (reason) (prn "Observation failed: " reason))))
```

A producer completes its source after publishing its final value. Each
subscription processes its queued values, then calls its completion handler.
The subscription finishes when that handler returns. An omitted completion
handler simply leaves the subscription finished after its values are handled.

```rbel code=complete-observable-source pending
(std/observables/complete observables-demo/source)
```

A producer calls `std/observables/fail` when its source cannot continue
delivering values. For example, a connection might lose access to the
resource it observes. Each subscription processes preceding values, calls its
error handler with the reason, and finishes in a failed state. Completion
and failure each close the sequence; the producer supplies one terminal
signal.

```rbel code=fail-observable-source pending
(std/observables/publish observables-demo/error-source 'connected)
(std/observables/fail observables-demo/error-source 'connection-lost)
```

The lifecycle handler above prints `connected`, then reports `connection-lost`.
The source keeps its terminal state so later subscribers also receive the
error. An error handler receives the failure as a notification; the
subscription keeps that failure available to a caller awaiting it.

If a subscriber's own handler signals an error, the library records it as
that subscription's failure and detaches it. The runtime reports unhandled
subscription errors. Handling an error preserves the producer and other
subscriptions; a failing error handler also ends only its own subscription.

CWR publishes a failed invocation's outcome as an ordinary value, then
completes its source. The caller can inspect the outcome's status and result.
An observation error means the caller could not continue receiving outcomes,
such as after losing access to the invocation.

## Retaining values

Choose `retain-latest` when creating a source to keep its latest value for
new subscribers. The source delivers that value when a subscriber attaches,
then delivers subsequent publications in order. After completion, it delivers
the retained value followed by completion.

```rbel code=create-retained-observable pending
(set observables-demo/result-source
  (std/observables/source 'retain-latest))

(set observables-demo/result
  (std/observables/observe observables-demo/result-source))

(std/observables/publish observables-demo/result-source 42)
(std/observables/complete observables-demo/result-source)
```

A subscriber attaching now receives `42` and completion. This policy makes
results available to programs that observe work after it finishes. An
application can keep a complete history separately when readers need it.

## Waiting for completion

`std/observables/await-subscription` waits for an existing subscription to
finish processing its values and terminal handler. On completion it returns
the last value delivered to that subscription. It signals a Bel error if the
source or one of the subscription's handlers failed. Repeated awaits observe
the same finished subscription and return its value or signal its error.

`std/observables/await` creates a subscription and waits for it. Its value
handler simply receives each value, so a plain await displays nothing.
Bel's `after` removes the subscription when the wait ends or is interrupted.

```rbel code=await-observable-subscription pending
(def std/observables/await (values)
  (let subscription
       (std/observables/subscribe values (fn (value) value))
    (after (std/observables/await-subscription subscription)
           (std/observables/unsubscribe subscription))))
```

The completed source above retained `42`, so both awaits return immediately.

```rbel example=await-retained-result pending
(std/observables/await observables-demo/result)
=> 42

(std/observables/await observables-demo/result)
=> 42
```

Awaiting suspends the calling computation until the observable completes.
The producer, other computations, and other subscriptions continue. A
function can store an observable, pass it to another function, subscribe to
it, or await its result.

When observation fails, await signals a Bel error with the failure reason.
Use Bel's `eif` or `onerr` to handle it. This example retrieves the failure
from the source that already ended with `connection-lost`.

```rbel example=await-observation-error pending
(eif reason (std/observables/await observables-demo/error-values)
  reason
  'unexpected-completion)
=> connection-lost
```

A subscription whose handler fails follows the same rule. The error handler
can report a source failure, and awaiting that subscription still signals
the failure to its caller. Explicitly detaching a subscription before it
finishes makes `await-subscription` signal `subscription-detached`. Interrupting
an await exits the waiting computation and runs its cleanup.

The return value for completion without an available value remains a design
choice. It needs to distinguish an empty sequence from a sequence whose last
value is `nil`. Consuming the next update also needs its own operation for
programs that follow sequences which may continue indefinitely.

## Timers and sleeping

`std/time/after` starts a timer and promptly returns an observable. After the
duration elapses, the timer publishes `t`, retains that value, and completes.
Durations use nonnegative seconds, including fractions such as `1/2` and `0.1`.

```rbel code=start-observable-timer pending
(set observables-demo/timer (std/time/after 1/10))
```

Awaiting the timer waits for its deadline. Awaiting it again returns the
retained `t` immediately. A subscriber attaching after the timer fires also
receives `t` and completion.

```rbel example=await-observable-timer pending
(std/observables/await observables-demo/timer)
=> t

(std/observables/await observables-demo/timer)
=> t
```

`std/time/sleep` suspends the calling computation for the duration and returns
`nil`. It awaits a timer while other computations continue.

```rbel code=sleep-with-observable-timer pending
(def std/time/sleep (seconds)
  (std/observables/await (std/time/after seconds))
  nil)
```

```rbel example=sleep-for-duration pending
(std/time/sleep 1/10)
=> nil
```

The duration is a minimum delay. The scheduler resumes ready computations
when it can run them. Timers measure elapsed time with a monotonic clock,
so adjusting the system clock preserves their deadlines. Detaching a
subscription leaves its timer running.

## Interrupting a wait

Interrupting a waiting computation detaches its subscription. The producer
and other subscribers continue. Another computation can await that same
observable later.

In the REPL, Ctrl-C interrupts the foreground evaluation and returns you to
the prompt. To try this interactively, create a producer that waits for a
signal on a queue before publishing its result. Bel's `wait` calls its
function repeatedly until it returns a true value; `deq` takes that value
from the queue.

```rbel code=define-gated-producer pending
(def observables-demo/produce (source gate)
  (wait (fn () (deq gate)))
  (std/observables/publish source 42)
  (std/observables/complete source))

(set observables-demo/gate (newq))
(set observables-demo/slow-source
  (std/observables/source 'retain-latest))
(set observables-demo/slow-result
  (std/observables/observe observables-demo/slow-source))
```

Start the producer with Bel's `thread`. The producer waits for the signal
while other computations can run. In this interactive example, the host
keeps it alive across REPL submissions.

```rbel example=start-gated-producer pending
(thread
  (observables-demo/produce
    observables-demo/slow-source observables-demo/gate))
=> nil
```

Submit this await, then press Ctrl-C to return to the prompt.

```rbel code=interrupt-foreground-wait pending
(std/observables/await observables-demo/slow-result)
```

Release the producer by putting a true value in its queue. The next await
returns the result when the producer finishes.

```rbel code=release-gated-producer pending
(enq t observables-demo/gate)
```

```rbel example=await-after-interruption pending
(std/observables/await observables-demo/slow-result)
=> 42
```

Interrupting an evaluation exits the code that was waiting. Cancelling the
producer's work is an explicit operation supplied by its owner.

## Displaying activity while waiting

A handler can display activity for the duration of an await. This helper
attaches the handler and waits for that same subscription to finish processing
its updates. It returns the last delivered value after completion, or signals
the subscription's error. Bel's `after` removes the subscription on return,
error, continuation exit, or interruption of the waiting computation.

```rbel code=await-with-activity-handler pending
(def observables-demo/await-with (values handler)
  (let subscription (std/observables/subscribe values handler)
    (after (std/observables/await-subscription subscription)
           (std/observables/unsubscribe subscription))))
```

For a simple display, pass `prn` as the handler. While this await is active,
`prn` prints each value the subscription receives. Awaiting returns the last
value at completion.

```rbel example=await-with-printing pending
(observables-demo/await-with observables-demo/result prn)
=> 42
```

The handler prints `42` in addition to the expression returning it. An
application can supply a handler that updates an activity indicator instead.
It can also keep a display subscription attached while the rest of the
program runs and detach it when the person finishes watching.

## Example: observing a CWR invocation in the REPL

A CWR invocation publishes progress and a final outcome. CWR gives those
values meaning and controls who can read them. RBel's observable operations
let a program receive them and choose when to wait.

This helper requests a response to a message and returns an observable for
the admitted invocation. The caller supplies the session, target coworker,
request, and grants. The request names the source message and required
execution integration. Read grants authorize observation.

```rbel code=request-observable-cwr-response pending
(def observables-demo/request-response
     (session target request request-grants read-grants)
  (let invocation
       (cwr/request-invocation session target 'respond_to--message
         request request-grants)
    (cwr/observe-invocation session invocation read-grants)))
```

CWR supplies current audience-visible activity to a new subscriber while
work is pending. After the invocation finishes, it supplies the final outcome
and completion immediately. Readers can inspect intermediate history through
CWR's resource reads.

In a configured Pocket Monsters session, send a move, request @gm's response,
and keep the returned observable. Each move uses its own request ID.

```rbel code=start-observable-adventure-turn pending
(set observables-demo/move
  (cwr/send-message pocket-monster/@you/session
    pocket-monster/conversation-ref
    '((send_id "observable-move-1")
      (text "I look through the watchtower doorway."))
    (list pocket-monster/@you/invocation-grant-ref)))

(set observables-demo/response
  (observables-demo/request-response
    pocket-monster/@you/session
    pocket-monster/@gm/ref
    (list
      '(request_id "observable-response-1")
      (list 'source_message_ref
        (std/field observables-demo/move 'message_ref))
      (list 'required_execution_integration_ref
        pocket-monster/@gm/codex-integration-ref))
    (list pocket-monster/@you/request-response-grant-ref)
    (list pocket-monster/@you/read-grant-ref)))
```

The request returns promptly, and @gm works while the calling program can
continue. In this REPL example, you can evaluate other expressions before
awaiting the response. To receive the final outcome quietly, await it.

```rbel code=await-adventure-outcome pending
(set observables-demo/outcome
  (std/observables/await observables-demo/response))
```

For activity display, supply the adventure's renderer to
`observables-demo/await-with`. The renderer follows the
[activity rules](../cwp/text-adventuring/scratchpad.rbel.md#outcomes-and-waiting):
it shows responding while published activity says `responding` and the
invocation remains pending, read at a consistent checkpoint. A terminal
outcome clears the indicator. Attaching after completion returns the final
outcome immediately.

Successful, failed, and cancelled invocations all yield final outcome values.
The caller can inspect their status and result. For a successful @gm response,
follow the outcome's reply reference to read the text.

```rbel code=read-adventure-reply pending
(if (= (std/field observables-demo/outcome 'status_code) 200)
    (let reply-ref
         (std/field (std/field observables-demo/outcome 'result)
           'reply_message_ref)
      (std/field
        (std/field
          (cwr/read-resource pocket-monster/@you/session reply-ref 'latest
            (list pocket-monster/@you/read-grant-ref))
          'data)
        'text))
    observables-demo/outcome)
```

Ctrl-C during the await returns you to the prompt while @gm continues.
Awaiting `observables-demo/response` again observes that same invocation.
