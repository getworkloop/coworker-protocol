# A launch conversation with an optional assistant

The host authenticates people. CWR assigns authorship, checks reads and
commits the message and any response request together. Only the host can
drive the assistant session. The worker may restart between turns.

```rbel code=launch
(namespace nil)
(require "~@/pack.rbel.md")

; The host polls CWR for pending work. Keep the session name recorded in
; existing logs and pass the selected provider's instructions to the worker.
(define-function launch/queued (coworker)
  (with (route (record/get coworker 'default_integration)
          integration (get route (record/get coworker 'integrations)))
    (unless (identical? (second integration) 'codex-response) (error 'unsupported-assistant-adapter))
    (set launch/instructions (or (record/get (record/get coworker 'integration_instructions) route)
                                 (error 'missing-assistant-instructions)))
    (when launch/publishing
      (set launch/instructions (append launch/instructions (list \lf)
        "To check whether coworkerprotocol.org matches main, reply with exactly @publisher check-publication. Publisher will post the result in this conversation.")))
    ; The worker owns the prompt. Keep its text out of the session graph.
    (let session (record/without coworker 'integration_instructions)
      (record/with (record/with session 'integrations '((assistant rbel-session session)))
                   'default_integration 'assistant))))

(define-function launch/graph (enabled)
  (with (declared (teamworkloop/pack launch/people enabled launch/publishing)
          pack (if enabled
                 (record/with declared 'coworkers
                   (map (record/get declared 'coworkers)
                     (function (w) (if (identical? 'assistant (record/get w 'ref)) (launch/queued w) w))))
                 declared)
          access (append (when launch/publishing '(check-publication)) '(send-message read-resource) (when enabled '(respond_to--message)))
          setup (record/create 'ref 'launch 'runtime_ref 'local 'parameters nil
                  'grants (append (list (list 'host (first launch/people) (bel/cons 'create--conversation access))
                                        (list 'guest (second launch/people) access))
                            (when (contains? launch/people 'justin) (list (list 'design 'justin access)))
                            (when (contains? (drop launch/people 2) 'jose) (list (list 'jose 'jose access)))
                            (when launch/publishing '((publisher-work publisher (read-resource start-response
                                        reply_to--message execute--invocation complete--invocation))))
                            (when enabled (list (list 'worker 'assistant (append
                              (when launch/publishing '(check-publication))
                              '(read-resource reply_to--message
                                                execute--invocation complete--invocation))))))
                  'execution_grants (append (when enabled '(((assistant assistant) (worker))))
                    (when launch/publishing '(((publisher publisher) (publisher-work)))))))
    (cwr/create--graph pack (first launch/people) setup '((rbel-session session nil)))))

(define-function launch/open (enabled (optional cache))
  (with (graph (launch/graph enabled)
          draft (list (first graph) (list (cwr/get--graph-state graph)))
          revision (if launch/publishing "publisher-v1"
                       (= launch/people '(dan jose)) "protocol-prod-v1"
                       (= launch/people '(randall jose)) "protocol-eng-v1"
                       (contains? launch/people 'jose) "launch-v4"
                       (contains? launch/people 'justin) "launch-v3"
                       enabled "launch-v2" "launch-v1")
          shared (graph-log/shared graph draft "log" revision cache))
    (set launch/draft draft launch/instance graph
         launch/sync (first shared) launch/edit (third shared)
         launch/thread (cwr/create--ref graph 'conversation 1)
         launch/sessions (map launch/people (function (name) (cwr/open--session graph name)))
         launch/writers (map launch/people (function (name) (cwr/open--session draft name))))
    (when launch/publishing
      (set launch/publisher (cwr/open--session draft 'publisher)))
    (when enabled
      (set launch/assistant (cwr/open--session graph 'assistant)
           launch/responder (cwr/open--session draft 'assistant)))
    (launch/edit (function ()
      (when (= 0 (first (cwr/get--graph-state draft)))
        (cwr/create--conversation (first launch/writers)
          (cwr/get--graph-resource-ref draft 'threads)))))))

(define-function launch/ref (ref)
  (list 'array (symbol-to-text (first ref)) (symbol-to-text (second ref)) (third ref)))

(define-function launch/read (session ref)
  (launch/read-with (function (key) (cwr/read--resource session key)) ref))

(define-function launch/read-with (read-data ref)
  (with (message (read-data ref)
          source (record/get message 'reply_to_message_ref)
          row (list 'array (symbol-to-text (record/get message 'author_ref)) (record/get message 'text)))
    (append row (list (if source (record/get (read-data source) 'text) "")
                      (launch/ref ref) (if source (launch/ref source) '(array))
                      (or (record/get message 'posted_ms) 0) (or (record/get message 'files) '(array))))))

(define-function launch/name (session) (symbol-to-text (first (cwr/resolve--session session))))
(define-function launch/session (name sessions)
  (or (find sessions (function (s) (= name (launch/name s)))) (error 'unknown-person)))

; A history request runs synchronously at one checkpoint. Resolve the
; operation grant once, then check each message and quoted source's readers.
(define-function launch/history (name target)
  (with (session (launch/session name launch/sessions)
          refs (launch/visible name target)
          access (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
          checkpoint (first (cwr/get--graph-state (second access))))
    (unless (identical? (second access) launch/instance) (error 'invalid-session))
    (launch/history-rows refs (first access) checkpoint)))

; Avoid capturing the complete graph in either callback.
(define-function launch/history-rows (refs actor checkpoint)
  (let read-data (function (key) (first (drop (cwr/read--record launch/instance actor key checkpoint) 3)))
    (bel/cons 'array (map refs (function (ref) (launch/read-with read-data ref))))))

(define-function launch/deliver (ref)
  (bel/cons 'array (map launch/sessions
    (function (reader) (list 'array (launch/name reader) (launch/read reader ref))))))

(require "~@/directory.rbel.md")

; All launch channels share the same roster. Directory and child creation
; commit together inside the graph log batch.
(define-function launch/directory ()
  (or (record/get (cwr/read--resource (first launch/sessions) launch/thread) 'directory)
      '((1 "#general" 0 0 "open" "" ""))))
(define-function launch/visible (name target)
  (with (session (launch/session name launch/sessions)
          thread (cwr/read--resource session target)
          refs (record/get thread 'message_refs)
          since (if (= name "justin") (record/get thread 'justin-joined)
                    (= name "jose") (record/get thread 'jose-joined)))
    (if since (filter refs (function (ref) (> (third ref) since))) refs)))
```

