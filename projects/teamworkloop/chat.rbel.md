# Serve or join a launch conversation

When someone reconnects, which message comes after the saved history?
The host finishes sending the history and registers the connection for
live messages before it handles another send. Even a busy room preserves
that order. The TLS adapter queues incoming lines while the host works.

[Start the host or join a room](README.md) through [io.ts](io.ts).
The first time the host opens a room, it creates a certificate and
issues invitations.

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
    (array/create "openssl" "req" "-x509" "-newkey" "rsa:2048" "-nodes" "-days" "30"
         "-subj" "/CN=launch.local" "-config" (path "openssl.cnf") "-extensions" "server"
         "-keyout" (path "host.key") "-out" (path "host.pem")))))
    (error 'certificate-failed))
  (map '("randall" "dan") issue--invitation))
```

## Deliver committed messages

Terminal readers see the quoted text. Desktop receives the original
reference and a receipt only on the connection that posted the message.

```rbel code
(define-function frame (row desktop receipt)
  (let (_ author text quote ref source . timing) row
    (if desktop (array/create "message" ref author text (if (rest source) source 'null) receipt)
        (rest source) (array/create author text quote)
        (array/create author text))))
(define-function routed (row desktop receipt n)
  (append (frame row desktop receipt) (when (identical? desktop 'v2) (bel/cons n (drop row 6)))))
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
(define-function history-for (name n) (rest (store/query-fields store "history" "member" name "conversation" n)))
(define-function typing-room (row)
  (let n (second row)
    (set typing-rooms (filter typing-rooms (function (id) (not (= id n)))))
    (when (= "open" (first (drop row 5))) (set typing-rooms (bel/cons n typing-rooms)))))
(define-function relay-typing (peer name n state)
  (when (and (= admission "running") (contains? typing-peers peer) (contains? typing-rooms n))
    (map clients (function ((socket person mode))
      (when (and (not (= person name)) (contains? typing-peers socket))
        (send-line socket (array/create "typing" n name (if (= state "start") t 'false))))))))
(define-function accept-peer (peer input)
  (with (resume (and resumable (= admission "running") (starts-with? input "resume-v1 ")
                     (let login (io "resume-login" input) (when (pair? login) login)))
          line (if resume (second resume) input)
          desktop (if (starts-with? line "desktop-v2 ") 'v2 (starts-with? line "desktop-v1 "))
          token (io "trim" (if desktop (bel/cut line 12) line))
          name (second (get token members)))
    (if (and observer-token (= observer-token token) (identical? desktop 'v2))
        (do (io "authenticated" peer t)
            (send-line peer (array/create "observations-v1" "assistant"))
            (io "ready" peer)
            (set observers (bel/cons peer observers)))
        (not name) (do (io "rejected" peer) (io "stop" peer))
      (do
        (io "authenticated" peer (if (identical? desktop 'v2) t 'false))
        (if (identical? desktop 'v2)
          (with (live (= admission "running")
                 catalog (store/query store (if live "desktop-catalog" "catalog-read") name)
                 welcome (array/create "desktop-v2" name (bel/cons 'array people) (if enabled t 'false)
                              "progress" "stop" "create-channel" "read-positions" "attachments-v1"))
            (send-line peer (if live (append welcome (list (second catalog) "typing-v1")) welcome))
            (when live (set typing-rooms (map (filter (rest (third catalog))
              (function (row) (= "open" (first (drop row 5))))) (function (row) (second row)))))
            (let delta (and resume (identical? t (io "resume-plan" peer name (third resume))))
              (map (rest (if live (third catalog) catalog)) (function (row)
                (send-line peer (array/create "conversation" row 'null))
                (unless delta (io "desktop-history" store peer name (second row)))))
              (when resume (io "resume-finish" peer name)))
            (send-line peer (array/create "ready")))
          (let history (history-for name 1)
            (send-line peer (if desktop
              (array/create "desktop-v1" name (bel/cons 'array people) (if enabled t 'false) (length history))
              (array/create "joined" name)))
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
    (let row (store/query store op name receipt title n source)
      (if (rest row)
        (do (typing-room row)
            (map clients (function ((socket person mode))
              (when (identical? mode 'v2)
                (send-line socket (array/create "conversation" row (if (= socket peer) receipt 'null)))))))
        (send-line peer (array/create "conflict" receipt))))))
```

## Stop an assistant response

A subscriber first receives the stopped and pending requests.
When the store accepts a new stop, the host interrupts the worker and
tells subscribers. Repeating that stop returns the same confirmation
without interrupting the worker again.

```rbel code
(define-function subscribe-stop (peer name)
  (set stop-peers (bel/cons peer stop-peers))
  (map (rest (store/query store "stops" name)) (function ((_ n source who receipt))
    (send-line peer (array/create "stopped" n source))))
  (map (rest (store/query store "pending" name)) (function ((_ n source))
    (send-line peer (array/create "pending" n source))))
  (send-line peer (array/create "stops-ready")))

(define-function stop-response (peer name receipt n source)
  (let result (if (> source 0)
                  (store/query-fields store "stop" "member" name "conversation" n
                    "message" source "receipt" receipt)
                  (array/create "denied"))
    (if (= "stopped" (second result))
        (do (worker/interrupt n source) (publish-schedules)
            (map stop-peers (function (socket) (send-line socket (array/create "stopped" n source))))
            (send-line peer (array/create "stop-result" receipt "stopped")))
        (= "replay" (second result)) (send-line peer (array/create "stop-result" receipt "stopped"))
        (send-line peer (array/create "stop-result" receipt "denied")))))

```

## Keep a reader’s devices in sync

When someone reads through a message on one device, the host sends the
updated position to that person’s subscribed connections. A nonpositive
message number leaves the position unchanged. The receipt
goes back to the device that advanced the position.

```rbel code
(define-function subscribe-reads (peer name)
  (set read-peers (bel/cons peer read-peers))
  (map (rest (store/query store "positions" name)) (function ((_ n through))
    (send-line peer (array/create "read-position" n through)))))

(define-function advance-read (peer name n id receipt)
  (let through (second (if (> id 0)
                       (store/query-fields store "read-through" "member" name "conversation" n "message" id)
                       (store/query-fields store "read-position" "member" name "conversation" n)))
    (map clients (function ((socket member desktop))
      (when (and (= name member) (contains? read-peers socket))
        (send-line socket (array/create "read-position" n through (if (= peer socket) receipt 'null))))))))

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
      (set frozen (second (store/query store "log-position")) admission "drained"))))
(define-function check-drain ()
  (when (= admission "draining") (settle (worker/counts))))
(define-function schedule-snapshot (peer name)
  (send-line peer (array/create "schedules" (store/query store "schedules" name))))

(define-function publish-schedules ()
  (map schedule-peers (function ((peer name)) (schedule-snapshot peer name))))

(define-function schedules-changed ()
  (publish-schedules)
  (arm))

(define-function arm ()
  (io "arm" (if (and enabled (= admission "running"))
                (second (store/query store "next-time")) 'null)))

(define-function wake ()
  (when (and enabled (= admission "running"))
    (let rows (rest (store/query store "wake" (io "now")))
      (map rows (function ((_ n source deliveries))
        (map stop-peers (function (peer) (send-line peer (array/create "pending" n source))))
        (broadcast deliveries nil nil n)))
      (when rows (worker/check-work)))
    (schedules-changed)))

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

## Handle a request during maintenance

A Desktop client may have sent a message just before the drain and
missed its receipt. The host can still look up the original send.
A matching retry returns the saved reference. A new message must wait
until the host resumes.

```rbel code
(define-function post ((peer name desktop) line)
  (with (request (if (identical? desktop 'v2) (io "request" line (if (contains? observers peer) "observer" admission)) desktop (safe (decode line)) (array/create (io "random" 16) (io "terminalText" line)))
          receipt (when (and (pair? request) (identical? 'array (first request)) (or (= 3 (length request)) (identical? desktop 'v2)))
                    (second request))
          text (when receipt (third request))
          n (if (and receipt (identical? desktop 'v2)) (fourth request) 1))
    (if (and receipt (identical? desktop 'v2) (= 6 (length request))
             (= "observations" (first (drop request 4))))
        (send-line peer (if (= admission "running")
          (store/query store "observations" name receipt (first (drop request 5)) n)
          (array/create "observation-error" receipt "maintenance")))
        (contains? observers peer) (io "stop" peer)
        (and receipt (identical? desktop 'v2) (= 7 (length request)))
        (io "file-response" peer receipt (first (drop request 6))
          (store/query store "files" name (first (drop request 5)) "" n))
        (and receipt (identical? desktop 'v2) (= 6 (length request)))
        (let op (first (drop request 4))
          (if (contains? '("schedule" "get-schedule" "cancel-schedule") op)
              (if (and enabled (= admission "running") (or (not (= op "schedule")) (trim--printable-text text)))
                  (do (send-line peer (store/query store op name receipt text n
                                         (first (drop request 5)) (io "now")))
                      (unless (= op "get-schedule") (schedules-changed)))
                  (send-line peer (array/create "conflict" receipt)))
              (contains? '("duplicate-coworker" "edit-coworker" "invite-coworker") op)
              (let source (first (drop request 5))
                (send-line peer
                  (if (not (= admission "running")) (array/create "conflict" receipt "maintenance")
                      (identical? source 'null) (array/create "conflict" receipt "invalid-coworker")
                      (store/query store op name receipt text source))))
              (= op "typing") (relay-typing peer name n text)
              (= op "stop")
              (when (contains? stop-peers peer)
                (if (not (or (= admission "running") (= admission "draining")))
                    (send-line peer (array/create "stop-result" receipt "denied"))
                    (do (stop-response peer name receipt n (first (drop request 5))) (check-drain))))
              (= op "read-through")
              (when (contains? read-peers peer)
                (if (= admission "running") (advance-read peer name n (first (drop request 5)) receipt)
                    (let current (second (store/query-fields store "read-position" "member" name "conversation" n))
                      (send-line peer (array/create "read-position" n current receipt "maintenance")))))
              (= admission "running") (change-room peer name request)
              (send-line peer (array/create "conflict" receipt "maintenance"))))
        (and (not desktop) (not (= admission "running"))) (io "stop" peer)
        (and (string? receipt) receipt (identical? t (io "limit" receipt 64))
             (identical? t (io "printable" receipt)) (trim--printable-text text))
      (with (trimmed (io "trim" text)
              mention (when enabled (io "mention" trimmed))
              addressed (and mention (not (= mention "")))
              key (if desktop (text/join "desktop:" receipt) receipt)
              files (if (= 5 (length request)) (first (drop request 4)) (array/create))
              response (if (= admission "running")
                          (store/query store (if addressed "ask" "send") name key text n (io "now") files (or mention ""))
                          (store/query store "lookup-send" name key text n 0 files))
              ask (= (second response) "queued")
              result (if ask (third response) response))
        (if (= (second result) "replay") (send-line peer (array/create "replay" receipt (third result)))
            (= (second result) "maintenance") (send-line peer (array/create "conflict" receipt "maintenance"))
            (= (second result) "conflict") (send-line peer (array/create "conflict" receipt))
            (do
              ; Mark new work before delivery so a view attaching on the
              ; message can take the same pending snapshot as a reconnect.
              (when ask
                (let (_ author body quote ref source . timing) (third (second result))
                  (worker/accepted n (fourth ref))
                  (map stop-peers (function (socket)
                    (send-line socket (array/create "pending" n (fourth ref)))))))
              (broadcast result peer receipt n)
              (when enabled (worker/posted n ask)))))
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
    (if (not (= admission "running")) (array/create "conflict" key "maintenance")
        (not (and checked (identical? (first checked) 'duplicate-coworker)))
        (array/create "conflict" key "invalid-coworker")
        (let fields (rest checked)
          (store/query store "duplicate-coworker" name key
                            (symbol-to-text (record/get fields 'name))
                            (symbol-to-text (record/get fields 'from)))))))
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

## Host

Open the latest revision and recover any unanswered request before
processing the first client event.

```rbel code
(define-function serve (bind port)
  (unless (path/exists? folder) (initialize))
  (io "lock" (path "host.lock"))
  (let room (or (find (reverse rooms) (function (r) (path/exists? (path (third r))))) (first rooms))
    (when (and (not enabled) (not (= room (first rooms)))) (error 'assistant-required))
    (let position (io "recovery" folder (path (third room)))
      (when (> position 0) (set admission "restarting" frozen position)))
    (io "attachment-store" (path (third room)))
    (set people (fourth room)
         members (map people (function (name)
           (list (record/get (read-invitation (invite name)) "token") name)))
         store (store/open (path (third room)) (when enabled (first room)))))
  ; This optional invitation authorizes observations only. Never join the
  ; broadcast roster or accept chat commands on this connection.
  (when (and enabled (contains? arguments "--assistant-observer"))
    (unless (path/exists? (invite "assistant-observer")) (issue--invitation "assistant-observer"))
    (set observer-token (record/get (read-invitation (invite "assistant-observer")) "token")))
  (io "watch" store)
  (when (= admission "restarting")
    (unless (and (= frozen (second (store/query store "log-position")))
                 (= 0 (second (worker/counts))))
      (error 'unexpected-recovery-state)))
  (when (or (contains? arguments "--status") (contains? arguments "--control"))
    (io "listenStatus" folder (if (contains? arguments "--control") t 'false)))
  (say "Listening on " bind " " (io "listen" bind port (path "host.pem") (path "host.key") admission))
  (unless (= admission "restarting") (worker/check-work) (when enabled (arm)))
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
                (store/query store "worker-action" "assistant" (second line) line peer)
                (array/create 403 "denied")))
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
                (let roster (store/query store "list-coworkers" (second client))
                  (if (= line "(list-coworkers)")
                      (io "write" peer (to-text (rbel-roster roster)))
                      (send-line peer (array/create "coworkers" roster))))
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
                (if (trim--printable-text line) (io "write" peer (rbel/capability "write-rbel" line))
                    (io "warn" "Use printable text.")))
              (= kind "line")
              (let (_ author text quote . extra) (append (rbel/capability "read-rbel" line) (list nil))
                (when quote (say "  ↳ " quote))
                (say author "> " text))
              (do (when (= kind "closed") (io "warn" "Host disconnected. Rejoin to read saved messages."))
                  (set running nil))))))))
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
