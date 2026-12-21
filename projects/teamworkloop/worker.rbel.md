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
(define-function deliver (thread message author question)
  (let through (io "through" folder thread)
    (let (_ instructions messages question-row parent-row model)
         (query store (arr "undelivered" through message "" thread))
      (io "codex" (arr folder thread message author question instructions messages question-row parent-row model)))))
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

; A running mention is also a durable job. An interrupted slot has
; lost its key but retains its nonzero source until its result arrives.
(define-function counts ()
  (arr (if enabled (second (query store '(array "job-count"))) 0)
       (length active)
       (length (filter active (function (job) (second job))))
       (length (filter active (function (job)
         (and (not (second job)) (not (= 0 (third job)))))))
       (length waiting)))
(export counts)

(define-function start-job (thread key message author question)
  (set active (bel/cons (list thread key message) active))
  (when key (say (io "trim" started-label) " " key))
  (deliver thread message author question))

(define-function available (thread)
  (and (< (length active) 4) (not (get thread active))))

(define-function check-work ()
  (when enabled
    (map (rest (query store '(array "jobs")))
      (function ((_ key question author thread message))
        (when (available thread)
          (start-job thread key message author question))))
    (map waiting (function (thread)
      (when (available thread)
        (set waiting (filter waiting (function (n) (not (= n thread)))))
        (start-job thread nil 0 "" ""))))))

(define-function posted (thread ask)
  (unless (or ask (contains? waiting thread))
    (set waiting (append waiting (list thread))))
  (check-work))
(export check-work)
(export posted)

; Keep the slot until its result drains. Never publish a late answer or
; let it complete a subsequent job on the same conversation.
(define-function interrupt (thread source)
  (let job (get thread active)
    (when (and (second job) (= source (third job)))
      (set active (map active (function (row)
        (if (= thread (first row)) (list thread nil source) row))))
      (io "interrupt" thread)))
  (check-work))
(export interrupt)
```

## Commit the reply

Keep the latest 32 public notes (up to 2048 characters each) and the
number of delegated coworkers on this attempt. Never retain operation
details. Stopping a job discards its notes. Only the reply closes the request.

```rbel code=reply
(define-function remember (job text activity)
  (with (detail (and (pair? activity) (identical? (first activity) 'array))
          notes (fourth job) count (or (first (drop job 4)) 0))
    (when (if detail (= (third activity) "coworker") (io "trim" text))
      (let updated (append (take job 3)
          (if detail (list notes (+ count 1))
              (list (bel/cons (take text 2048) (take notes 31)) count)))
        (set active (map active (function (row)
          (if (= (first job) (first row)) updated row))))))))

(define-function progress (thread text activity)
  (let job (get thread active)
    (when (and (second job) (identical? t (io "printable" text)))
      (remember job text activity)
      (map clients (function ((peer name desktop))
        (if (identical? desktop 'v2) (io "progress" peer thread (third job) text activity)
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
(define-function finish (thread raw)
  (with (job (get thread active) key (second job))
    (when key
      (let answer (if (and (string? raw) (io "trim" raw) (identical? t (io "printable" raw)))
                      raw (io "trim" retry-message))
        (let work (when (drop job 3)
          (append (arr "work-v1" (first (drop job 4))) (reverse (fourth job))))
          (broadcast (query store (append (arr "reply" key answer (io "now"))
            (when work (list 1 work)))) nil nil thread))
        (say (io "trim" completed-label) " " key))))
  (set active (filter active (function (job) (not (= thread (first job))))))
  (check-work))
(export finish)
```

The [restart test](test_assistant.rbel.md) interrupts a request, restarts
the room and checks that one reply links back to the original mention.
Run it from the repository root after [building the host](README.md).

```sh
deno run -A projects/teamworkloop/io.ts test_assistant
```
