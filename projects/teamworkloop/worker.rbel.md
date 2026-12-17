# TeamWorkloop reply worker

The [chat host](chat.rbel.md) calls `worker/check-work` at startup and
after a post. It calls `worker/finish` when Codex answers. The room
keeps accepting messages while Codex works on one request at a time.

## Deliver new messages

All members share the assistant’s conversation memory. Fetch only messages
after the last delivery and before the next mention. Zero means a silent
delivery through the latest post.

```rbel code=delivery
(namespace worker)
(define-function deliver (thread message author question)
  (let through (io "through" folder thread)
    (let (_ instructions messages)
         (query store (arr "undelivered" through message "" thread))
      (io "codex" (arr folder thread message author question instructions messages)))))
```

## Take the next request

Drain queued mentions first so later posts never affect an earlier answer.
Coalesce ordinary posts by conversation while Codex is busy.

The host prints each status on one line with the request key.

```rbel string bind=started-label
Started
```

```rbel string bind=completed-label
Completed
```

```rbel code=queue
(set active nil conversation nil waiting nil)

(define-function check-work ()
  (when (and enabled (not active))
    (let pending (rest (query store '(array "next")))
      (if pending
        (let (key question author thread message) pending
          (set active key conversation thread)
          (say (io "trim" started-label) " " active)
          (deliver thread message author question))
        waiting
        (let thread (first waiting)
          (set waiting (rest waiting) active 'silent)
          (deliver thread 0 "" ""))))))

(define-function posted (thread ask)
  (unless (or ask (contains? waiting thread))
    (set waiting (append waiting (list thread))))
  (check-work))
(export check-work)
(export posted)
```

## Commit the reply

Keep the visible reply within the chat transport limit.

```rbel code=reply
(define-function read-answer (raw)
  (when (string? raw) (io "spaces" raw)))

(define-function limit-reply (answer)
  (if (identical? t (io "limit" answer 1600)) answer
      (cat (io "prefix" answer 1599) "…")))
```

If Codex returns no usable text, give the sender
a way to retry. Commit the reply before asking the queue for more work.
That order lets a restarted host skip requests that already have replies.

```rbel string bind=retry-message
I couldn't finish this request. Please mention me again to retry.
```

```rbel code=finish
(define-function publish (raw)
  (let answer (read-answer raw)
    (unless (and answer (identical? t (io "printable" answer)))
      (set answer (io "trim" retry-message)))
    (broadcast (query store (arr "reply" active (limit-reply answer))) nil nil conversation)
    (say (io "trim" completed-label) " " active)))

(define-function finish (raw)
  (unless (identical? active 'silent) (publish raw))
  (set active nil)
  (check-work))
(export finish)
```

The [restart test](test_assistant.rbel.md) interrupts a request, restarts
the room and checks that one reply links back to the original mention.
Run it from the repository root after [building the host](README.md).

```sh
deno run -A projects/teamworkloop/io.ts test_assistant
```