## Private read positions

Each authenticated member advances only through messages visible to them.
Replayed and out-of-order reads never move their position backwards.

```rbel code=positions
(define-function launch/position (name n id)
  (with (session (launch/session name launch/sessions)
          actor (first (cwr/resolve--session session))
          cursor (cwr/create--ref launch/instance 'read-position (list actor n))
          graph launch/instance
          through (if (cwr/find--record graph cursor (first (cwr/get--graph-state graph)))
                      (record/get (cwr/read--resource session cursor) 'through) 0))
    (if (and id (> id through) (get n (launch/directory))
             (contains? (launch/visible name (cwr/create--ref graph 'conversation n))
                        (cwr/create--ref graph 'message id)))
        (do (launch/edit (function ()
              (launch-store/save--position launch/draft cursor actor id)))
            id)
        through)))
```

## Rename a branch

Keep the title from creation so a retry can find the same branch and
older Desktop announcements still match. Existing seven-field rows
already carry their original title. Save it separately on the first
rename. Archive and restore preserve both titles.

```rbel code=branches
(define-function launch/original-title (row)
  (or (first (drop row 7)) (second row)))

(define-function launch/create (name key title parent source shared)
  (with (rows (launch/directory)
          prior (find rows (function (r) (= (take (drop r 5) 2) (list name key))))
          root (get parent rows))
    (if prior (when (and (= title (launch/original-title prior)) (= parent (third prior))
                        (or (= source -1) (= source (third (rest prior))))) prior)
        ; Channel creation is serialized with branch creation and replay.
        (= parent 0)
        (unless (find rows (function (row) (and (= (third row) 0) (= (second row) title))))
          (launch/insert name key title 0 0))
        (and root (= 0 (third root)))
        (let refs (launch/visible name (cwr/create--ref launch/instance 'conversation parent))
          (when (or (= source 0) (= source -1)
                    (contains? refs (cwr/create--ref launch/instance 'message source)))
            ; The graph writer serializes this lookup and insert. Check source
            ; visibility first. Never combine independent title-only starts.
            (or (and shared (> source 0)
                     (find rows (function (r) (and (= parent (third r)) (= source (third (rest r)))))))
                (launch/insert name key title parent
                  (if (= source -1) (if refs (third (first (reverse refs))) 0) source))))))))
(define-function launch/insert (name key title parent source)
  (let rows (launch/directory)
    (launch/edit (function ()
      (with (ref (cwr/create--conversation (first launch/writers)
                    (cwr/get--graph-resource-ref launch/draft 'threads))
              row (list (third ref) title parent source "open" name key))
        (launch-store/save--directory launch/draft launch/thread (append rows (list row)))
        row)))))
(define-function launch/update-branch (n title status)
  (with (rows (launch/directory) old (get n rows))
    (when (and old (> (third old) 0))
      (let (id current parent source state creator key . original) old
        (let row (append (list id (or title current) parent source (or status state) creator key)
                         (if (and title (not (= title current)) (not original))
                             (list current) original))
          (unless (= row old)
            (launch/edit (function ()
              (launch-store/save--directory launch/draft launch/thread
                (map rows (function (r) (if (= r old) row r)))))))
          row)))))
```

