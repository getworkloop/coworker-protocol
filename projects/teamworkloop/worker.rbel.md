# TeamWorkloop reply worker

The [chat host](chat.rbel.md) calls `worker/check-work` at startup and
after a post. It calls `worker/finish` when Codex answers. The room
keeps accepting messages while Codex works on one request per conversation at a time.

## Deliver new messages

Each responder has its own conversation memory. Fetch only messages
after the last delivery and before the next mention. Zero means a silent
delivery through the latest post. If a thread needs new tools, leave silent
posts in the graph. The next new mention reads from the beginning. A retry
of an already answered mention keeps its saved cursor.

```rbel code=delivery
(namespace worker)
(require "~@/projects/teamworkloop/coordination-input.rbel.md")
(define-function deliver (thread message author question actor)
  (let (through mode) (io "delivery-plan" folder thread message actor)
    (if (= mode "defer") (io "defer" thread)
        (let (instructions messages question-row parent-row model version context)
             (store/query store "undelivered" through message mode thread actor)
          (deliver-to-codex folder thread message author question instructions messages
                           question-row parent-row model version mode actor context)))))
```

## Take the next request

Drain queued mentions first so later posts never affect an earlier answer.
Coalesce ordinary posts by conversation while Codex is busy.
Read the graph's capacity once at startup. Each conversation can occupy
one slot, even when other slots are free.

The host prints each status on one line with the request key.

```rbel string bind=started-label
Started
```

```rbel string bind=completed-label
Completed
```

```rbel code=queue
(set requests nil active nil waiting nil timing nil scheduled-threads nil)
(define-function configure ()
  (set capacity (io "execution-limit")
       timing (identical? t (io "latency-enabled"))))
(export configure)
(define-function accepted (thread source)
  (when timing
    (io "latency-accepted" thread source (length active) (if (get thread active) t 'false))))
(export accepted)

; A running mention is also a durable job. An interrupted slot has
; lost its key but retains its nonzero source until its result arrives.
(define-function counts ()
  (list (if enabled (first (store/query store "job-count")) 0)
       (length active)
       (length (filter active (function (job) (second job))))
       (length (filter active (function (job)
         (and (not (second job)) (not (= 0 (third job)))))))
       (length waiting)))
(export counts)

; Bind each tool request to the responder assigned to this active message.
(define-function active-responder (thread message)
  (let job (get thread active)
    (and job (second job) (= message (third job)) (first (drop job 3)))))
(export active-responder)

(define-function start-job (thread key message author question actor)
  (when (and timing key) (io "latency-pickup" thread message))
  (set active (bel/cons (list thread key message actor) active))
  (when key (say (io "trim" started-label) " " key))
  (deliver thread message author question actor))

(define-function available (thread)
  (and (< (length active) capacity) (not (get thread active))))

(define-function notify-skipped (thread message)
  (map stop-peers (function (peer) (send-event peer "stopped" thread message))))

(define-function check-work ()
  (when enabled
    (map (store/query store "jobs" "worker")
      (function ((key question author thread message scheduled-flag actor))
        (when (available thread)
          (let scheduled (identical? scheduled-flag t)
            (if (or (not scheduled) (first (store/query store "start-scheduled" key)))
                (do (when scheduled (bel/push thread scheduled-threads))
                    (start-job thread key message author question actor))
                (do (notify-skipped thread message) (publish-schedules)))))))
    (map waiting (function (thread)
      (when (available thread)
        (set waiting (filter waiting (function (n) (not (= n thread)))))
        (start-job thread nil 0 "" "" "assistant"))))))

(define-function posted (thread ask)
  (unless (or ask (contains? waiting thread))
    (set waiting (append waiting (list thread))))
  (check-work))
(export check-work)
(export posted)

; Keep the slot until its result drains. Never publish a late answer or
; let it complete a subsequent job on the same conversation.
(define-function interrupt (thread source)
  (when timing (io "latency-stop" thread source))
  (let job (get thread active)
    (when (and (second job) (= source (third job)))
      (set active (map active (function (row)
        (if (= thread (first row)) (list thread nil source) row))))
      (when (get thread requests)
        (set requests (filter requests (function (row) (not (= thread (first row))))))
        (io "discovered" thread 'null))
      (io "interrupt" thread))))
(define-function interrupt-group (thread source children)
  (each row (prepend children (list thread source))
    (let (target id) row
      (interrupt target id)
      (notify-skipped target id)))
  (check-work))
(export interrupt-group)

```

## Check the active request

A tool call can arrive after a member stops a reply. The worker asks
CWR to read only if the conversation still has the same active request.

```rbel code
(define-function discover (thread source name args)
  (let job (get thread active)
    (io "discovered" thread
      (if (and (second job) (= source (third job)))
          (first (store/query store
            (if (contains? '("cwr_create_intent" "cwr_link_intent" "cwr_trace_intent") name)
                "intent-graph" "discover") (second job) name args thread))
          'null))))
(export discover)
```

