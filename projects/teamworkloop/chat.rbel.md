# Serve or join a launch conversation

Run through io.ts as described in README.md. The host creates a private
room, holds its lock and drives the CWR log subprocess. Only this event
loop changes the client list. Reading history and registering a listener
therefore happen before the next send. The adapter handles TLS and queues
lines while RBel handles a single event.

```rbel code
(namespace nil)
(require "~@/projects/teamworkloop/common.rbel.md")
(require "~@/projects/teamworkloop/worker.rbel.md")
(set nl (list \lf) clients nil reaction-peers nil read-peers nil stop-peers nil)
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
(define-function routed (row desktop receipt n)
  (append (frame row desktop receipt) (when (identical? desktop 'v2) (list n (first (drop row 6))))))
(define-function broadcast (deliveries sender receipt n)
  (map clients
    (function ((peer person desktop))
      (let delivery (find (rest deliveries) (function (item) (= person (second item))))
        (when (and delivery (or (= n 1) (identical? desktop 'v2)))
          (send-line peer (routed (third delivery) desktop (if (= peer sender) receipt 'null) n)))))))
(define-function history-for (name n) (rest (query store (arr "history" name "" "" n))))
(define-function accept-peer (peer line)
  (with (desktop (if (starts-with? line "desktop-v2 ") 'v2 (starts-with? line "desktop-v1 "))
          token (io "trim" (if desktop (bel/cut line 12) line))
          name (second (get token members)))
    (if (not name) (do (io "rejected" peer) (io "stop" peer))
      (do
        (io "authenticated" peer)
        (if (identical? desktop 'v2)
          (do
            (send-line peer (arr "desktop-v2" name (bel/cons 'array people) (if enabled t 'false) "progress" "stop" "create-channel" "read-positions" "reactions"))
            (map (rest (query store (arr "catalog"))) (function (row)
              (send-line peer (arr "conversation" row 'null))
              (map (history-for name (second row))
                (function (msg) (send-line peer (routed msg desktop 'null (second row)))))))
            (send-line peer (arr "ready")))
          (let history (history-for name 1)
            (send-line peer (if desktop
              (arr "desktop-v1" name (bel/cons 'array people) (if enabled t 'false) (length history))
              (arr "joined" name)))
            (map history (function (row) (send-line peer (frame row desktop 'null))))))
        (io "ready" peer)
        (set clients (bel/cons (list peer name desktop) clients))))))
(define-function change-room (peer name request)
  (let (_ receipt title n op source) request
    (let row (query store (arr op name receipt title n source))
      (if (rest row)
        (map clients (function ((socket person mode))
          (when (identical? mode 'v2)
            (send-line socket (arr "conversation" row (if (= socket peer) receipt 'null))))))
        (send-line peer (arr "conflict" receipt))))))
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
        (do (worker/interrupt n source)
            (map stop-peers (function (socket) (send-line socket (arr "stopped" n source))))
            (send-line peer (arr "stop-result" receipt "stopped")))
        (= "replay" (second result)) (send-line peer (arr "stop-result" receipt "stopped"))
        (send-line peer (arr "stop-result" receipt "denied")))))

(define-function send-reactions (peer name n)
  (send-line peer (arr "reactions" n (query store (arr "reactions" name "" "" n)))))
(define-function subscribe-reactions (peer name)
  (set reaction-peers (bel/cons peer reaction-peers))
  (map (rest (query store (arr "catalog"))) (function (row)
    (send-reactions peer name (second row)))))
(define-function react (peer name n request)
  (let ok (second (query store (arr (first (drop request 4)) name (first (drop request 5)) (third request) n)))
    (when ok
      (map clients (function ((socket member desktop))
        (when (contains? reaction-peers socket) (send-reactions socket member n)))))
    (send-line peer (arr "reaction-result" (second request) (if ok t 'false)))))
(define-function subscribe-reads (peer name)
  (set read-peers (bel/cons peer read-peers))
  (map (rest (query store (arr "positions" name))) (function ((_ n through))
    (send-line peer (arr "read-position" n through)))))

(define-function advance-read (peer name n id receipt)
  (let through (second (query store (arr "read-through" name id "" n)))
    (map clients (function ((socket member desktop))
      (when (and (= name member) (contains? read-peers socket))
        (send-line socket (arr "read-position" n through (if (= peer socket) receipt 'null))))))))

(define-function post ((peer name desktop) line)
  (with (request (if (identical? desktop 'v2) (io "request" line) desktop (safe (decode line)) (arr (io "random" 16) (io "terminalText" line)))
          receipt (when (and (pair? request) (identical? 'array (first request)) (or (= 3 (length request)) (identical? desktop 'v2)))
                    (second request))
          text (when receipt (third request))
          n (if (and receipt (identical? desktop 'v2)) (fourth request) 1))
    (if (and receipt (identical? desktop 'v2) (= 6 (length request)))
        (if (contains? '("react" "unreact") (first (drop request 4)))
            (when (contains? reaction-peers peer) (react peer name n request))
            (= (first (drop request 4)) "read-through")
            (when (contains? read-peers peer)
              (advance-read peer name n (first (drop request 5)) receipt))
            (= (first (drop request 4)) "stop")
            (when (contains? stop-peers peer)
              (stop-response peer name receipt n (first (drop request 5))))
            (change-room peer name request))
        (and (string? receipt) receipt (identical? t (io "limit" receipt 64))
             (identical? t (io "printable" receipt)) (valid-text text))
      (with (trimmed (io "trim" text)
              ask (and enabled (identical? t (io "mention" trimmed)))
              key (if desktop (cat "desktop:" receipt) receipt)
              result (query store (arr (if ask "ask" "send") name key text n (io "now"))))
        (if (= (second result) "replay") (send-line peer (arr "replay" receipt (third result)))
            (= (second result) "conflict") (send-line peer (arr "conflict" receipt))
            (do
              ; Mark new work before delivery so a view attaching on the
              ; message can take the same pending snapshot as a reconnect.
              (when ask
                (let (_ author body quote ref source . timing) (third (second result))
                  (map stop-peers (function (socket)
                    (send-line socket (arr "pending" n (fourth ref)))))))
              (broadcast result peer receipt n)
              (when enabled (worker/posted n ask)))))
      (io "stop" peer))))
```