## Identify the original announcement

Older Desktop clients used the same request ID to create a branch and
post its announcement in the parent channel. Check the creator, channel
and exact announcement before returning the message number. Zero tells
Desktop to keep every post visible. The request key stays on the host.

```rbel code=announcement
(define-function launch/announcement ((n title parent source status name key . original))
  (if (and (> parent 0) (> source 0))
    (with (actor (first (cwr/resolve--session (launch/session name launch/sessions)))
            sends (third (cwr/get--graph-state launch/instance))
            send (get (list actor (append "desktop:" key)) sends))
      (if (and send
               (= (second send) (cwr/create--ref launch/instance 'conversation parent))
               (any? '("thread" "sub-conversation" "branched-conversation")
                 (function (kind)
                   (= (third send)
                      (append "Started " kind " " (or (first original) title)
                              " (conversation/" (to-text n) ")")))))
          (third (record/get (third (rest send)) 'message_ref))
          0))
    0))

; Recovery probes compare the durable directory fields across releases.
; Live clients also receive the current actions, including on edits.
(define-function launch/history-row (row)
  (append '(array) (take row 5) (list (launch/announcement row))))
(define-function launch/public (row)
  (if row
    (let (_ title parent source state . metadata) row
      (append (launch/history-row row)
        (list (if (= parent 0) '(array "CHANNEL" "attach" "start-branch")
                  (= state "archived") '(array "BRANCH" "rename")
                  '(array "BRANCH" "attach" "rename")))))
    '(array)))

(define-function launch/catalog ()
  (when (= 1 (length (launch/directory)))
    (launch/insert "" "success" "#customer-success" 0 0))
  (when (= 2 (length (launch/directory)))
    (launch/insert "" "engineering" "#engineering" 0 0))
  (bel/cons 'array (map (launch/directory) launch/public)))

(define-function launch/check (writer source text)
  (when (and launch/publishing (= text "@publisher check-publication"))
    (let work (cwr/request--invocation writer 'publisher 'check-publication
                (record/create 'request_id (to-text source) 'input source)
                (cwr/get--session-grants writer))
      (cwr/receive--invocation launch/publisher work '(publisher-work))
      work)))

(define-function launch/post (name key text ask target time files)
  (let writer (launch/session name launch/writers)
    (launch/edit (function ()
      (with (grants (cwr/get--session-grants writer)
              post (cwr/send--message writer target
                     (record/create 'send_id key 'text text) grants)
              source (record/get post 'message_ref))
        (launch-store/stamp launch/draft source time files)
        (list source (launch/check writer source text) (when ask
          (cwr/request--invocation writer 'assistant 'respond_to--message
            (record/create 'request_id key 'source_message_ref source) grants))))))))

(define-function launch/receipt (name key text target files)
  (with (session (launch/session name launch/sessions)
          actor (first (cwr/resolve--session session))
          sends (third (cwr/get--graph-state launch/instance))
          previous (get (list actor key) sends))
    (when previous
        (let (id thread original receipt) previous
          (if (and (= thread target) (= original text)
                   (= files (record/get (cwr/read--resource session (record/get receipt 'message_ref)) 'files)))
              (list 'array "replay" (launch/ref (record/get receipt 'message_ref)))
              '(array "conflict"))))))

(define-function launch/send (name key text ask target time files)
  (or (launch/receipt name key text target files)
        (let (source check work) (launch/post name key text ask target time files)
          (when check (set launch/checks (append launch/checks (list check))))
          (when work (set launch/queue (append launch/queue (list work))))
          (launch/deliver source))))

; CWR owns recovery. Cache only outstanding work after admission, so a
; normal post never has to walk the entire graph. If the host stopped with
; requests in flight, recover the tail beginning at the oldest pending ref.
(define-function launch/recover ()
  (let oldest (cwr/next--response launch/assistant (cwr/get--session-grants launch/assistant))
    (when oldest
      (let rows (second (cwr/get--graph-state launch/instance))
        (while (and rows (> (second (first rows)) (third oldest)))
          (let (ref version readers data) (first rows)
            (when (and (pair? ref) (identical? (second ref) 'response)
                       (= version (third ref))
                       (identical? 'pending (record/get (cwr/read--resource launch/assistant ref) 'state)))
              (set launch/queue (bel/cons ref launch/queue))))
          (set rows (rest rows)))
        (set launch/queue (bel/cons oldest launch/queue))))))

(define-function launch/job (work)
  (let source (record/get (cwr/read--resource launch/assistant work) 'source_message_ref)
    (let message (cwr/read--resource launch/assistant source)
      (list 'array (to-text work) (record/get message 'text)
            (symbol-to-text (record/get message 'author_ref))
            (third (record/get message 'conversation_ref)) (third source)))))

(define-function launch/stops ()
  ; Walk once without constructing a mapped result for every graph record.
  (with (rows nil remaining (second (cwr/get--graph-state launch/instance)))
    (while remaining
      (let (ref version readers data) (first remaining)
        (when (and (pair? ref) (identical? 'response (second ref))
                   (identical? 'stopped (record/get data 'state)))
          (set rows (bel/cons (list 'array (third (record/get data 'conversation_ref))
                            (third (record/get data 'source_message_ref))
                            (symbol-to-text (record/get data 'caller_ref))
                            (or (record/get data 'stop_request_id) "")) rows))))
      (set remaining (rest remaining)))
    rows))

(define-function launch/stop (name target source receipt)
  (with (thread (third target)
         work (find launch/queue (function (ref)
           (let data (cwr/read--resource launch/assistant ref)
             (and (= target (record/get data 'conversation_ref))
                  (= source (third (record/get data 'source_message_ref)))
                  (= name (symbol-to-text (record/get data 'caller_ref)))))))
         row (list 'array thread source name receipt)
         prior (find launch/stopped (function ((_ n id who key))
                  (and (= who name) (= key receipt)))))
    (if prior (if (= prior row) '(array "replay") '(array "denied"))
        work
        (do (launch/edit (function ()
              (cwr/stop--response (launch/session name launch/writers) work receipt)))
            (set launch/queue (filter launch/queue (function (ref) (not (= ref work)))))
            (set launch/stopped (bel/cons row launch/stopped))
            '(array "stopped"))
        '(array "denied"))))

(define-function launch/reply (key text time)
  (let work (find launch/queue (function (ref) (= key (to-text ref))))
    (unless work (error 'wrong-response))
    (let check (launch/edit (function ()
      (cwr/request--invocation launch/responder (record/get (cwr/read--resource launch/assistant work) 'conversation_ref) 'reply_to--message
        (record/create 'request_id key 'fulfills_invocation_ref work 'reply (record/create 'text text))
        (cwr/get--session-grants launch/responder))
      (let outcome (cwr/read--resource launch/responder (cwr/await--outcome launch/responder work))
        (let ref (record/get (record/get outcome 'result) 'reply_message_ref)
          (launch-store/stamp launch/draft ref time)
          (launch/check launch/responder ref text)))))
      (when check (set launch/checks (append launch/checks (list check)))))
    (set launch/queue (filter launch/queue (function (ref) (not (= ref work)))))
    (let outcome (cwr/read--resource launch/assistant (cwr/await--outcome launch/assistant work))
      (launch/deliver (record/get (record/get outcome 'result) 'reply_message_ref)))))

; Preserve tagged timestamps for older readers of posted_ms. The tagged
; reader also accepts Unicode escapes in commands from existing clients.
(define-function launch/command (line)
  (let args (std/json/decode-tagged line)
    (unless (and args (identical? (first args) 'array)) (error 'invalid-command))
    (rest args)))
; A running check survives a restart. Only the host can supply its result.
(define-function launch/recover-checks ()
  (let pending nil
    (map (second (cwr/get--graph-state launch/instance))
      (function ((ref version readers data))
        (when (and (pair? ref) (identical? 'invocation (second ref))
                   (identical? 'check-publication (record/get data 'action))
                   (identical? 'running (record/get data 'state))
                   (identical? 'running (record/get (cwr/read--resource launch/publisher ref) 'state)))
          (set pending (bel/cons ref pending)))))
    pending))

(define-function launch/checked (id text time)
  (with (work (or (when (and launch/checks (= id (third (first launch/checks)))) (first launch/checks)) (error 'unknown-check))
         key (to-text work)
         source (record/get (cwr/read--resource launch/publisher work) 'input)
         target (record/get (cwr/read--resource launch/publisher source) 'conversation_ref)
         grants '(publisher-work))
    (let reply (launch/edit (function ()
      (cwr/submit--result launch/publisher work (record/create 'submission_id key 'result text) grants)
      (let receipt (cwr/start--response launch/publisher 'publisher
                     (record/create 'request_id key 'source_message_ref source) grants)
        (let response (record/get receipt 'invocation_ref)
          (cwr/request--invocation launch/publisher target 'reply_to--message
            (record/create 'request_id key 'fulfills_invocation_ref response 'reply (record/create 'text text)) grants)
          (let outcome (cwr/read--resource launch/publisher (cwr/await--outcome launch/publisher response))
            (let ref (record/get (record/get outcome 'result) 'reply_message_ref)
              (launch-store/stamp launch/draft ref time)
              ref))))))
      (set launch/checks (rest launch/checks))
      (list 'array (third target) (launch/deliver reply)))))

(define-function launch/request (args enabled)
  (let (op name key text . rest) (append args '(nil nil nil nil))
    (with (n (or (first rest) 1) target (cwr/create--ref launch/instance 'conversation n))
    (if (and launch/publishing (= op "checks")) (bel/cons 'array (map launch/checks third))
        (and launch/publishing (= op "checked")) (launch/checked name key text)
        (= op "log-position") (list 'array (launch/sync))
        (= op "directory") (bel/cons 'array (map (launch/directory) launch/public))
        (= op "catalog-read") (bel/cons 'array (map (launch/directory) launch/history-row))
        (= op "desktop-catalog")
        (list 'array (append '(array "capabilities-v1" "attach" "create-channel" "create" "rename" "archive")
                             (when launch/publishing '("check-publication")))
                     (launch/catalog))
        (= op "catalog") (launch/catalog)
        (= op "create-channel") (launch/public (launch/create name key text 0 0 nil))
        (or (= op "create") (= op "ensure-branch"))
        (launch/public (launch/create name key text n (second rest) (= op "ensure-branch")))
        (= op "rename") (launch/public (launch/update-branch n text nil))
        (= op "archive") (launch/public (launch/update-branch n nil "archived"))
        (= op "restore") (launch/public (launch/update-branch n nil "open"))
        (and enabled (= op "undelivered"))
        (let refs (record/get (cwr/read--resource launch/assistant target) 'message_refs)
          (let fresh (filter refs (function (ref)
                         (and (> (third ref) name) (or (= key 0) (< (third ref) key))
                              (not (find launch/stopped (function (row) (= (third row) (third ref))))))))
            (list 'array launch/instructions
              (bel/cons 'array (map fresh (function (ref) (launch/read launch/assistant ref))))
              (if (> key 0) (launch/read launch/assistant (cwr/create--ref launch/instance 'message key)) '(array))
              (let row (get n (launch/directory))
                (or (when (and (= name 0) (> (third (drop row 1)) 0))
                      (safe (launch/read launch/assistant
                        (cwr/create--ref launch/instance 'message (third (drop row 1))))))
                    '(array))))))
        (= op "positions")
        (bel/cons 'array (map (launch/directory) (function ((room . metadata))
          (list 'array room (launch/position name room nil)))))
        (= op "read-position") (list 'array (launch/position name n nil))
        (= op "lookup-send")
        (or (launch/receipt name key text target (when (bel/cdr (third rest)) (third rest)))
            '(array "maintenance"))
        (= op "read-through") (list 'array (launch/position name n key))
        (= op "files")
        (let ref (cwr/create--ref launch/instance 'message key)
          (or (safe
                (when (and (get n (launch/directory)) (contains? (launch/visible name target) ref))
                  (record/get (cwr/read--resource (launch/session name launch/sessions) ref) 'files)))
              '(array)))
        (= op "history")
        (launch/history name target)
        (or (= op "send") (and enabled (= op "ask")))
        (let row (get n (launch/directory))
          (if (and row (= "open" (third (drop row 2))))
            (launch/send name key text (= op "ask") target (second rest) (when (bel/cdr (third rest)) (third rest))) '(array "conflict")))
        (and enabled (= op "next")) (if launch/queue '(array t) '(array))
        (and enabled (= op "pending"))
        (bel/cons 'array (map (filter launch/queue (function (ref)
          (let data (cwr/read--resource launch/assistant ref)
            (contains? (launch/visible name (record/get data 'conversation_ref))
                       (record/get data 'source_message_ref)))))
          (function (ref)
            (let data (cwr/read--resource launch/assistant ref)
              (list 'array (third (record/get data 'conversation_ref))
                           (third (record/get data 'source_message_ref)))))))
        (and enabled (= op "stops")) (bel/cons 'array
          (filter launch/stopped (function ((_ thread source who receipt))
            (contains? (launch/visible name (cwr/create--ref launch/instance 'conversation thread))
                       (cwr/create--ref launch/instance 'message source)))))
        (and enabled (= op "stop")) (launch/stop name target key text)
        (and enabled (= op "job-count")) (list 'array (+ (length launch/queue) (length launch/checks)))
        (and enabled (= op "jobs")) (bel/cons 'array (map launch/queue launch/job))
        (and enabled (= op "reply")) (launch/reply name key text)
        (error 'invalid-command)))))

(define-function launch/write (value)
  (rbel/write-text (std/json/encode-tagged value) rbel/stdout)
  (rbel/write-text (list \lf) rbel/stdout))

(define-function project/open ((optional role nil) (optional cache))
  (set launch/publishing (identical? role 'publisher)
       launch/people (if (identical? role 'protocol-prod) '(dan jose)
                         (identical? role 'protocol-eng) '(randall jose)
                         (identical? role 'launch) '(randall dan justin jose)
                         (identical? role 'team) '(randall dan justin) '(randall dan)))
  (let enabled (contains? '(assistant team launch protocol-prod protocol-eng publisher) role)
    (launch/open enabled cache)
    (set launch/queue nil launch/checks (when launch/publishing (launch/recover-checks)))
    (when enabled (launch/recover) (set launch/stopped (launch/stops)))
    (launch/write '(array "ready"))
    (bel/whilet line (rbel/read-line rbel/stdin)
      (launch/write (launch/request (launch/command line) enabled)))))
```
