# TeamWorkloop reply worker

The [chat host](chat.rbel.md) calls `worker/check-work` at startup and
after a post. It calls `worker/finish` when Codex answers. The room
keeps accepting messages while Codex works on one request per conversation at a time.

## Deliver new messages

All members share the assistant’s conversation memory. Fetch only messages
after the last delivery and before the next mention. Zero means a silent
delivery through the latest post.

```rbel code=delivery
(namespace worker)
(def deliver (thread message author question)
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
(set active nil waiting nil)

(def start-job (thread key message author question)
  (set active (bel/cons (list thread key message) active))
  (when key (say (io "trim" started-label) " " key))
  (deliver thread message author question))

(def available (thread)
  (and (< (length active) 4) (not (get thread active))))

(def check-work ()
  (when enabled
    (map (rest (query store '(array "jobs")))
      (fn ((_ key question author thread message))
        (when (available thread)
          (start-job thread key message author question))))
    (map waiting (fn (thread)
      (when (available thread)
        (set waiting (filter waiting (fn (n) (not (= n thread)))))
        (start-job thread nil 0 "" ""))))))

(def posted (thread ask)
  (unless (or ask (contains? waiting thread))
    (set waiting (append waiting (list thread))))
  (check-work))
(export check-work)
(export posted)
```

## Commit the reply

Progress is live only. Only a final answer closes the durable request.

```rbel code=reply
(def progress (thread text)
  (let job (get thread active)
    (when (and (second job) (identical? t (io "printable" text)))
      (map clients (fn ((peer name desktop))
        (if (identical? desktop 'v2) (io "progress" peer thread (third job) text)
            (and (not desktop) (= thread 1)) (send-line peer (arr "assistant (working)" text))))))))
(export progress)
```

If Codex returns no usable text, give the sender
a way to retry. Commit the reply before asking the queue for more work.
That order lets a restarted host skip requests that already have replies.

```rbel string bind=retry-message
I couldn't finish this request. Please mention me again to retry.
```

```rbel code=finish
(def finish (thread raw)
  (let key (second (get thread active))
    (when key
      (let answer (if (and (string? raw) (io "trim" raw) (identical? t (io "printable" raw)))
                      raw (io "trim" retry-message))
        (broadcast (query store (arr "reply" key answer)) nil nil thread)
        (say (io "trim" completed-label) " " key))))
  (set active (filter active (fn (job) (not (= thread (first job))))))
  (check-work))
(export finish)
```

The [restart test](test_assistant.rbel.md) interrupts a request, restarts
the room and checks that one reply links back to the original mention.
Run it from the repository root after [building the host](README.md).

```sh
deno run -A projects/teamworkloop/io.ts test_assistant
```