## Host

Open the latest revision and recover any unanswered request before
processing the first client event.

```rbel code
(define-function serve (bind port)
  (unless (exists folder) (initialize))
  (io "lock" (path "host.lock"))
  (let room (or (find (reverse rooms) (function (r) (exists (path (third r))))) (first rooms))
    (when (and (not enabled) (not (= room (first rooms)))) (error 'assistant-required))
    (set people (fourth room)
         members (map people (function (name)
           (list (record/get (read-invitation (invite name)) "token") name)))
         store (open-log (path (third room)) (when enabled (first room)))))
  (io "watch" store)
  (say "Listening on " bind " " (io "listen" bind port (path "host.pem") (path "host.key")))
  (worker/check-work)
  (while t
    (let (_ kind peer line . extra) (append (io "event") (list nil nil))
      (if (= kind "closed") (set reaction-peers (filter reaction-peers (function (p) (not (= p peer)))) read-peers (filter read-peers (function (p) (not (= p peer)))) stop-peers (filter stop-peers (function (p) (not (= p peer)))) clients (filter clients (function (c) (not (= peer (first c))))))
          (= kind "result") (worker/finish peer line)
          (= kind "progress") (worker/progress peer line)
          (= kind "exit") (error 'log-stopped)
          (let client (get peer clients)
            (if (and client (identical? (third client) 'v2) (= line "subscribe-reactions")
                     (not (contains? reaction-peers peer))) (subscribe-reactions peer (second client))
                (and client (identical? (third client) 'v2) (= line "subscribe-progress")) (io "subscribe" peer)
                (and client (identical? (third client) 'v2) (= line "subscribe-reads")
                     (not (contains? read-peers peer))) (subscribe-reads peer (second client))
                (and enabled client (identical? (third client) 'v2) (= line "subscribe-stop")
                     (not (contains? stop-peers peer))) (subscribe-stop peer (second client))
                client (post client line) (accept-peer peer line)))))))
```

## Terminal client

Wait for admission before accepting keyboard input.

```rbel code
(define-function join-room (host port file)
  (let (peer token) (dial host port file t)
    (io "write" peer token)
    (let welcome (io "event")
      (unless (= (second welcome) "line") (error 'invitation-declined))
      (say "Joined as " (third (decode (fourth welcome)))))
    (io "stdin")
    (let running t
      (while running
        (let (_ kind socket line . extra) (append (io "event") (list nil nil))
          (if (= kind "input")
              (when (io "trim" line)
                (if (valid-text line) (io "write" peer line)
                    (io "warn" "Use printable text.")))
              (= kind "line")
              (let (_ author text quote . extra) (append (decode line) (list nil))
                (when quote (say "  ↳ " quote))
                (say author "> " text))
              (do (when (= kind "closed") (io "warn" "Host disconnected. Rejoin to read saved messages."))
                  (set running nil))))))))
(define-function option (flag default) (or (second (bel/mem flag arguments)) default))
(let port (option "--port" "8142")
  (if (and (= (first arguments) "host") (second arguments))
      (do (set folder (io "resolve" (second arguments)) enabled (contains? arguments "--assistant"))
          (serve (option "--bind" "127.0.0.1") port))
      (and (= (first arguments) "join") (third arguments))
      (join-room (second arguments) port (third arguments))
      (error 'expected-host-or-join)))
```
