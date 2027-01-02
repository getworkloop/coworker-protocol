# TeamWorkloop chat

The host keeps a shared conversation open as people leave and rejoin.
Desktop replay shares the event queue with posts and other joins.
Each conversation switches to live delivery after its last page.

[Start a host or join a room](README.md#start-the-host) through [io.ts](io.ts).
Use a fresh directory for a new room. The first start writes a private
key, a certificate and invitations there. Keep each invitation private.

## Open a room

The host tracks connected clients and their subscriptions in memory.
In RBel the operation comes first. For example, `(io "mkdir" folder)`
asks the adapter to create the room directory.

```rbel code
(namespace nil)
(require "~@/areas/rbel/turns.rbel.md")
(require "~@/projects/teamworkloop/common.rbel.md")
(require "~@/areas/cwr/adapters/graph-terminal.rbel.md")
(require "~@/projects/teamworkloop/worker.rbel.md")
(set nl (list \lf) clients nil move-previews nil observers nil observer-token nil
     observation-peers nil observation-watches nil page-watches nil page-pool nil page-jobs nil opening-jobs nil page-id 0
     yield-output nil next-turn nil
     opening-replies nil delivery-budget 8
     intent-peers nil reaction-peers nil typing-peers nil typing-rooms nil
     personal nil read-peers nil stop-peers nil schedule-peers nil)
(define-function initialize ()
  (io "mkdir" folder)
  (when (and enabled (not (contains? arguments "--coordination")))
    (io "create" (path "coordination.rbel.md")
      (append "# Assistant coordination within the active conversation tree" nl nl
        "```rbel code=grants" nl
        "'((\"allow\" \"assistant\" \"tree\" \"send\")" nl
        "  (\"allow\" \"assistant\" \"tree\" \"invoke\")" nl
        "  (\"allow\" \"assistant\" \"tree\" \"branch\")" nl
        "  (\"allow\" \"assistant\" \"tree\" \"include\")" nl
        "  (\"allow\" \"assistant\" \"tree\" \"rename\")" nl
        "  (\"allow\" \"assistant\" \"tree\" \"archive\")" nl
        "  (\"allow\" \"assistant\" \"tree\" \"restore\"))" nl "```" nl)))
  (io "create" (path "openssl.cnf")
    (append "[req]" nl "distinguished_name=dn" nl "[dn]" nl "[server]" nl
            "subjectAltName=DNS:launch.local" nl))
  (unless (= 0 (run-command "openssl" "req" "-x509" "-newkey" "rsa:2048" "-nodes" "-days" "30"
         "-subj" "/CN=launch.local" "-config" (path "openssl.cnf") "-extensions" "server"
         "-keyout" (path "host.key") "-out" (path "host.pem")))
    (error 'certificate-failed))
  (map '("randall" "dan") issue--invitation))
```

## Deliver committed messages

Terminal readers see the quoted text. Desktop receives the original
reference and a receipt only on the connection that posted the message.

```rbel code
(define-function send-message (peer row desktop receipt n)
  (let (author text quote ref source . timing) row
    (if desktop
        (apply send-event
          (append (list peer "message" ref author text (or (list-values source) 'null)
                        (or receipt 'null))
                  (when (identical? desktop 'v2) (prepend timing n))))
        (pair? source) (send-event peer author text quote)
        (send-event peer author text))))
(define-function broadcast (deliveries sender receipt n)
  (map clients
    (function ((peer person desktop))
      (let delivery (get person deliveries)
        (when (and delivery (or (= n 1) (identical? desktop 'v2)))
          (send-message peer (second delivery) desktop (when (= peer sender) receipt) n)))))
  ; Advance live cursors only after sending the corresponding message.
  (when (pair? personal) (io "project-broadcast" deliveries n sender receipt))
  (when resumable (resume-post deliveries n))
  (when page-watches (refresh-pages n)))
```

## Catch up before joining the live conversation

The host checks the invitation before asking the store for history.
Terminal and Desktop v1 clients receive the first conversation.
Desktop v2 receives the member’s catalog and messages. The store
checks access to messages and quoted sources.
The adapter batches the authorized rows for delivery.

The [delivery test](test_chat.rbel.md#replay-a-batch-and-one-more-message)
checks that a returning client sees the same messages in the same order.

```rbel code
(define-function history-for (name n) (store/query-fields store "history" "member" name "conversation" n))
```

All channels and branches share the same human participants. When a
conversation closes, remove it from the list of rooms that relay typing
updates. Other devices belonging to the sender skip the update too.

```rbel code
(define-function typing-room (row)
  (let n (first row)
    (set typing-rooms (filter typing-rooms (function (id) (not (= id n)))))
    (when (= "open" (first (drop row 4))) (set typing-rooms (prepend typing-rooms n)))))
(define-function relay-typing (peer name n state)
  (when (and (= admission "running") (contains? typing-peers peer) (contains? typing-rooms n))
    (map clients (function ((socket person mode))
      (when (and (not (= person name)) (contains? typing-peers socket))
        (send-event socket "typing" n name (if (= state "start") t 'false)))))))
```

Two subscribers may have access to different messages. Read reactions
through each subscriber’s own session, even on retry.

```rbel code
(define-function share-reactions (n source)
  (map reaction-peers (function ((socket person))
    (let result (store/query store "reactions" person "" (list source) n)
      (when (= "reactions" (first result))
        (send-event socket "reaction-state" n source (third result)))))))
```

A member can watch a review after reading it. Keep watches on the
connection and check the reader again before publishing a change. No
score, reason or reader list travels in the notification.

```rbel code
(define-function share-observations (n source)
  (map observation-watches (function ((socket person room message))
    (when (and (= room n) (= source message))
      (let result (store/query store "observation-access" person "" source n)
        (if (= "visible" (first result))
            (send-event socket "observation-changed" n source)
            (do (send-event socket "observation-unavailable" n source)
                (set observation-watches
                  (filter observation-watches (function (w) (not (= w (list socket person n source)))))))))))))
(define-function handle-observation (peer name receipt payload n)
  (with (result (store/frame store "observations" name receipt payload n)
         watch (list peer name n (first payload)))
    (when (and (= "observations" (first result)) (contains? observation-peers peer)
               (not (contains? observation-watches watch)))
      (set observation-watches (prepend observation-watches watch)))
    (when (= "observed" (first result)) (share-observations n (first payload)))
    (send-line peer result)))
```

An accepted resume sends the missing messages immediately after the
catalog. Serial replay queues one page at a time. Pinned readers can
compute a task's first page and one continuation before publication.
The host delivers those pages in order and defers new posts to the
snapshot rooms until replay finishes. Only publish a cursor once all
conversations have caught up.
Maintenance probes hash the original conversation-then-messages order.
Keep that order and the synchronous read for probes and for rooms that
disable resume because their membership or history can change.

```rbel code
(define-function finish--desktop (peer name resume)
  (when resume (io "resume-finish" peer name))
  (send-event peer "ready")
  (io "ready" peer))

; Partition only the visible catalog, preserving order. Each task is
; bounded independently of the number of rooms or available readers.
(define-function history-plan (rooms)
  (let tasks nil
    (while rooms
      (set tasks (prepend tasks (list (take rooms 8) 0)))
      (set rooms (drop rooms 8)))
    (reverse tasks)))

(define-function send-batches (peer batches)
  (let pending (list-values batches)
    (while pending
      (io "frames" peer (first pending))
      (yield-output)
      (set pending (rest pending)))))

; Send at most 32 ordered frames per adapter call. Finish the snapshot
; in this turn so a live update or stops-ready cannot overtake it.
(define-function send-rows (peer rows render)
  (while rows
    (with (batch nil left 32)
      (while (and rows (> left 0))
        (set batch (prepend batch (render (first rows)))
             rows (rest rows) left (- left 1)))
      (io "frames" peer (reverse batch)))))

; Keep both catalog walks iterative. On large directories, map and
; filter spend most of an empty delta inspecting callback inputs.
(define-function replay--desktop (peer name resume (optional snapshot nil))
  (with (live (= admission "running")
         catalog (or snapshot (store/query store (if live "desktop-catalog" "catalog-read") name))
         capabilities (when live
                        (append (first catalog)
                          (when (and resumable (not (pair? personal)))
                            (append '("history-page-v1")
                              (when (contains? arguments "--prototype-watch") '("history-watch-v1"))))))
         conversations (unless snapshot (if live (list-values (second catalog)) catalog))
         rooms (when snapshot (list-values (second snapshot))))
    (apply send-welcome
      (append (list peer "desktop-v2" name people enabled
                    "progress" "stop" "create-channel" "read-positions" "attachments-v1")
              (when live
                (list (if (and enabled (identical? t (io "customer-operator" peer name)))
                          (append capabilities (list "customers-v1"))
                          capabilities) "typing-v1"))))
    (when live
      (set typing-rooms (if snapshot (list-values (third snapshot))
        (with (pending conversations ids nil)
          (while pending
            (when (= "open" (first (drop (first pending) 4)))
              (set ids (prepend ids (first (first pending)))))
            (set pending (rest pending)))
          (reverse ids)))))
    (with (paged (and live resumable)
           delta (and resume (identical? t (io "resume-plan" peer name (second resume)))))
      (if snapshot
          (send-batches peer (fourth snapshot))
          (let pending conversations
            (while pending
              (send-event peer "conversation" (first pending) 'null)
              (unless paged (io "desktop-history" store peer name (first (first pending))))
              (set pending (rest pending)))))
      (if (and paged (or rooms conversations) (not delta))
          (with (rooms (or rooms (map conversations first))
                 lazy (and resume (rest rooms) (not (= (second resume) "full-v1"))
                           (not (starts-with? (second resume) "recent-"))))
            (when lazy
              (if snapshot
                  (send-batches peer (first (drop snapshot 4)))
                  (send-rows peer (store/query store "history-index" name)
                    (function (row) (list "history-index" row)))))
            (io "queue-history" store peer name (history-plan (if lazy (take rooms 1) rooms))
                (if resume t 'false)))
          (finish--desktop peer name resume)))))
```

For example, if a reader reconnects after message 12, the host can
send just the missing messages when it accepts the resume plan.
On multi-room resets, resume-v1 sends a visible history index and
the newest 32 messages of the first room. A recent-v2-ROOM-END reset
reads just that room through the requested visible count. Only rooms
from this member's catalog can enter a plan. Use recent-v2-0-0 for a page in every room or full-v1 for a complete
reset. Plain desktop-v2 and maintenance probes retain full replay.

After ready, subscribe-attention requests ownership IDs and notification
previews. A pinned reader can scan them independently of the writer.
Desktop reconciles these with messages it already received live.

Register the client before
yielding so it also receives changes to the catalog during replay.

```rbel code
(define-function accept-peer (peer input)
  (with (resume (and resumable (= admission "running") (starts-with? input "resume-v1 ")
                     (let login (io "resume-login" input) (when (pair? login) login)))
          line (if resume (first resume) input)
          desktop (if (starts-with? line "desktop-v2 ") 'v2 (starts-with? line "desktop-v1 "))
          token (io "trim" (if desktop (bel/cut line 12) line))
          name (second (get token members)))
    (if (and observer-token (= observer-token token) (identical? desktop 'v2))
        (do (io "authenticated" peer t)
            (send-event peer "observations-v1" "assistant")
            (io "ready" peer)
            (set observers (prepend observers peer)))
        (and (pair? personal) (not name) (identical? desktop 'v2)
             (identical? t (io "project-login" peer token (if resume t 'false)))) nil
        (not name) (do (io "rejected" peer) (io "stop" peer))
      (do
        (io "authenticated" peer (if (identical? desktop 'v2) t 'false))
        (if (and resume (= (second resume) "-") (integer? page-pool))
            (start-opening peer name resume)
            (join-peer peer name resume desktop nil))))))

(define-function join-peer (peer name resume desktop snapshot)
  (if (identical? desktop 'v2)
      (replay--desktop peer name resume snapshot)
      (let history (history-for name 1)
        (if desktop (send-welcome peer "desktop-v1" name people enabled (length history))
            (send-event peer "joined" name))
        (map history (function (row) (send-message peer row desktop nil 1)))
        (io "ready" peer)))
  (set clients (prepend clients (list peer name desktop))))

; Begin generated sidebar
(define-function i2-sidebar-request (member)
  (list "i2-sidebar" member))
; End generated sidebar

; A fresh reset has no valid cursor. Keep it off the broadcast roster
; until catalog and index match the writer, then register in the same
; host turn as the history pin. A raced write invalidates the whole read.
(define-function start-opening (peer name resume)
  (let position (first (store/query store "log-position"))
    (io "hold-input" peer)
    (set page-id (+ page-id 1)
         opening-jobs (prepend opening-jobs (list page-id peer name resume position)))
    (io "write" page-pool (append "background " (rbel/integer/to-text page-id) " "
      (rbel/integer/to-text position) " "
      (rbel/capability "write-call" (i2-sidebar-request name))))))

(define-function finish-opening (id line)
  (let (key peer name resume position) (get id opening-jobs)
    (set opening-jobs (filter opening-jobs (function (j) (not (= id (first j))))))
    (if (not (= admission "running")) (io "stop" peer)
        (let reply (when (and (not (= line "busy"))
                              (= position (first (store/query store "log-position"))))
                      (rbel/capability "read-call" line))
          (join-peer peer name resume 'v2
            (when (= (first reply) "i2-sidebar") (rest reply)))
          (io "release-input" peer)))))

(define-function cancel-peer-reads (peer)
  (let keep (function (j) (not (= peer (second j))))
    (when (integer? page-pool)
      (map (append opening-jobs page-jobs) (function (job)
        (unless (keep job)
          (io "write" page-pool (append "cancel " (rbel/integer/to-text (first job))))))))
    (set opening-jobs (filter opening-jobs keep) page-jobs (filter page-jobs keep))))
```

## Share a conversation change

Desktop v2 clients receive the updated conversation. Only the client
that requested the change gets its receipt or learns of a conflict.

```rbel code
(define-function share-room (peer receipt row)
  (typing-room row)
  (when (pair? personal) (io "project-status" row))
  (map clients (function ((socket person mode))
    (when (identical? mode 'v2)
      (let visible (if (> (third (rest row)) 0) (store/query store "member-row" person row) row)
        (send-event socket "conversation" visible (if (= socket peer) receipt 'null)))))))

(define-function change-room (peer name receipt n op request)
  (let row (store/query store (symbol-to-text op) name receipt (record/get request 'title) n
                        (record/get request 'source))
      (if row
        (share-room peer receipt row)
        (send-event peer "conflict" receipt))))
```

## Stop an assistant response

A subscriber first receives the stopped and pending requests.
When the store accepts a new stop, the host interrupts the worker and
tells subscribers. Repeating that stop returns the same confirmation
without interrupting the worker again.

```rbel code
(define-function subscribe-stop (peer name)
  (set stop-peers (prepend stop-peers peer))
  (send-rows peer (store/query store "stops" name)
    (function ((n source who receipt)) (list "stopped" n source)))
  (send-rows peer (store/query store "pending" name)
    (function ((n source)) (list "pending" n source)))
  (send-event peer "stops-ready"))

(define-function stop-response (peer name receipt n source)
  (let (status . children) (if (= source 0) '("denied")
                  (store/query-fields store "stop-at" "member" name "conversation" n
                            "message" source "receipt" receipt "time" (io "now")))
    (if (= "stopped" status)
        (do (worker/interrupt-group n source children) (publish-schedules)
            (send-event peer "stop-result" receipt "stopped"))
        (= "replay" status) (send-event peer "stop-result" receipt "stopped")
        (send-event peer "stop-result" receipt "denied"))))
```

## Keep a reader’s devices in sync

When someone reads through a message on one device, the host sends the
updated position to that person’s subscribed connections. A nonpositive
message number leaves the position unchanged. The receipt
goes back to the device that advanced the position.

```rbel code
(define-function subscribe-reads (peer name)
  (set read-peers (prepend read-peers peer))
  ; The store already returns the exact positional fields for each
  ; read-position frame. Share the event name across the batch.
  (let rows (store/query store "positions" name)
    (while rows
      (io "frames" peer (take rows 32) "read-position")
      (set rows (drop rows 32)))))

(define-function advance-read (peer name n id receipt)
  (let through (first (if (not (= id 0))
                       (store/query-fields store "read-through" "member" name "conversation" n "message" id)
                       (store/query-fields store "read-position" "member" name "conversation" n)))
    (map clients (function ((socket member desktop))
      (when (and (= name member) (contains? read-peers socket))
        (send-event socket "read-position" n through (if (= peer socket) receipt 'null)))))))
```

## Finish pending work before a restart

A drain gives workers time to finish. Once jobs, occupied slots and
waiting work reach zero, the host records the log position that the
operator can use for the switch.

```rbel code
; The single host loop waits for every store acknowledgement. Once all
; workers return, sync the committed log before declaring a frozen position.
(set admission "running" frozen nil)
(define-function settle (counts)
  (let (jobs slots mentions interrupted waiting) counts
    (when (and (= admission "draining") (= jobs 0) (= slots 0) (= waiting 0))
      (set frozen (first (store/query store "log-position")) admission "drained"))))
(define-function check-drain ()
  (when (= admission "draining") (settle (worker/counts))))
```

## Wake the host for scheduled messages

Each subscriber gets a schedule for their own account. When a schedule
changes, refresh those views and set the timer for the next delivery.
During a drain, clear the timer so no new scheduled work starts.

```rbel code
(define-function schedule-snapshot (peer name)
  (send-event peer "schedules" (store/frame store "schedules" name)))

(define-function publish-schedules ()
  (map schedule-peers (function ((peer name)) (schedule-snapshot peer name))))

(define-function schedules-changed ()
  (publish-schedules)
  (arm))

(define-function arm ()
  (arm-timer (when (and enabled (= admission "running")) (store/next-time store))))

(define-function wake ()
  (when (and enabled (= admission "running"))
    (let rows (store/query store "wake" (io "now"))
      (map rows (function ((n source deliveries))
        (map stop-peers (function (peer) (send-event peer "pending" n source)))
        (broadcast deliveries nil nil n)))
      (when rows (worker/check-work)))
    (schedules-changed)))
```

## Switch hosts

The operator can resume delivery or request a switch. A sealed host
stays closed to new work. Reopening clears the saved log position.

```rbel code
(define-function operator (id action)
  (if (and (= action "drain") (= admission "running")) (set admission "draining")
      (and (= action "resume") (not (= admission "restarting"))) (set admission "running" frozen nil))
  (let counts (worker/counts)
    (when (= action "drain") (settle counts))
    (when (= action "switch")
      (let decision (transition id admission frozen counts)
        (if (= decision "seal") (set admission "restarting")
            (= decision "open") (set admission "running" frozen nil))))
    (when (contains? '("resume" "switch" "drain") action) (arm))
    (when (and (= admission "running") (contains? '("resume" "switch") action))
      (worker/check-work)
      (set counts (worker/counts)))
    (report-status id admission counts frozen)))
```

## Handle a request during maintenance

A Desktop client may have sent a message just before the drain and
missed its receipt. The host can still look up the original send.
A matching retry returns the saved reference. A new message must wait
until the host resumes.

```rbel code
(define-function post-message (peer name desktop receipt n text files)
  (if (and (not desktop) (not (= admission "running"))) (io "stop" peer)
      (and (string? receipt) receipt (identical? t (io "limit" receipt 64))
           (identical? t (io "printable" receipt)) (trim--printable-text text))
      (with (trimmed (io "trim" text)
              mention (when enabled (io "mention" trimmed))
              addressed (and mention (not (= mention "")))
              key (if desktop (text/join "desktop:" receipt) receipt)
              response (if (= admission "running")
                          (store/query store (if addressed "ask" "send") name key text n
                                       (io "now") (store/files files) (or mention ""))
                          (store/query store "lookup-send" name key text n 0 (store/files files)))
              ask (= (first response) "queued")
              result (if ask (second response) response))
        (if (= (first result) "replay") (send-event peer "replay" receipt (second result))
            (= (first result) "maintenance") (send-event peer "conflict" receipt "maintenance")
            (= (first result) "conflict") (send-event peer "conflict" receipt)
            (do
              ; Mark new work before delivery so a view attaching on the
              ; message can take the same pending snapshot as a reconnect.
              (when ask
                (let ref (fourth (second (first result)))
                  (worker/accepted n (third ref))
                  (map stop-peers (function (socket)
                    (send-event socket "pending" n (third ref))))))
              (broadcast result peer receipt n)
              (when enabled (worker/posted n ask)))))
      (io "stop" peer)))
```

## Which requests can the host accept?

Observers can only submit observations. A member can still fetch files
during a drain and stop pending work until the host freezes. Read updates
return the saved position while maintenance is in progress.

A configured delivery operator can list, set up or retry a customer. Check
the authenticated member on each request. Only the requesting connection
receives the result. See [customer setup](graph_manager.md).

Schedule changes refresh subscribers. Coworker changes require a valid
payload. Remaining room changes wait until maintenance ends.

```rbel code
(define-function handle--schedule (peer name receipt n op request)
  (let text (record/get request 'text)
    (if (and enabled (= admission "running")
             (or (not (identical? op 'schedule)) (trim--printable-text text)))
        (do (send-line peer (store/frame store (symbol-to-text op) name receipt text n
                               (record/get request 'due) (io "now")))
            (unless (identical? op 'get-schedule) (schedules-changed)))
        (send-event peer "conflict" receipt))))

(define-function change--coworker (peer name receipt op request)
  (let payload (record/get request 'payload)
    (if (not (= admission "running")) (send-event peer "conflict" receipt "maintenance")
        (not payload) (send-event peer "conflict" receipt "invalid-coworker")
        (send-line peer (store/frame store (symbol-to-text op) name receipt (record/get request 'coworker) payload)))))

(define-function handle--management-request (peer name receipt n op request)
  (if (identical? op 'graph-server-v1)
      (if (= admission "running")
          (io "graph-operation" peer name receipt
              (record/get request 'action) (record/get request 'value))
          (send-event peer "graph-server-v1" receipt 'null))
      (identical? op 'customers-v1)
      (if (and enabled (= admission "running") (identical? t (io "customer-operator" peer name)))
          (io "customer-operation" peer name receipt
              (record/get request 'action) (record/get request 'value))
          (send-event peer "customers-v1" receipt 'null))
      (contains? '(schedule get-schedule cancel-schedule) op)
      (handle--schedule peer name receipt n op request)
      (contains? '(duplicate-coworker edit-coworker invite-coworker) op)
      (change--coworker peer name receipt op request)
      (= admission "running") (change-room peer name receipt n op request)
      (send-event peer "conflict" receipt "maintenance")))
```

Summary and intent each carry a revision to the store.
During maintenance, reply with the error for the requested operation.

```rbel code
; Project only the changed source. Desktop already has the viewer's
; direct edges. A notice never writes a message or advances a watch.
(define-function send-intents (socket person (optional n))
  (send-rows socket (if n (store/query store "desktop-intent-positions" person n)
                         (store/query store "desktop-intent-positions" person))
    (function (position) (list "intent_changed" position))))

(define-function share-intent (n)
  (map intent-peers (function ((socket person)) (send-intents socket person n))))

(define-function handle--conversation-details (peer name receipt n op request)
  (if (= admission "running")
      (let field (if (identical? op 'conversation-intent) 'intent 'summary)
        (with (change (record/get request field)
               reply (store/frame store (symbol-to-text op) name receipt change n
                                  (record/get request 'revision)))
          (when (and (identical? field 'intent) (= "save" (first change))
                     (= "conversation-intent" (first reply)))
            (share-intent n))
          (send-line peer reply)))
      (send-event peer (append (symbol-to-text op) "-error") receipt "maintenance")))
```

Send the new reaction state before the receipt. A subscribed writer can
toggle again as soon as the receipt arrives.

```rbel code
(define-function handle--reactions (peer name receipt n payload)
  (if (= admission "running")
      (let result (store/frame store "reactions" name receipt payload n)
        (when (= "reacted" (first result)) (share-reactions n (first payload)))
        (send-line peer result))
      (send-event peer "reaction-error" receipt "maintenance")))
```

Stopping the last job can finish a drain. During maintenance, a read
request returns the saved position without advancing it.

```rbel code
(define-function handle--stop (peer name receipt n message)
  (when (contains? stop-peers peer)
    (if (or (= admission "running") (= admission "draining"))
        (do (stop-response peer name receipt n message) (check-drain))
        (send-event peer "stop-result" receipt "denied"))))

(define-function handle--read-through (peer name receipt n message)
  (when (contains? read-peers peer)
    (if (= admission "running")
        (advance-read peer name n message receipt)
        (let current (first (store/query-fields store "read-position" "member" name "conversation" n))
          (send-event peer "read-position" n current receipt "maintenance")))))
```

## Route a client request

The router matches the operation symbol. Handlers turn it back into text
when sending a store command or naming an error event.

Only observations may pass the observer check. Keep that exception and
the check together before routing member requests.

```rbel code
(define-function post ((peer name desktop) line)
  (with (observer? (contains? observers peer)
         request (client/request line desktop (if observer? "observer" admission))
         op (record/get request 'operation)
         receipt (record/get request 'receipt)
         n (record/get request 'conversation))
    (if (identical? op 'govern)
        (with (plan (record/get request 'plan)
               (from to checkpoint reason) plan
               rules (if (> to 0) (worker/current-rules) 'false)
               prior (get peer move-previews)
               result (when (and (= admission "running")
                              (or (= checkpoint 0) (= prior (list peer n from to checkpoint rules))))
                        (store/query store "govern" name receipt plan n rules (rbel/integer/to-text (io "now")))))
          ; Bind confirmation to this connection and the exact policy reviewed.
          (when (> to 0)
            (set move-previews (filter move-previews (function (p) (not (= peer (first p))))))
            (when (and result (= checkpoint 0))
              (set move-previews (prepend move-previews (list peer n from to (first result) rules)))))
          (if (not result) (send-event peer "govern-error" receipt "Unavailable or stale move")
              (> checkpoint 0) (share-room peer receipt result)
              (send-event peer "govern" receipt result)))
        (identical? op 'observations)
        (if (= admission "running")
            (handle-observation peer name receipt (record/get request 'observation) n)
            (send-event peer "observation-error" receipt "maintenance"))
        (or (not op) observer?) (io "stop" peer)
        (contains? '(conversation-intent conversation-metadata) op)
        (handle--conversation-details peer name receipt n op request)
        (identical? op 'reactions) (handle--reactions peer name receipt n (record/get request 'reaction))
        (identical? op 'file)
        (io "file-response" peer receipt (record/get request 'index)
          (store/frame store "files" name (record/get request 'message) "" n))
        (identical? op 'typing) (relay-typing peer name n (record/get request 'state))
        (identical? op 'stop) (handle--stop peer name receipt n (record/get request 'message))
        (identical? op 'read-through) (handle--read-through peer name receipt n (record/get request 'message))
        (identical? op 'send)
        (post-message peer name desktop receipt n
                      (record/get request 'text) (record/get request 'files))
        (handle--management-request peer name receipt n op request))))
```

## Read the roster in RBel

The host recognizes the exact line `(list-coworkers)` without evaluating
client code. Both request formats use the same store query. For the RBel
reply, keep references and action names as text and give each field a name.

```rbel code
(define-function rbel-roster (roster)
  (prepend
    (map roster (function ((ref actions))
      (record/create 'ref ref 'actions (list-values actions))))
    'coworkers))
```

## Duplicate a coworker in RBel

The client pairs an ID with one graph operation. The host reads the
line as data and checks the fields just as it would for a request file.
If the wrapper is malformed, the host replies without an ID.

```rbel code
(define-function read--request (line)
  (let (form . extra) (bel/readall (list line))
    (when (and (not extra) (list? form) (= (length form) 3)
               (identical? (first form) 'request) (string? (second form))
               (identical? t (io "valid-request-id" (second form))))
      form)))
```

Use the same member and request ID as the JSON operation. The store
handles retries even if the client reconnects with a different format.

```rbel code
(define-function duplicate--coworker (form name key)
  (let checked (safe (graph-terminal/check--request form))
    (if (not (= admission "running")) (list "conflict" key "maintenance")
        (not (and checked (identical? (first checked) 'duplicate-coworker)))
        (list "conflict" key "invalid-coworker")
        (let fields (rest checked)
          (store/query store "duplicate-coworker" name key
                            (symbol-to-text (record/get fields 'name))
                            (symbol-to-text (record/get fields 'from)))))))
```

Echo the ID with either the new reference or the reason for a conflict.

```rbel code
(define-function reply--duplicate (line name)
  (let request (safe (read--request line))
    (if request
        (let (_ key form) request
          (let (event id result) (duplicate--coworker form name key)
            (if (= event "coworker-created")
                (list 'coworker-created (list 'id id) (list 'ref result))
                (list 'conflict (list 'id id) (list 'reason result)))))
        '(conflict (reason "invalid-request")))))
```

### Read a thread source on the authenticated connection

The generated decoder accepts only a thread number. The session supplies
the member. The caller receives one correlated reply and no history frames.

```rbel code
; Begin generated thread source
(define-function i2-source-request (input)
  (when (and input (<= (length input) 9)
             (not (identical? (first input) \0))
             (all? input (function (c) (contains? "0123456789" c))))
    (record/create 'operation "i2-threadSource" 'ref (rbel/integer/from-text input))))
; End generated thread source

; Begin generated history page
(define-function i2-page-request (input)
  (when (and (= (length input) 18)
             (all? input (function (c) (contains? "0123456789" c))))
    (with (room (rbel/integer/from-text (take input 9))
           before (rbel/integer/from-text (drop input 9)))
      (when (> room 0) (record/create 'operation "i2-historyPage" 'ref room 'before before)))))
; End generated history page

(define-function page-frame (room row)
  (let (author text quote ref source . timing) row
    (append (list "message" ref author text (or (list-values source) 'null) 'null room)
            timing)))

(define-function forget-page (peer)
  (set page-watches (filter page-watches (function (w) (not (= peer (first w)))))))

(define-function publish-page (peer name receipt request sequence watch)
  (with (started (io "now")
         room (record/get request 'ref 0)
         result (if (not request) '("invalid")
                    (not (= admission "running")) '("busy")
                    (store/query store (record/get request 'operation) name room (record/get request 'before))))
    (finish-page peer name receipt request sequence watch started result nil)))

(define-function finish-page (peer name receipt request sequence watch started result wait-ms)
  (with (room (record/get request 'ref 0)
         status (first result) start (second result) rows (third result)
         frames (when (= status "ok")
                  (or (map (list-values rows) (function (row) (page-frame room row))) 'empty-list)))
    (send-event peer (if watch "history-watch-v1" "history-page-v1")
                receipt status sequence room (or start 0) (or frames 'empty-list))
    (io "query-timing" (if watch "history-watch" "history-page") status started frames (or wait-ms 'null))
    (when watch
      (forget-page peer)
      (when (= status "ok")
        (set page-watches (prepend page-watches (list peer name receipt request (+ sequence 1))))))))

(define-function refresh-pages (room)
  ; A pending read checks the latest writer position at publication, so
  ; further invalidations can be folded into that same refresh.
  (map page-watches (function ((peer name receipt request sequence . pending))
    (when (and (not pending) (= room (record/get request 'ref)))
      (if (and (integer? page-pool) (= admission "running"))
          (submit-page peer name receipt request sequence t)
          (publish-page peer name receipt request sequence t))))))

(define-function request-page (peer name input watch)
  (with (receipt (take input 36)
         request (and resumable (not (pair? personal))
                      (= (length input) 55) (identical? (first (drop input 36)) \sp)
                      (identical? t (io "valid-request-id" receipt))
                      (safe (i2-page-request (drop input 37)))))
    (when (and watch request (not (= (record/get request 'before) 0))) (set request nil))
    (if (and request (integer? page-pool) (= admission "running"))
        (submit-page peer name receipt request 1 watch)
        (publish-page peer name receipt request 1 watch))))

; Internal IDs are independent of client receipts. Only the chat process
; owns connections. A disconnected peer can never receive a late completion.
(define-function submit-page (peer name receipt request sequence watch)
  (with (started (io "now")
         position (first (store/query store "log-position"))
         command (rbel/capability "write-call"
                   (list (record/get request 'operation) name
                         (record/get request 'ref) (record/get request 'before))))
    (set page-id (+ page-id 1)
         page-jobs (prepend page-jobs (list page-id peer name receipt request started
                                             (io "line-wait") sequence watch position)))
    (when watch
      (forget-page peer)
      (set page-watches (prepend page-watches (list peer name receipt request sequence page-id))))
    (io "write" page-pool (append (rbel/integer/to-text page-id) " "
                          (rbel/integer/to-text position) " " command))))

(define-function complete-page (id line)
  (let job (get id page-jobs)
    (when job
      (set page-jobs (filter page-jobs (function (j) (not (= id (first j))))))
      (let (key peer name receipt request started wait-ms sequence watch position) job
        (when (and (= name (second (get peer clients)))
                   (or (not watch) (= id (first (drop (get peer page-watches) 5)))))
          (let reply (when (and (not (= line "busy"))
                                (or (not watch) (= position (first (store/query store "log-position")))))
                       (rbel/capability "read-call" line))
            (finish-page peer name receipt request sequence watch started
              ; Saturation, a changed pin or pool loss requires a fresh
              ; authorized read. Desktop treats busy as a disconnect.
              (if (not (= admission "running")) '("busy")
                  (not reply) (store/query store (record/get request 'operation) name
                                (record/get request 'ref) (record/get request 'before))
                  (= (first reply) (record/get request 'operation)) (rest reply)
                  '("error")) wait-ms)))))))

(define-function send-thread-source (peer name input)
  (with (started (io "now")
         receipt (take input 36)
         request (and (<= (length input) 46)
                      (identical? (first (drop input 36)) \sp)
                      (identical? t (io "valid-request-id" receipt))
                      (safe (i2-source-request (drop input 37))))
         result (if (not request) '("invalid")
                    (not (= admission "running")) '("busy")
                    (store/query store (record/get request 'operation) name (record/get request 'ref))))
    (send-event peer "thread-source-v1" receipt (first result) (or (second result) 'null))
    (io "query-timing" "thread-source" (first result) started (second result))))
```

## Handle Desktop commands

Desktop v2 supports roster queries and live subscriptions. A new reaction
subscriber receives the visible history once. Other lines go through
the usual request checks.

```rbel code
(define-function handle--desktop-line (client line)
  (let (peer name mode) client
    (if (starts-with? line "history-page-v1 ") (request-page peer name (drop line 16) nil)
        (and (contains? arguments "--prototype-watch") (starts-with? line "history-watch-v1 "))
        (request-page peer name (drop line 17) t)
        (starts-with? line "history-unwatch-v1 ")
        (let id (drop line 19)
          (when (= id (third (get peer page-watches))) (forget-page peer)))
        (starts-with? line "thread-source-v1 ")
        (send-thread-source peer name (drop line 17))
        (= line "thread-source-fallback-v1")
        (io "query-timing" "thread-source" "fallback" (io "now") nil)
        (contains? '("list-coworkers" "(list-coworkers)") line)
        (let roster (store/query store "list-coworkers" name)
          (if (= line "(list-coworkers)")
              (io "write" peer (to-text (rbel-roster roster)))
              (send-event peer "coworkers" (or roster 'empty-list))))
        (starts-with? line "(request")
        (io "write" peer (to-text (reply--duplicate line name)))
        (and resumable (= line "subscribe-attention"))
        (when (identical? t (io "serial-attention" peer name))
          (send-rows peer (store/query store "history-attention" name)
            (function (row) (list "history-attention" row))))
        (= line "subscribe-progress") (io "subscribe" peer)
        (= line "subscribe-intents")
        (unless (get peer intent-peers)
          (set intent-peers (prepend intent-peers (list peer name)))
          (send-intents peer name))
        (= line "subscribe-observations")
        (unless (contains? observation-peers peer)
          (set observation-peers (prepend observation-peers peer)))
        (and (= line "subscribe-reactions")
             (not (get peer reaction-peers)))
        (do (set reaction-peers (prepend reaction-peers (list peer name)))
            (when (identical? t (io "serial-reactions" peer name))
              (let rooms (store/query store "reaction-history" name)
                (while rooms
                  (send-rows peer (list-values (first rooms)) (function (frame) frame))
                  (set rooms (rest rooms))))))
        (= line "subscribe-typing")
        (unless (contains? typing-peers peer) (set typing-peers (prepend typing-peers peer)))
        (and (= line "subscribe-reads")
             (not (contains? read-peers peer))) (subscribe-reads peer name)
        (and enabled (= line "subscribe-schedules")
             (not (get peer schedule-peers)))
        (do (set schedule-peers (prepend schedule-peers (list peer name)))
            (schedule-snapshot peer name))
        (and enabled (= line "subscribe-stop")
             (not (contains? stop-peers peer))) (subscribe-stop peer name)
        (post client line))))
```

## Route a line by connection

An observer can only post observations. Check that role before handling
member commands. During a restart only a probe can open a new connection.

```rbel code
(define-function handle--line (peer line)
  (let client (get peer clients)
    (if (contains? observers peer) (post (list peer "assistant" 'v2) line)
        (and client (identical? (third client) 'v2)) (handle--desktop-line client line)
        client (post client line)
        (= admission "running") (accept-peer peer line)
        (= admission "restarting")
        (let probe (io "probe" line)
          (if (string? probe) (accept-peer peer probe) (io "stop" peer)))
        (io "stop" peer))))
```

## Handle worker actions

Only the active responder can act on its turn. Return the result to
the worker before sharing a successful reaction with subscribers.

```rbel code
(define-function handle--worker-action (peer line)
  (with (actor (worker/active-responder peer (first line))
         personal? (and (= actor "assistant") (contains? arguments "--actions"))
         reply (when (and actor (= admission "running"))
                 (store/frame store "worker-action" actor (first line) line peer
                   (if personal? t 'false) (io "now") (worker/current-rules))))
    (io "action-result" peer (or reply 'null))
    (when (and (pair? reply) (= 200 (first reply)))
      (if (= "@notifications--register--watch" (third line)) (worker/registered)
          (contains? '("@scheduler--create--schedule" "@scheduler--cancel--schedule") (third line))
          (schedules-changed)
          (and (string? (third line)) (starts-with? (reverse (third line)) (reverse "--intent_bullet")))
          (share-intent (record/get (first (drop line 3)) "conversation"))
          (= "@assistant--react--message" (third line)) (share-reactions peer (first line))
          (= "@assistant--observe--resource" (third line)) (share-observations peer (first line))))))
```

## Dispatch one host event

Closing a connection removes all its subscriptions. Worker completion
can finish a drain. Lines from clients go through the connection checks
above.

```rbel code
; Only existing Desktop clients may issue a page during an opening.
; Hold writes, joins, watches and all other events until history is pinned.
(define-function during-output (event)
  (let (kind peer line . extra) (append event (list nil nil))
    (if (and (= kind "line") (identical? (third (get peer clients)) 'v2)
             (starts-with? line "history-page-v1 "))
        (do (handle--desktop-line (get peer clients) line) t)
        (and (= kind "pool-reply") (get peer page-jobs))
        (do (complete-page peer line) t)
        ; A previously pinned peer may publish its cursor and ready as
        ; soon as its replay drains. It cannot change the writer position.
        (and (= kind "history-ready") (get peer clients))
        (do (finish--desktop peer line (identical? (first extra) t)) t))))

(define-function poll-host ()
  (let event (io "event" "poll")
    (unless (= (first event) "idle") event)))

; A coalesced read can wake many peers in one turn. Keep the pin check,
; greeting and history handoff atomic for one peer, then check for incoming
; work again. Bound both retained replies and foreground turns per delivery.
(define-function next-host-event ()
  (if (not opening-replies) (io "event")
    (let event (when (> delivery-budget 0) (io "event" "poll"))
      (if (and event (not (= (first event) "idle")))
          (do (set delivery-budget (- delivery-budget 1)) event)
          (let delivery (first opening-replies)
            (set opening-replies (rest opening-replies) delivery-budget 8)
            delivery)))))

(define-function handle--event (kind peer line extra)
  (when (= kind "closed") (cancel-peer-reads peer))
  (if (= kind "closed")
      (set page-watches (filter page-watches (function (w) (not (= peer (first w)))))
           observers (filter observers (function (p) (not (= p peer))))
           typing-peers (filter typing-peers (function (p) (not (= p peer))))
           read-peers (filter read-peers (function (p) (not (= p peer))))
           observation-peers (filter observation-peers (function (p) (not (= p peer))))
           observation-watches (filter observation-watches (function (row) (not (= peer (first row)))))
           intent-peers (filter intent-peers (function (row) (not (= peer (first row)))))
           reaction-peers (filter reaction-peers (function (row) (not (= peer (first row)))))
           schedule-peers (filter schedule-peers (function (row) (not (= peer (first row)))))
           stop-peers (filter stop-peers (function (p) (not (= p peer))))
           move-previews (filter move-previews (function (p) (not (= peer (first p)))))
           clients (filter clients (function (c) (not (= peer (first c))))))
      (= kind "pool-ready") (set page-pool peer)
      (= kind "pool-reply")
      (if (not (get peer opening-jobs)) (complete-page peer line)
          (do (set opening-replies (append opening-replies (list (list "deliver" peer line))))
              (when (= (length opening-replies) 8) (set delivery-budget 0))))
      (= kind "deliver")
      (when (get peer opening-jobs) (finish-opening peer line))
      (= kind "pool-closed")
      (do (set page-pool nil opening-replies nil delivery-budget 8)
          (map opening-jobs (function (job) (finish-opening (first job) "busy")))
          (map page-jobs (function (job) (complete-page (first job) "busy"))))
      (= kind "project-post")
      (let (name n receipt text) line
        (if (= admission "running")
            (post-message peer name 'v2 receipt n text nil)
            (send-event peer "conflict" receipt "maintenance")))
      (= kind "action")
      (handle--worker-action peer line)
      (= kind "history-ready") (finish--desktop peer line (identical? (first extra) t))
      (= kind "ignored") nil
      (= kind "scheduled") (wake)
      (= kind "operator") (operator peer line)
      (= kind "discover") (worker/discover peer line (first extra) (second extra))
      (= kind "coordinate") (worker/request-work peer line (first extra) (second extra))
      (= kind "result") (do (worker/finish peer line) (worker/resume-requests peer) (check-drain))
      (= kind "progress") (worker/progress peer line (first extra))
      (= kind "exit") (error 'log-stopped)
      (handle--line peer line)))
```

## Host

Create the certificate and both invitations in a private sibling directory.
Publish the room with one rename so a failed first start leaves the room
path free for a retry. Keep an existing room and its invitations intact.

Open the latest revision and recover any unanswered request before
processing the first client event. A history page and the transition
to live delivery for that conversation share a single event. No post
can slip between them.

```rbel code
(define-function serve (bind port)
  (unless (path/exists? folder)
    (when (contains? arguments "--existing") (error 'missing-existing-room))
    (let destination folder
      (set folder (append destination ".setup-" (io "random" 8)))
      (initialize)
      (io "rename" folder destination)
      (set folder destination)))
  (io "lock" (path "host.lock"))
  (let room (or (find (reverse rooms) (function (r) (path/exists? (path (third r))))) (first rooms))
    (when (and (not enabled) (not (= room (first rooms)))) (error 'assistant-required))
    (let position (io "recovery" folder (path (third room)))
      (when (> position 0) (set admission "restarting" frozen position)))
    (io "attachment-store" (path (third room)))
    (let profile (and enabled (or (contains? arguments "--coordination")
                                  (path/exists? (path "coordination.rbel.md"))))
      (io "coordination" (if profile 1 0))
      (set personal (io "account-members")
           people (if (pair? personal) (map personal second) (fourth room))
           members (if (pair? personal) personal (map people (function (name)
             (list (record/get (read-invitation (invite name)) "token") name))))
           store (store/open (path (third room))
                   (when enabled (if profile (append "coordinate-" (first room)) (first room)))
                   (and resumable (not (pair? personal)))))))
  ; This optional invitation authorizes observations only. Never join the
  ; broadcast roster or accept chat commands on this connection.
  (when (and enabled (contains? arguments "--assistant-observer"))
    (unless (path/exists? (invite "assistant-observer")) (issue--invitation "assistant-observer"))
    (set observer-token (record/get (read-invitation (invite "assistant-observer")) "token")))
  (io "watch" store)
  (when (= admission "restarting")
    (unless (and (= frozen (first (store/query store "log-position")))
                 (= 0 (first (worker/counts))))
      (error 'unexpected-recovery-state)))
  (when (or (contains? arguments "--status") (contains? arguments "--control"))
    (io "listenStatus" folder (if (contains? arguments "--control") t 'false)))
  (say "Listening on " bind " " (io "listen" bind port (path "host.pem") (path "host.key") admission))
  (unless (= admission "restarting") (worker/check-work) (when enabled (arm)))
  (let (checkpoint receive) (turns/scheduler poll-host during-output next-host-event)
    (set yield-output checkpoint next-turn receive))
  (while t
    (let (kind peer line . extra) (append (next-turn) (list nil nil))
      (handle--event kind peer line extra))))
```

## Terminal client

Wait for admission before accepting keyboard input.

```rbel code
(define-function join-room (host port file)
  (let (peer token) (dial host port file t)
    (io "write" peer (append "terminal-rbel-v1 " token))
    (let welcome (io "event")
      (unless (= (first welcome) "line") (error 'invitation-declined))
      (say "Joined as " (second (rbel/capability "read-frame" (third welcome)))))
    (io "stdin")
    (let running t
      (while running
        (let (kind socket line . extra) (append (io "event") (list nil nil))
          (if (= kind "input")
              (when (io "trim" line)
                (if (trim--printable-text line) (io "write" peer (rbel/capability "write-rbel" line))
                    (io "warn" "Use printable text.")))
              (= kind "line")
              (let (author text quote . extra) (append (rbel/capability "read-frame" line) (list nil))
                (when quote (say "  ↳ " quote))
                (say author "> " text))
              (do (when (= kind "closed") (io "warn" "Host disconnected. Rejoin to read saved messages."))
                  (set running nil))))))))
```

## Try a reconnect and a retry

From the repository root, [build the host](README.md#start-the-host).
These tests create temporary rooms and open local connections.

```sh
deno run -A projects/teamworkloop/io.ts test_chat
deno run -A projects/teamworkloop/test_drain.ts
```

The [delivery test](test_chat.rbel.md) reconnects a reader and checks
message order. The [drain test](test_drain.ts) sends a message with
receipt `later`, drains the room and retries the same send. The reference
stays the same. A fresh send receives a maintenance response and the
frozen log position stays put.

## Join from a second terminal

After [building the host](README.md#start-the-host), run these commands
from the repository root. The host creates invitations and a message
log in a temporary directory and listens on the local machine.

```sh
room="$(mktemp -d)/room"
echo "$room/randall.invite"
deno run -A projects/teamworkloop/io.ts chat host "$room"
```

Once the host is listening, open a second terminal at the repository
root. Replace `INVITATION` with the path printed above.

```sh
deno run -A projects/teamworkloop/io.ts chat join 127.0.0.1 "INVITATION"
```

Send `hello` and wait for `randall> hello`. Press Ctrl-C in the client
and run the join command again. The saved line should appear once
before any new messages. Press Ctrl-C in both terminals when finished.

The commands share a default port. For `--port 9000`, `bel/mem` returns
the arguments starting at `--port`, so `second` reads `9000`.

```rbel code
(define-function option (flag default) (or (second (bel/mem flag arguments)) default))
(let port (option "--port" "8142")
  (if (and (= (first arguments) "host") (second arguments))
      (do (set resumable (not (contains? arguments "--no-resume-prototype"))
               folder (io "resolve" (second arguments)) enabled (contains? arguments "--assistant"))
          (worker/configure)
          (serve (option "--bind" "127.0.0.1") port))
      (and (= (first arguments) "join") (third arguments))
      (join-room (second arguments) port (third arguments))
      (error 'expected-host-or-join)))
```
