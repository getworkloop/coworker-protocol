# TeamWorkloop reply worker

The [chat host](chat.rbel.md) calls `worker/check-work` at startup and
after a mention. It calls `worker/finish` when Codex answers. The room
keeps accepting messages while Codex works on one request at a time.

## Deliver a mention

The [Codex client](codex_worker.ts) keeps one thread per conversation.
Membership only grows, so the newest member sees the history shared by
everyone. The client excludes messages committed after the mention.

```rbel code=delivery
(namespace worker)
(def ask (question author instructions thread message)
  (let reader (first (reverse people))
    (io "codex" (arr thread message author question instructions
                     (prepend (history-for reader thread) 'array)))))
```

## Take the next request

The queue returns an empty array when nobody is waiting. Otherwise
`let` names the six fields in the order that `launch/pending` sends them.
Keep the request key and its context until the result arrives.

The host prints each status on one line with the request key.

```rbel string bind=started-label
Started
```

```rbel string bind=completed-label
Completed
```

```rbel code=queue
(set active nil
     conversation nil)

(def check-work ()
  (when (and enabled (not active))
    (let pending (rest (query store '(array "next")))
      (when pending
        (let (key question author thread message instructions) pending
          (set active key
               conversation thread)
          (say (io "trim" started-label) " " active)
          (ask question author instructions thread message))))))
(export check-work)
```

## Commit the reply

Keep the visible reply within the chat transport limit.

```rbel code=reply
(def read-answer (raw)
  (when (string? raw) (io "spaces" raw)))

(def limit-reply (answer)
  (if (id t (io "limit" answer 1600)) answer
      (cat (io "prefix" answer 1599) "…")))
```

If Codex returns no usable text, give the sender
a way to retry. Commit the reply before asking the queue for more work.
That order lets a restarted host skip requests that already have replies.

```rbel string bind=retry-message
I couldn't finish this request. Please mention me again to retry.
```

```rbel code=finish
(def finish (raw)
  (let answer (read-answer raw)
    (unless (and answer (id t (io "printable" answer)))
      (set answer (io "trim" retry-message)))
    (broadcast (query store (arr "reply" active (limit-reply answer))) nil nil conversation)
    (say (io "trim" completed-label) " " active)
    (set active nil)
    (check-work)))
(export finish)
```

The [restart test](test_assistant.rbel.md) interrupts a request, restarts
the room and checks that one reply links back to the original mention.
Run it from the repository root after [building the host](README.md).

```sh
deno run -A projects/teamworkloop/io.ts test_assistant
```
