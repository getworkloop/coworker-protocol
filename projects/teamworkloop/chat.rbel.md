# TeamWorkloop chat

The host keeps a shared conversation open as people leave and rejoin.
When a new message arrives during reconnect, preserving message order
takes priority over delivering it immediately. The host finishes sending
history and registers the connection for live messages before handling
the next send. The TLS adapter queues incoming lines meanwhile.

[Start a host or join a room](README.md#start-the-host) through [io.ts](io.ts).
Use a fresh directory for a new room. The first start writes a private
key, a certificate and invitations there. Keep each invitation private.

## Open a room

The host tracks connected clients and their subscriptions in memory.
In RBel the operation comes first. For example, `(io "mkdir" folder)`
asks the adapter to create the room directory.

```rbel code
(namespace nil)
(require "~@/projects/teamworkloop/common.rbel.md")
(require "~@/areas/cwr/adapters/graph-terminal.rbel.md")
(require "~@/projects/teamworkloop/worker.rbel.md")
(set nl (list \lf) clients nil observers nil observer-token nil typing-peers nil typing-rooms nil read-peers nil stop-peers nil schedule-peers nil)
(define-function initialize ()
  (io "mkdir" folder)
  (io "create" (path "openssl.cnf")
    (append "[req]" nl "distinguished_name=dn" nl "[dn]" nl "[server]" nl
            "subjectAltName=DNS:launch.local" nl))
  (unless (= 0 (second (io "run"
    (arr "openssl" "req" "-x509" "-newkey" "rsa:2048" "-nodes" "-days" "30"
         "-subj" "/CN=launch.local" "-config" (path "openssl.cnf") "-extensions" "server"
         "-keyout" (path "host.key") "-out" (path "host.pem")))))
    (error 'certificate-failed))
  (map '("randall" "dan") issue))
```

## Deliver committed messages

Terminal readers see the quoted text. Desktop receives the original
reference and a receipt only on the connection that posted the message.

```rbel code
(define-function frame (row desktop receipt)
  (let (_ author text quote ref source . timing) row
    (if desktop (arr "message" ref author text (if (rest source) source 'null) receipt)
        (rest source) (arr author text quote)
        (arr author text))))
```

Desktop v2 also needs the conversation number and timing fields.
For example, the first six fields describe the message itself. The
remaining fields travel after the conversation number.

```rbel code
(define-function routed (row desktop receipt n)
  (append (frame row desktop receipt) (when (identical? desktop 'v2) (prepend (drop row 6) n))))
```

```rbel example=route-message-timing
(let row '(array "dan" "hello" "" (array "room" "message" 9) (array) 1000)
  (prepend (drop row 6) 2))
=> (2 1000)
```

Each connection gets the delivery prepared for its member. Only the
sending connection gets the receipt. Older clients see room 1 alone.

```rbel code
(define-function broadcast (deliveries sender receipt n)
  (map clients
    (function ((peer person desktop))
      (let delivery (find (rest deliveries) (function (item) (= person (second item))))
        (when (and delivery (or (= n 1) (identical? desktop 'v2)))
          (send-line peer (routed (third delivery) desktop (if (= peer sender) receipt 'null) n))))))
  ; Advance live cursors only after sending the corresponding message.
  (when resumable (io "resume-post" deliveries n)))
```

## Catch up before joining the live conversation

The host checks the invitation before asking the store for history.
Terminal and Desktop v1 clients receive the first conversation.
Desktop v2 receives each conversation in the member’s catalog, followed
by its messages. The store checks access to messages and quoted sources.
The adapter batches the authorized rows for delivery.

All channels and branches share the same human participants. Typing
updates follow the live catalog as conversations open and close.

The [delivery test](test_chat.rbel.md#replay-a-batch-and-one-more-message)
checks that a returning client sees the same messages in the same order.

```rbel code
(define-function history-for (name n) (rest (query store (arr "history" name "" "" n))))
(define-function typing-room (row)
  (let n (second row)
    (set typing-rooms (filter typing-rooms (function (id) (not (= id n)))))
    (when (= "open" (first (drop row 5))) (set typing-rooms (bel/cons n typing-rooms)))))
(define-function relay-typing (peer name n state)
  (when (and (= admission "running") (contains? typing-peers peer) (contains? typing-rooms n))
    (map clients (function ((socket person mode))
      (when (and (not (= person name)) (contains? typing-peers socket))
        (send-line socket (arr "typing" n name (if (= state "start") t 'false))))))))
```

A returning Desktop v2 client can supply a saved cursor. If the adapter
accepts it, send the missing messages. Otherwise send the full history.
In both cases queue the ready signal before adding the client to `clients`.

```rbel code
(define-function accept-peer (peer input)
  (with (resume (and resumable (= admission "running") (starts-with? input "resume-v1 ")
                     (let login (io "resume-login" input) (when (pair? login) login)))
          line (if resume (second resume) input)
          desktop (if (starts-with? line "desktop-v2 ") 'v2 (starts-with? line "desktop-v1 "))
          token (io "trim" (if desktop (bel/cut line 12) line))
          name (second (get token members)))
    (if (and observer-token (= observer-token token) (identical? desktop 'v2))
        (do (io "authenticated" peer t)
            (send-line peer (arr "observations-v1" "assistant"))
            (io "ready" peer)
            (set observers (bel/cons peer observers)))
        (not name) (do (io "rejected" peer) (io "stop" peer))
      (do
        (io "authenticated" peer (if (identical? desktop 'v2) t 'false))
        (if (identical? desktop 'v2)
          (with (live (= admission "running")
                 catalog (query store (arr (if live "desktop-catalog" "catalog-read") name))
                 welcome (arr "desktop-v2" name (bel/cons 'array people) (if enabled t 'false)
                              "progress" "stop" "create-channel" "read-positions" "attachments-v1"))
            (send-line peer (if live (append welcome (list (second catalog) "typing-v1")) welcome))
            (when live (set typing-rooms (map (filter (rest (third catalog))
              (function (row) (= "open" (first (drop row 5))))) (function (row) (second row)))))
            (let delta (and resume (identical? t (io "resume-plan" peer name (third resume))))
              (map (rest (if live (third catalog) catalog)) (function (row)
                (send-line peer (arr "conversation" row 'null))
                (unless delta (io "desktop-history" store peer name (second row)))))
              (when resume (io "resume-finish" peer name)))
            (send-line peer (arr "ready")))
          (let history (history-for name 1)
            (send-line peer (if desktop
              (arr "desktop-v1" name (bel/cons 'array people) (if enabled t 'false) (length history))
              (arr "joined" name)))
            (map history (function (row) (send-line peer (frame row desktop 'null))))))
        (io "ready" peer)
        (set clients (bel/cons (list peer name desktop) clients))))))
```

## Share a conversation change

Desktop v2 clients receive the updated conversation. Only the client
that requested the change gets its receipt or learns of a conflict.

```rbel code
(define-function change-room (peer name request)
  (let (_ receipt title n op source) request
    (let row (query store (arr op name receipt title n source))
      (if (rest row)
        (do (typing-room row)
            (map clients (function ((socket person mode))
              (when (identical? mode 'v2)
                (send-line socket (arr "conversation" row (if (= socket peer) receipt 'null)))))))
        (send-line peer (arr "conflict" receipt))))))
```

## Stop an assistant response

A subscriber first receives the stopped and pending requests.
When the store accepts a new stop, the host interrupts the worker and
tells subscribers. Repeating that stop returns the same confirmation
without interrupting the worker again.

```rbel code
(define-function subscribe-stop (peer name)
  (set stop-peers (bel/cons peer stop-peers))
  (map (rest (query store (arr "stops" name))) (function ((_ n source who receipt))
    (send-line peer (arr "stopped" n source))))
  (map (rest (query store (arr "pending" name))) (function ((_ n source))
    (send-line peer (arr "pending" n source))))
  (send-line peer (arr "stops-ready")))

(define-function stop-response (peer name receipt n source)
  (let result (query store (arr "stop" name source receipt n))
    (if (= "stopped" (second result))
        (do (worker/interrupt n source) (publish-schedules)
            (map stop-peers (function (socket) (send-line socket (arr "stopped" n source))))
            (send-line peer (arr "stop-result" receipt "stopped")))
        (= "replay" (second result)) (send-line peer (arr "stop-result" receipt "stopped"))
        (send-line peer (arr "stop-result" receipt "denied")))))

```

## Keep a reader’s devices in sync

When someone reads through a message on one device, the host sends the
updated position to that person’s subscribed connections. The receipt
goes back to the device that advanced the position.

```rbel code
(define-function subscribe-reads (peer name)
  (set read-peers (bel/cons peer read-peers))
  (map (rest (query store (arr "positions" name))) (function ((_ n through))
    (send-line peer (arr "read-position" n through)))))

(define-function advance-read (peer name n id receipt)
  (let through (second (query store (arr "read-through" name id "" n)))
    (map clients (function ((socket member desktop))
      (when (and (= name member) (contains? read-peers socket))
        (send-line socket (arr "read-position" n through (if (= peer socket) receipt 'null))))))))

```

## Finish pending work before a restart

A drain gives workers time to finish. Once jobs, occupied slots and
waiting work reach zero, the host records the log position that the
operator can use for the switch.

```rbel code
; The single host loop waits for every store acknowledgement. Once all
; workers return, sync the committed log before declaring a frozen position.
(set admission "running" frozen 'null)
(define-function settle (counts)
  (let (_ jobs slots mentions interrupted waiting) counts
    (when (and (= admission "draining") (= jobs 0) (= slots 0) (= waiting 0))
      (set frozen (second (query store '(array "log-position"))) admission "drained"))))
(define-function check-drain ()
  (when (= admission "draining") (settle (worker/counts))))
```

## Wake scheduled work

The store chooses the next wake time. Disarm the timer while the host
drains so a new scheduled job cannot extend the drain. Subscribers see
their own schedules after a change.

```rbel code
(define-function schedule-snapshot (peer name)
  (send-line peer (arr "schedules" (query store (arr "schedules" name)))))

(define-function publish-schedules ()
  (map schedule-peers (function ((peer name)) (schedule-snapshot peer name))))

(define-function arm ()
  (io "arm" (if (and enabled (= admission "running"))
                (second (query store '(array "next-time"))) 'null)))

(define-function schedules-changed ()
  (publish-schedules)
  (arm))
```

When the timer fires, announce each pending request before broadcasting
its message. Then check for work and ask the store for the next wake time.

```rbel code
(define-function wake ()
  (when (and enabled (= admission "running"))
    (let rows (rest (query store (arr "wake" (io "now"))))
      (map rows (function ((_ n source deliveries))
        (map stop-peers (function (peer) (send-line peer (arr "pending" n source))))
        (broadcast deliveries nil nil n)))
      (when rows (worker/check-work)))
    (schedules-changed)))
```

## Apply an operator command

Draining stops new work. Resuming reopens the room unless a switch has
sealed it. Update the timer after the transition, then report the state
and the frozen log position to the operator.

```rbel code
(define-function operator (id action)
  (if (and (= action "drain") (= admission "running")) (set admission "draining")
      (and (= action "resume") (not (= admission "restarting"))) (set admission "running" frozen 'null))
  (let counts (worker/counts)
    (when (= action "drain") (settle counts))
    (when (= action "switch")
      (let decision (io "transition" id admission frozen counts)
        (if (= decision "seal") (set admission "restarting")
            (= decision "open") (set admission "running" frozen 'null))))
    (when (contains? '("resume" "switch" "drain") action) (arm))
    (io "status" id admission counts frozen)))
```

## Send a message or recover its receipt

A Desktop client can lose its connection after the store saves a message
but before the receipt arrives. During maintenance, look up the same key,
text, conversation and attachments without writing another message.
A matching retry gets the original reference. A new send must wait.

While the room is running, an addressed message also queues assistant
work. Announce that work before broadcasting the message so a subscriber
joining at that point sees the same pending request as a returning client.

```rbel code
(def send--message (peer name desktop receipt text n files)
  (with (trimmed (io "trim" text)
          mention (when enabled (io "mention" trimmed))
          addressed (and mention (not (= mention "")))
          key (if desktop (cat "desktop:" receipt) receipt)
          response (if (= admission "running")
                      (query store (arr (if addressed "ask" "send") name key text n (io "now") files (or mention "")))
                      (query store (arr "lookup-send" name key text n 0 files)))
          ask (= (second response) "queued")
          result (if ask (third response) response))
    (if (= (second result) "replay") (send-line peer (arr "replay" receipt (third result)))
        (= (second result) "maintenance") (send-line peer (arr "conflict" receipt "maintenance"))
        (= (second result) "conflict") (send-line peer (arr "conflict" receipt))
        (do
          (when ask
            (let (_ author body quote ref source . timing) (third (second result))
              (worker/accepted n (fourth ref))
              (map stop-peers (function (socket)
                (send-line socket (arr "pending" n (fourth ref)))))))
          (broadcast result peer receipt n)
          (when enabled (worker/posted n ask))))))
```

## Handle Desktop operations

The [adapter](io.ts) checks the wire format. A Desktop operation reaches
the host as a list beginning with the symbol `array`. Bind the fields by
name so each handler can use the last value in context. For a read
update, that value is the message the reader reached.

```rbel example=read-through-request
(let (_ receipt text room operation source) '(array "r1" "read" 2 "read-through" 9)
  (list operation room source))
=> ("read-through" 2 9)
```

Schedule changes require a running assistant. Reading a schedule leaves
the timer alone. A coworker change needs a source and a running room.

```rbel code
(def handle--schedule (peer name receipt text n op source)
  (if (and enabled (= admission "running") (or (not (= op "schedule")) (valid-text text)))
      (do (send-line peer (query store (arr op name receipt text n
                             source (io "now"))))
          (unless (= op "get-schedule") (schedules-changed)))
      (send-line peer (arr "conflict" receipt))))

(def change--coworker (peer name receipt text op source)
  (send-line peer
    (if (not (= admission "running")) (arr "conflict" receipt "maintenance")
        (identical? source 'null) (arr "conflict" receipt "invalid-coworker")
        (query store (arr op name receipt text source)))))
```

A stop can still interrupt a worker during a drain. Check whether the
last worker has finished. Read positions stay fixed during maintenance,
so return the saved position to the reader.

```rbel code
(def handle--stop (peer name receipt n source)
  (when (contains? stop-peers peer)
    (if (not (or (= admission "running") (= admission "draining")))
        (send-line peer (arr "stop-result" receipt "denied"))
        (do (stop-response peer name receipt n source) (check-drain)))))

(def handle--read (peer name receipt n source)
  (when (contains? read-peers peer)
    (if (= admission "running") (advance-read peer name n source receipt)
        (let current (second (query store (arr "read-position" name "" "" n)))
          (send-line peer (arr "read-position" n current receipt "maintenance"))))))
```

Typing updates are transient. The remaining operations change the
conversation catalog, which stays fixed during maintenance.

```rbel code
(def handle--operation (peer name request)
  (let (_ receipt text n op source) request
    (if (contains? '("schedule" "get-schedule" "cancel-schedule") op)
        (handle--schedule peer name receipt text n op source)
        (contains? '("duplicate-coworker" "edit-coworker" "invite-coworker") op)
        (change--coworker peer name receipt text op source)
        (= op "typing") (relay-typing peer name n text)
        (= op "stop") (handle--stop peer name receipt n source)
        (= op "read-through") (handle--read peer name receipt n source)
        (= admission "running") (change-room peer name request)
        (send-line peer (arr "conflict" receipt "maintenance")))))
```

## Route an incoming line

Only observation requests can pass the observer check. Desktop v2 file
requests carry one extra field for the attachment index. Other Desktop
operations carry six fields including the array tag. A message can have
an attachment list. Terminal and Desktop v1 messages use room 1.

```rbel code
(define-function post ((peer name desktop) line)
  (with (v2 (identical? desktop 'v2)
          request (if v2 (io "request" line (if (contains? observers peer) "observer" admission))
                      desktop (safe (decode line))
                      (arr (io "random" 16) (io "terminalText" line)))
          receipt (when (and (pair? request) (identical? 'array (first request)) (or (= 3 (length request)) v2))
                    (second request))
          text (when receipt (third request))
          n (if (and receipt v2) (fourth request) 1)
          operation? (and receipt v2 (= 6 (length request))))
    (if (and operation? (= "observations" (first (drop request 4))))
        (send-line peer (if (= admission "running")
          (query store (arr "observations" name receipt (first (drop request 5)) n))
          (arr "observation-error" receipt "maintenance")))
        (contains? observers peer) (io "stop" peer)
        (and receipt v2 (= 7 (length request)))
        (let (_ key label room op message index) request
          (io "file-response" peer key index
            (query store (arr "files" name message "" room))))
        operation? (handle--operation peer name request)
        (and (not desktop) (not (= admission "running"))) (io "stop" peer)
        (and (string? receipt) receipt (identical? t (io "limit" receipt 64))
             (identical? t (io "printable" receipt)) (valid-text text))
        (send--message peer name desktop receipt text n
          (if (= 5 (length request)) (first (drop request 4)) (arr)))
      (io "stop" peer))))
```

## Read the roster in RBel

The host recognizes the exact line `(list-coworkers)` without evaluating
client code. Both request formats use the same store query. For the RBel
reply, keep references and action names as text and give each field a name.

```rbel code
(def rbel-roster (roster)
  (prepend
    (map (rest roster) (fn (member)
      (record/create 'ref (record/get (rest member) "ref")
                     'actions (rest (record/get (rest member) "actions")))))
    'coworkers))
```

## Duplicate a coworker in RBel

The client pairs an ID with one graph operation. The host reads the
line as data and checks the fields just as it would for a request file.
If the wrapper is malformed, the host replies without an ID.

```rbel code
(def read--request (line)
  (let (form . extra) (bel/readall (list line))
    (when (and (not extra) (list? form) (= (length form) 3)
               (identical? (first form) 'request) (string? (second form))
               (identical? t (io "valid-request-id" (second form))))
      form)))
```

Use the same member and request ID as the JSON operation. The store
handles retries even if the client reconnects with a different format.

```rbel code
(def duplicate--coworker (form name key)
  (let checked (safe (graph-terminal/check--request form))
    (if (not (= admission "running")) (arr "conflict" key "maintenance")
        (not (and checked (identical? (first checked) 'duplicate-coworker)))
        (arr "conflict" key "invalid-coworker")
        (let fields (rest checked)
          (query store (arr "duplicate-coworker" name key
                            (symbol-to-text (record/get fields 'name))
                            (symbol-to-text (record/get fields 'from))))))))
```

Echo the ID with either the new reference or the reason for a conflict.

```rbel code
(def reply--duplicate (line name)
  (let request (safe (read--request line))
    (if request
        (let (_ key form) request
          (let (_ event id result) (duplicate--coworker form name key)
            (if (= event "coworker-created")
                (list 'coworker-created (list 'id id) (list 'ref (field result "ref")))
                (list 'conflict (list 'id id) (list 'reason result)))))
        '(conflict (reason "invalid-request")))))
```

## Process host events

The host handles one event at a time. A disconnect removes the peer
from every subscription. Worker results and operator commands can
advance a drain. For a client line, check subscriptions and roster
requests before passing ordinary messages to `post`. A new connection
must join through `accept-peer`.

```rbel code
(def handle--events ()
  (while t
    (let (_ kind peer line . extra) (append (io "event") (list nil nil))
      (if (= kind "closed")
          (set observers (filter observers (function (p) (not (= p peer))))
               typing-peers (filter typing-peers (function (p) (not (= p peer))))
               read-peers (filter read-peers (function (p) (not (= p peer))))
               schedule-peers (filter schedule-peers (function (row) (not (= peer (first row)))))
               stop-peers (filter stop-peers (function (p) (not (= p peer))))
               clients (filter clients (function (c) (not (= peer (first c))))))
          (= kind "action")
          (io "action-result" peer
            (if (and (= admission "running") (contains? arguments "--actions")
                     (worker/active-source peer (second line)))
                (query store (arr "worker-action" "assistant" (second line) line peer))
                (arr 403 "denied")))
          (= kind "ignored") nil
          (= kind "scheduled") (wake)
          (= kind "operator") (operator peer line)
          (= kind "discover") (worker/discover peer line (first extra) (second extra))
          (= kind "result") (do (worker/finish peer line) (check-drain))
          (= kind "progress") (worker/progress peer line (first extra))
          (= kind "exit") (error 'log-stopped)
          (let client (get peer clients)
            (if (contains? observers peer) (post (list peer "assistant" 'v2) line)
                (and client (identical? (third client) 'v2)
                     (contains? '("list-coworkers" "(list-coworkers)") line))
                (let roster (query store (arr "list-coworkers" (second client)))
                  (if (= line "(list-coworkers)")
                      (io "write" peer (to-text (rbel-roster roster)))
                      (send-line peer (arr "coworkers" roster))))
                (and client (identical? (third client) 'v2) (starts-with? line "(request"))
                (io "write" peer (to-text (reply--duplicate line (second client))))
                (and client (identical? (third client) 'v2) (= line "subscribe-progress")) (io "subscribe" peer)
                (and client (identical? (third client) 'v2) (= line "subscribe-typing"))
                (unless (contains? typing-peers peer) (set typing-peers (bel/cons peer typing-peers)))
                (and client (identical? (third client) 'v2) (= line "subscribe-reads")
                     (not (contains? read-peers peer))) (subscribe-reads peer (second client))
                (and enabled client (identical? (third client) 'v2) (= line "subscribe-schedules")
                     (not (get peer schedule-peers)))
                (do (set schedule-peers (bel/cons (list peer (second client)) schedule-peers))
                    (schedule-snapshot peer (second client)))
                (and enabled client (identical? (third client) 'v2) (= line "subscribe-stop")
                     (not (contains? stop-peers peer))) (subscribe-stop peer (second client))
                client (post client line)
                (= admission "running") (accept-peer peer line)
                (= admission "restarting")
                (let probe (io "probe" line)
                  (if (string? probe) (accept-peer peer probe) (io "stop" peer)))
                (io "stop" peer)))))))
```

## Start the listener

Open the latest room revision and recover unanswered requests before
processing the first client event. A sealed room must match its saved
log position and have no active jobs before it can accept a probe.

```rbel code
(define-function serve (bind port)
  (unless (exists folder) (initialize))
  (io "lock" (path "host.lock"))
  (let room (or (find (reverse rooms) (function (r) (exists (path (third r))))) (first rooms))
    (when (and (not enabled) (not (= room (first rooms)))) (error 'assistant-required))
    (let position (io "recovery" folder (path (third room)))
      (when (> position 0) (set admission "restarting" frozen position)))
    (io "attachment-store" (path (third room)))
    (set people (fourth room)
         members (map people (function (name)
           (list (record/get (read-invitation (invite name)) "token") name)))
         store (open-log (path (third room)) (when enabled (first room)))))
  ; This optional invitation authorizes observations only. Never join the
  ; broadcast roster or accept chat commands on this connection.
  (when (and enabled (contains? arguments "--assistant-observer"))
    (unless (exists (invite "assistant-observer")) (issue "assistant-observer"))
    (set observer-token (record/get (read-invitation (invite "assistant-observer")) "token")))
  (io "watch" store)
  (when (= admission "restarting")
    (unless (and (= frozen (second (query store '(array "log-position"))))
                 (= 0 (second (worker/counts))))
      (error 'unexpected-recovery-state)))
  (when (or (contains? arguments "--status") (contains? arguments "--control"))
    (io "listenStatus" folder (if (contains? arguments "--control") t 'false)))
  (say "Listening on " bind " " (io "listen" bind port (path "host.pem") (path "host.key") admission))
  (unless (= admission "restarting") (worker/check-work) (when enabled (arm)))
  (handle--events))
```

## Terminal client

Wait for admission before accepting keyboard input.

```rbel code
(define-function join-room (host port file)
  (let (peer token) (dial host port file t)
    (io "write" peer (append "terminal-rbel-v1 " token))
    (let welcome (io "event")
      (unless (= (second welcome) "line") (error 'invitation-declined))
      (say "Joined as " (third (rbel/capability "read-rbel" (fourth welcome)))))
    (io "stdin")
    (let running t
      (while running
        (let (_ kind socket line . extra) (append (io "event") (list nil nil))
          (if (= kind "input")
              (when (io "trim" line)
                (if (valid-text line) (io "write" peer (rbel/capability "write-rbel" line))
                    (io "warn" "Use printable text.")))
              (= kind "line")
              (let (_ author text quote . extra) (append (rbel/capability "read-rbel" line) (list nil))
                (when quote (say "  ↳ " quote))
                (say author "> " text))
              (do (when (= kind "closed") (io "warn" "Host disconnected. Rejoin to read saved messages."))
                  (set running nil))))))))
```

## Start the host or join it

The first argument selects the role. The host needs a directory. A
terminal needs a host address and its own invitation file. Both use
port 8142 unless the caller supplies `--port`.

```rbel code
(define-function option (flag default) (or (second (bel/mem flag arguments)) default))
(let port (option "--port" "8142")
  (if (and (= (first arguments) "host") (second arguments))
      (do (set resumable (contains? arguments "--resume-prototype")
               folder (io "resolve" (second arguments)) enabled (contains? arguments "--assistant"))
          (worker/configure-timing)
          (serve (option "--bind" "127.0.0.1") port))
      (and (= (first arguments) "join") (third arguments))
      (join-room (second arguments) port (third arguments))
      (error 'expected-host-or-join)))
```

## Check the two examples

The test runner expects a document containing only examples. In the
development shell at the repository root, copy the two example blocks
into a temporary directory so the check runs without opening a room.

```sh
(
  set -e
  examples=$(mktemp -d ./chat-examples.XXXXXX)
  trap 'rm -f "$examples/test-chat.rbel.md" && rmdir "$examples"' EXIT
  sed -n '/^```rbel example=/,/^```$/p' projects/teamworkloop/chat.rbel.md > "$examples/test-chat.rbel.md"
  coworkers/bin/rbel test --dir "$examples"
)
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