## Wait for a linked reply

Keep only the waiting tool call in memory. The post, child job, and
reply are durable. On completion, read the receipt again with current
permissions. A full worker pool rejects new requests before posting.

Only the host needs the delivery to notify subscribers. Send the
[transport](worker_transport.ts) the IDs and reply fields it needs for
Codex. A permission check can succeed with no operations. A rejected
request returns `null`.

```rbel code
(define-function reject-tool (thread)
  (io "discovered" thread 'null))

(define-function coordinate (thread source fields)
  (with (job (get thread active)
         target (second fields)
         rules (coordination/policy (path "coordination.rbel.md"))
         ask (not (= "-" (first (drop fields 5))))
         result (when (and (= (active-responder thread source) "assistant") (pair? rules))
           (store/query store "coordinate" (second job) fields rules thread (io "now")
             (if (and (= admission "running") (or (not ask) (available target))) 1 0)))
         status (first result) id (second result) delivery (third result))
    (if (and (= status "pending") (not (get target active)) (not (available target)))
        ; A recovered child may still be queued when all slots are occupied.
        (reject-tool thread)
        (= status "pending")
        (do (unless (= "start" (first fields))
              (bel/push (list thread source fields) requests))
            (when delivery
              (map stop-peers (function (peer) (send-event peer "pending" target id)))
              (broadcast delivery nil nil target))
            (check-work)
            (when (= "start" (first fields))
              (io "coordinated" thread (list "pending" target id))))
        (contains? '("stopped" "replay") status)
        (do (when (= status "stopped")
              (interrupt-group target id (drop result 2)))
            (io "coordinated" thread (list "stopped" target id)))
        (= status "sent")
        ; A plain note must not occupy the destination's worker slot.
        ; The next request reads the committed history when it starts.
        (do (when delivery (broadcast delivery nil nil target))
            (io "coordinated" thread (list status target id)))
        (= status "answered")
        (let (reply author text) (drop result 2)
          (io "coordinated" thread (list status target id reply author text)))
        (contains? '("branch" "renamed" "archived" "restored") status)
        (do (when delivery (share-room nil 'null delivery))
            (io "coordinated" thread (list status id)))
        (= status "permissions") (io "coordinated" thread result)
        (reject-tool thread))))
(define-function request-work (thread source name args)
  (let fields (when (and (not (contains? arguments "--no-coordination")) (= (active-responder thread source) "assistant"))
                (safe (coordination/request name args)))
    (if fields (coordinate thread source fields) (reject-tool thread))))
(export request-work)

(define-function resume-requests (target)
  (let previous requests
    (set requests nil)
    (each row previous
      (let (thread source fields) row
        (if (= target (second fields))
            (coordinate thread source fields)
            (bel/push row requests))))))
(export resume-requests)
```

## Commit the reply

Keep up to 32 public notes (commentary or timestamped tool outcomes) and the
number of delegated coworkers on this attempt. Never retain operation
details. Stopping a job discards its notes. Only the reply closes the request.

```rbel code=reply
(define-function remember (job text activity)
  (with (detail (pair? activity)
          notes (first (drop job 4)) count (or (first (drop job 5)) 0))
    (with (coworker (and detail (= (second activity) "coworker"))
           note (if detail (io "activity-note" activity)
                    (when (io "trim" text) (take text 2048))))
      (when (or coworker note)
        (let updated (append (take job 4)
            (list (if note (bel/cons note (take notes 32)) notes)
                  (if coworker (+ count 1) count)))
          (set active (map active (function (row)
            (if (= (first job) (first row)) updated row)))))))))

(define-function progress (thread text activity)
  (let job (get thread active)
    (when (and (second job) (identical? t (io "printable" text)))
      (remember job text activity)
      (map clients (function ((peer name desktop))
        (if (identical? desktop 'v2) (io "progress" peer thread (third job) text activity)
            (and (not desktop) (= thread 1)) (send-event peer (append (fourth job) " (working)") text)))))))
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
      (with (valid (and (string? raw) (io "trim" raw) (identical? t (io "printable" raw)))
             answer (if valid raw (io "trim" retry-message)))
        (let work (when (drop job 4)
          (let (notes count) (drop job 4)
            (work-summary count (if (drop notes 32)
              (bel/cons "Earlier updates omitted." (reverse (take notes 31)))
              (reverse notes)))))
          (broadcast (apply store/query (append (list store "reply" key answer (io "now"))
            (if valid (when work (list 1 work))
                  (list 1 (or work (work-summary nil nil)) "failed")))) nil nil thread))
        (say (io "trim" completed-label) " " key))))
  (when (contains? scheduled-threads thread)
    (set scheduled-threads (filter scheduled-threads (function (n) (not (= n thread)))))
    (schedules-changed))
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
