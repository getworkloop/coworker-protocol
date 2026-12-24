# A launch conversation with an optional assistant

The [chat host](chat.rbel.md) uses this graph to keep conversations
intact across restarts. Saving a request takes priority over starting
the assistant. If the worker stops, the host can recover the request.

The host authenticates people. CWR assigns authorship, checks reads and
commits the message and any response request together. Only the host can
drive the assistant session. The worker may restart between turns.

```rbel code=launch
(namespace nil)
(require "~@/pack.rbel.md")
(require "~@/directory.rbel.md")
(require "~@/intent.rbel.md")
```

## Coworker sessions

The host polls for pending work. Keep the assistant session name that
existing logs use, and give the worker the selected provider’s instructions.

```rbel code=queued-assistant
(define-function launch/queued (coworker)
  (with (route (record/get coworker 'default_integration)
          integration (get route (record/get coworker 'integrations)))
    (unless (identical? (second integration) 'codex-response) (error 'unsupported-assistant-adapter))
    (let instructions (or (record/get (record/get coworker 'integration_instructions) route)
                           (error 'missing-assistant-instructions))
      (record/with coworker 'integrations '((assistant rbel-session session))
                   'default_integration 'assistant
                   'integration_instructions (record/create 'assistant instructions)
                   'integration_preferences (record/create 'assistant
                     (record/get (record/get coworker 'integration_preferences) route))))))
```

Each member has a separate route for personal actions. Ordinary messages
still go to their default chat integration.

```rbel code=personal-route
(define-function launch/route (actor)
  (text-to-symbol (append (symbol-to-text actor) "/observe")))
```

### Grade the version a member saw

If a message changes while someone is scoring it, the score could describe
the wrong text. Check the caller, visibility and current version before
saving the grade. Return both the grade and the version it describes.

```rbel code=grades
(define-function launch/save-grade (session invocation input)
  (with (actor (first (cwr/resolve--session session))
         data (cwr/read--resource session invocation)
         subject (record/get input 'subject_ref)
         version (record/get input 'version_ref))
    (unless (and (identical? actor (record/get data 'caller_ref))
                 (contains? (launch/session-visible session (second (record/get input 'request))) subject)
                 (= version (record/get (cwr/read--resource-version session subject 'latest
                               (cwr/get--session-grants session)) 'version_ref)))
      (error 'permission-denied))
    (let grade (cwr/grade--resource session subject (record/get input 'score)
                 (record/get input 'reason) nil version (record/get input 'request))
      (record/create 'grade_ref grade 'version_ref version))))

(set launch/contract
  (record/create 'capability 'observe--resource
    'description "Record a score from -3 to 3 and optional reason visible to the reviewed message audience. Zero means unable to judge."
    'input '((subject_ref (resource) (required)) (version_ref (integer) (required))
             (score (integer) (required)) (reason (string)) (request (list) (required)))
    'output '((grade_ref (resource) (required)) (version_ref (integer) (required)))
    'progress nil
    'input_valid (function (i)
      (and (= 5 (length i)) (identical? 'message (second (record/get i 'subject_ref)))
           (integer? (record/get i 'version_ref))
           (contains? '(-3 -2 -1 0 1 2 3) (record/get i 'score))
           (or (not (record/get i 'reason)) (string? (record/get i 'reason)))))
    'output_valid (function (i answer)
      (and (identical? 'grade (second (record/get answer 'grade_ref)))
           (= (record/get i 'version_ref) (record/get answer 'version_ref))))))
```

### React to a message

A member can add or remove their own emoji. Check the caller and the
message’s visibility again when the action runs. The checkpoint in the
receipt tells the client which change it can expect to see.

```rbel code=reaction-contract
(set launch/reaction-contract
  (record/create 'capability 'react--message
    'description "Add or remove your own emoji reaction on the active message. Only when explicitly asked."
    'input '((subject_ref (resource) (required)) (conversation_ref (resource) (required))
             (operation (string) (required)) (emoji (string) (required)))
    'output '((checkpoint_ref (integer) (required)))
    'progress nil
    'input_valid (function (i)
      (and (= 4 (length i)) (identical? 'message (second (record/get i 'subject_ref)))
           (identical? 'conversation (second (record/get i 'conversation_ref)))
           (contains? '("add" "remove") (record/get i 'operation))
           (let emoji (record/get i 'emoji) (and emoji (string? emoji) (<= (length emoji) 64)))))
    'output_valid (function (i answer) (integer? (record/get answer 'checkpoint_ref)))))

(define-function launch/save-reaction (session invocation input)
  (with (actor (first (cwr/resolve--session session))
         data (cwr/read--resource session invocation)
         source (record/get input 'subject_ref)
         target (record/get input 'conversation_ref)
         action (if (= "add" (record/get input 'operation)) cwr/add--reaction cwr/remove--reaction))
    (unless (and (identical? actor (record/get data 'caller_ref))
                 (contains? (launch/session-visible session target) source))
      (error 'permission-denied))
    (let receipt (action session source
                   (record/create 'request_id (append "reaction-" (to-text (third invocation)))
                     'audience_ref target 'reaction (record/create 'emoji (record/get input 'emoji)))
                   (cwr/get--session-grants session))
      (record/create 'checkpoint_ref (record/get receipt 'checkpoint_ref)))))
```

### Install missing actions

A room can reopen with actions already installed. Keep those bindings and
add only the missing actions to each coworker’s personal route.

```rbel code=personal-actions
(define-function launch/personal (w)
  (with (route (launch/route (record/get w 'ref))
         installed (record/get w 'actions)
         missing (filter (list (list 'observe--resource launch/contract launch/save-grade)
                               (list 'react--message launch/reaction-contract launch/save-reaction))
                   (function (item) (not (get (first item) installed)))))
    (if (not missing) w
      (cwp/define--coworker (record/with w
        'actions (append installed (map missing (function ((action contract handler)) (list action contract))))
        'integrations (append (record/get w 'integrations)
          (unless (get route (record/get w 'integrations)) (list (list route 'cwr/adapters/software 'action))))
        'action_bindings (append (record/get w 'action_bindings)
          (map missing (function ((action contract handler)) (list route action handler)))))))))
```

## Give each session its permissions

The roster determines who can read and post. Each personal route can run
actions for its owner. Enabling the assistant adds a worker that can
answer requests. The host alone gets the grant to create conversations.

```rbel code=room-grants
(define-function launch/graph (enabled)
  (with (declared (teamworkloop/pack launch/people enabled)
          base (if enabled
                 (record/with declared 'coworkers
                   (map (record/get declared 'coworkers)
                     (function (w) (if (identical? 'assistant (record/get w 'ref)) (launch/queued w) w))))
                 declared)
          members (append launch/people (when enabled '(assistant)))
          pack (record/with base 'coworkers (append (map (record/get base 'coworkers) launch/personal)
                               (when enabled (list teamworkloop/scheduler)))
                 'capabilities (append (record/get base 'capabilities) '(observe--resource react--message add-reaction remove-reaction)
                     (unless enabled '(execute--invocation complete--invocation))))
          access (append '(send-message read-resource) (when enabled '(respond_to--message)))
          setup (record/create 'ref 'launch 'runtime_ref 'local 'parameters nil
                  'upgrade_coworkers (map members (function (a)
                    (list a launch/personal)))
                  'action_code (record/create 'observe--resource (list launch/contract launch/save-grade)
                                   'react--message (list launch/reaction-contract launch/save-reaction))
                  ; These rooms have a defined sequence of add_member upgrades.
                  'reserved_coworker_refs (when enabled
                    (if (= launch/people '(randall dan)) '(justin jose)
                        (= launch/people '(randall dan justin)) '(jose)))
                  'grants (append
                            (map members (function (a) (list (launch/route a) a
                              '(observe--resource react--message add-reaction remove-reaction execute--invocation complete--invocation))))
                            (list (list 'host (first launch/people) (bel/cons 'create--conversation access))
                                        (list 'guest (second launch/people) access))
                            (when (contains? launch/people 'justin) (list (list 'design 'justin access)))
                            (when (contains? (drop launch/people 2) 'jose) (list (list 'jose 'jose access)))
                            (when enabled '((delivery scheduler (send-message respond_to--message))
                                            (worker assistant (read-resource reply_to--message
                                                execute--invocation complete--invocation)))))
                  'execution_grants (append (map members (function (a)
                    (list (list a (launch/route a)) (list (launch/route a)))))
                    (when enabled '(((assistant assistant) (worker)))))))
    (cwr/create--graph pack (first launch/people) setup
      (list '(rbel-session session nil)
            (list 'cwr/adapters/software 'action
              (function (handler session invocation input) (handler session invocation input)))))))
```

Readers use the committed graph. Writers and action executors use a draft
so their changes can commit together. Create the first conversation only
when the log is empty.

```rbel code=open-sessions
(define-function launch/open (enabled (optional cache))
  (with (graph (launch/graph enabled)
          draft (list (first graph) (list (cwr/get--graph-state graph)))
          revision (if (= launch/people '(dan jose)) "protocol-prod-v1"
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
    (set launch/executors (map (append launch/people (when enabled '(assistant)))
      (function (a) (cwr/open--session draft a (launch/route a)))))
    (when enabled
      (set launch/scheduler (cwr/open--session draft 'scheduler)
           launch/assistant (cwr/open--session graph 'assistant)
           launch/responder (cwr/open--session draft 'assistant)
           launch/responders (list (list 'assistant launch/assistant launch/responder))))
    (launch/edit (function ()
      (when (= 0 (first (cwr/get--graph-state draft)))
        (cwr/create--conversation (first launch/writers)
          (cwr/get--graph-resource-ref draft 'threads)))))))
```

## Read each message as its recipient

The host asks CWR what each reader can see. A reply can include a quote,
so the reader’s access also matters when looking up the original message.

```rbel code=delivery
(define-function launch/ref (ref)
  (list (symbol-to-text (first ref)) (symbol-to-text (second ref)) (third ref)))

(define-function launch/read (session ref)
  (launch/read-with (function (key) (cwr/read--resource session key)) ref
                    (cwr/read--resource session ref)))

(define-function launch/read-with (read-data ref message (optional version))
  (with (source (record/get message 'reply_to_message_ref)
          row (list (symbol-to-text (record/get message 'author_ref)) (record/get message 'text)))
    (append row (list (if source (record/get (read-data source) 'text) "")
                      (launch/ref ref) (if source (launch/ref source) 'empty-list)
                      (or (launch-store/posted-time message) 0) (or (launch-store/message-files message) 'empty-list))
                (with (work (launch-store/work-updates message)
                       schedule (record/get message 'schedule_ref))
                  (if (and schedule (identical? 'scheduler (record/get message 'author_ref)))
                      (list (or work 'null) (or version 'null) (symbol-to-text (first (third schedule))))
                      version (list (or work 'null) version) work (list work))))))

(define-function launch/name (session) (symbol-to-text (first (cwr/resolve--session session))))
(define-function launch/session (name sessions)
  (or (find sessions (function (s) (= name (launch/name s)))) (error 'unknown-person)))

; A history request runs synchronously at one checkpoint. Resolve the
; operation grant once, then check each message and quoted source's readers.
; Desktop reads append-only conversations in pages. The offset counts
; visible references only. Recheck access at the start of every page.
(define-function launch/history (name target (optional offset))
  (with (session (launch/session name launch/sessions)
          refs (launch/session-visible session target)
          access (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
          checkpoint (first (cwr/get--graph-state (second access))))
    (unless (identical? (second access) launch/instance) (error 'invalid-session))
    (if offset
        (with (remaining (drop refs offset)
               page (take remaining 32)
               next (if (drop remaining 32) (+ offset 32) 0))
          (prepend (launch/history-rows page (first access) checkpoint) next))
        (launch/history-rows refs (first access) checkpoint))))

; Avoid capturing the complete graph in either callback.
(define-function launch/history-rows (refs actor checkpoint)
  (with (read-row (function (key) (cwr/read--record launch/instance actor key checkpoint))
         read-data (function (key) (first (drop (read-row key) 3))))
    (map refs (function (ref)
      (let row (read-row ref)
        (launch/read-with read-data ref (first (drop row 3)) (second row)))))))

(define-function launch/deliver (ref)
  (map launch/sessions
    (function (reader)
      (let receipt (cwr/read--resource-version reader ref 'latest (cwr/get--session-grants reader))
        (list (launch/name reader)
              (launch/read-with (function (key) (cwr/read--resource reader key)) ref
                                (record/get receipt 'data) (record/get receipt 'version_ref)))))))
```

## Find the shared channel directory

Channels share a human roster. Each channel can invite its own responders. The [directory](directory.rbel.md)
records which channels the host can offer when someone joins.

```rbel code=directory
(def launch/directory-ref ()
  (or (record/get (launch/saved launch/draft launch/thread) 'directory_ref) launch/thread))

(define-function launch/directory ()
  (with (reader (first launch/sessions)
         thread (cwr/read--resource reader launch/thread)
         ref (record/get thread 'directory_ref))
    (or (record/get (if ref (cwr/read--resource reader ref) thread) 'directory)
        '((1 "#general" 0 0 "open" "" "")))))
(define-function launch/visible (name target)
  (launch/session-visible (launch/session name launch/sessions) target))
(define-function launch/session-visible (session target)
  (with (name (launch/name session)
          thread (cwr/read--resource session target)
          refs (record/get thread 'message_refs)
          since (if (= name "justin") (record/get thread 'justin-joined)
                    (= name "jose") (record/get thread 'jose-joined)))
    (if since (filter refs (function (ref) (> (third ref) since))) refs)))
```

## Read or edit Summary

Only authenticated room members have management sessions. Read the current
revision inside the serialized edit. A negative expected revision selects
a read. Only the requesting connection receives the result.

```rbel code=metadata
(def launch/metadata (name key target text expected)
  (with (row (get (third target) (launch/directory))
         session (find launch/sessions (function (s) (= name (launch/name s))))
         data (and session row (cwr/read--conversation-metadata session nil row))
         current (record/get data 'revision)
         write (>= expected 0))
    (if (not data) (list "conversation-metadata-error" key "denied")
        (and write (not (= current expected))) (list "conversation-metadata-error" key "stale")
        (with (revision (if write (+ current 1) current)
               summary (if write text (record/get data 'summary))
               editor (if write name (record/get data 'editor)))
          (when write (launch-store/save--summary launch/draft target summary revision editor))
          (list "conversation-metadata" key (third target) (second row)
                (record/get data 'parent) (record/get data 'source) summary revision editor t)))))
```

## Read or edit intent

Check current access before reading a snapshot with its own readers. Check
the conversation reference too, since checkpoint numbers are graph-wide.

```rbel code=intent
(define-function launch/intent-result (key target snapshot)
  (list "conversation-intent" key (third target) (record/get snapshot 'revision 0)
        (record/get snapshot 'editor "") (or (record/get snapshot 'bullets) 'empty-list)))

(define-function launch/intent (name key target request revision)
  (with (session (and (get (third target) (launch/directory))
                      (safe (launch/session name launch/sessions)))
         read? (= (first request) "read")
         pinned? (and read? (> revision 0))
         data (when session
                (if pinned? (intent/read--snapshot session nil target revision)
                    (safe (cwr/read--resource session target))))
         current (if pinned? data (record/get data 'intent)))
    (if (not data) (list "conversation-intent-error" key "unavailable")
        read? (launch/intent-result key target current)
        (not (= revision (record/get current 'revision 0)))
        (list "conversation-intent-error" key "stale")
        (not (all? (rest request) (function (row)
               (or (= (first row) 0) (get (first row) (record/get current 'bullets))))))
        (list "conversation-intent-error" key "unknown-bullet")
        (launch/intent-result key target
          (launch-store/save--intent launch/draft target (rest request) name)))))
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
        (launch-store/save--directory launch/draft (launch/directory-ref) (append rows (list row)))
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
              (launch-store/save--directory launch/draft (launch/directory-ref)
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
  (append (take row 5) (list (launch/announcement row))))
(define-function launch/public (row)
  (if row
    (let (_ title parent source state . metadata) row
      (append (launch/history-row row)
        (list (if (= parent 0) (list "CHANNEL" "attach" "start-branch")
                  (= state "archived") (list "BRANCH" "rename")
                  (list "BRANCH" "attach" "rename")))))
    nil))

; Desktop also receives origin IDs during replay and live branch changes.
; The directory is shared by the human roster, earlier posts are not.
(def launch/member-row (name row)
  (let (id title parent source state announcement . actions) row
    (if (and name (> source 0))
        (with (session (launch/session name launch/sessions)
               data (cwr/read--conversation-metadata session nil row)
               posted (and (> announcement 0)
                           (safe (cwr/read--resource session
                             (cwr/create--ref launch/instance 'message announcement)))))
          (append (list id title (record/get data 'parent 0) (record/get data 'source 0)
                        state (if posted announcement 0)) actions))
        row)))

(define-function launch/catalog ((optional name))
  (when (= 1 (length (launch/directory)))
    (launch/insert "" "success" "#customer-success" 0 0))
  (when (= 2 (length (launch/directory)))
    (launch/insert "" "engineering" "#engineering" 0 0))
  (map (launch/directory) (function (row) (launch/member-row name (launch/public row)))))
```

## Recognize a retry

Suppose a sender loses the connection after CWR saves a message. The
sender can repeat the same request. The host checks the sender’s key,
conversation, text and files before returning the original reference.
Changing the text under that key produces a conflict. The [delivery
test](test_chat.rbel.md#retry-a-send-after-restart) exercises both cases.

Check the named coworker inside the same transaction that posts the
message. A mention outside its conversations stays an ordinary post.
Only a queued response triggers a pending event for connected clients.

```rbel code=receipts
(def launch/responder? (conversation actor)
  (and actor (not (identical? actor 'scheduler)) (not (contains? launch/people actor))
       (contains? (record/get (launch/saved launch/draft conversation) 'participants) actor)))

(define-function launch/post (name key text recipient target time files)
  (let writer (launch/session name launch/writers)
    (launch/edit (function ()
      (with (grants (cwr/get--session-grants writer)
              post (cwr/send--message writer target
                     (record/create 'send_id key 'text text) grants)
              source (record/get post 'message_ref))
        (launch-store/stamp launch/draft source time files)
        (list source (when (launch/responder? target recipient)
          (cwr/request--invocation writer recipient 'respond_to--message
            (record/create 'request_id key 'source_message_ref source) grants))))))))

(define-function launch/receipt (name key text target files)
  (with (session (launch/session name launch/sessions)
          actor (first (cwr/resolve--session session))
          sends (third (cwr/get--graph-state launch/instance))
          previous (get (list actor key) sends))
    (when previous
        (let (id thread original receipt) previous
          (if (and (= thread target) (= original text)
                   (= files (launch-store/message-files (cwr/read--resource session (record/get receipt 'message_ref)))))
              (list "replay" (launch/ref (record/get receipt 'message_ref)))
              '("conflict"))))))

(define-function launch/send (name key text recipient target time files)
  (or (launch/receipt name key text target files)
      (let (source work) (launch/post name key text recipient target time files)
        (when work (set launch/queue (append launch/queue (list work))))
        (let deliveries (launch/deliver source)
          (if work (list "queued" deliveries) deliveries)))))
```

## Recover unanswered requests

On restart, the host walks records from oldest to newest to rebuild the
queue, stops and schedules. Each pending job carries its executor, even
when its worker never started.

Recovery uses a loop because it only needs the effects of visiting each
row. Here `each` expands to `map`, which can spend minutes scanning the
history for compact integers before recovery finishes.

```rbel code=recovery
; Stop belongs to the authenticated owner, even after replay. Pre-upgrade
; invocations still use the original member session.
(define-function launch/owner (job)
  (let caller (record/get job 'caller_ref)
    (if (identical? caller 'scheduler)
        (with (source (launch/saved launch/instance (record/get job 'source_message_ref))
               ref (record/get source 'schedule_ref))
          (symbol-to-text (first (third ref))))
        (symbol-to-text caller))))

(def launch/recover--response (ref version data)
  (let state (record/get data 'state)
    (when (identical? 'respond_to--message (record/get data 'action))
      (if (identical? 'pending state)
          (when (= version (third ref)) (set launch/queue (append launch/queue (list ref))))
          (set launch/queue (filter launch/queue (function (work) (not (= work ref)))))))
    (when (contains? '(stopped failed) state)
      (bel/push (list (third (record/get data 'conversation_ref))
                       (third (record/get data 'source_message_ref))
                       (launch/owner data)
                       (or (record/get data 'stop_request_id) "")) launch/stopped))))

(def launch/recover ()
  (set launch/stopped nil)
  (let rows (reverse (second (cwr/get--graph-state launch/instance)))
    (while rows
      (let (ref version readers data) (first rows)
        (when (pair? ref)
          (if (identical? (second ref) 'response) (launch/recover--response ref version data)
              (and (identical? (second ref) 'schedule) (= "pending" (record/get data 'status)))
              (launch/index ref))))
      (set rows (rest rows))))
  (set launch/stopped (reverse launch/stopped)))
```

Keep one pair of sessions per responder. The reader sees committed
work and the writer publishes the reply inside the graph transaction.

```rbel code=responder
(define-function launch/sessions-for (actor)
  (or (get actor launch/responders)
      (let pair (list actor (cwr/open--session launch/instance actor)
                            (cwr/open--session launch/draft actor))
        (bel/push pair launch/responders)
        pair)))

(define-function launch/reader (actor) (second (launch/sessions-for actor)))
(define-function launch/writer (actor) (third (launch/sessions-for actor)))

(define-function launch/job (work)
  (with (job (launch/saved launch/instance work)
         actor (record/get job 'executor_ref)
         source (record/get job 'source_message_ref))
    (let message (cwr/read--resource (launch/reader actor) source)
      (list (to-text work) (record/get message 'text)
            (symbol-to-text (record/get message 'author_ref))
            (third (record/get message 'conversation_ref)) (third source)
            (if (record/get message 'schedule_ref) t 'false)
            (or (launch-store/posted-time message) 0)
            (if (record/get message 'files) t 'false)
            (symbol-to-text actor)))))
```

## Remember who stopped a response

A caller can stop a pending response to their own message. Keep the
receipt so the caller can retry the stop even after the host restarts.

```rbel code=stops
(define-function launch/stop (name target source receipt)
  (with (thread (third target)
         work (find launch/queue (function (ref)
           (let data (launch/saved launch/instance ref)
             (and (= target (record/get data 'conversation_ref))
                  (= source (third (record/get data 'source_message_ref)))
                  (= name (launch/owner data))))))
         row (list thread source name receipt)
         prior (find launch/stopped (function ((n id who key))
                  (and (= who name) (= key receipt)))))
    (if prior (if (= prior row) '("replay") '("denied"))
        work
        (do (launch/edit (function ()
              (with (member (launch/session name launch/writers)
                     caller (record/get (launch/saved launch/draft work) 'caller_ref))
                (cwr/authorize--operation member 'respond_to--message (cwr/get--session-grants member))
                (cwr/stop--response (if (identical? caller 'scheduler) launch/scheduler member) work receipt))
              (launch/mark work "cancelled")))
            (set launch/queue (filter launch/queue (function (ref) (not (= ref work)))))
            (set launch/stopped (append launch/stopped (list row)))
            '("stopped"))
        '("denied"))))

(define-function launch/reply (key text time updates failed (optional plan))
  (let work (find launch/queue (function (ref) (= key (to-text ref))))
    (unless work (error 'wrong-response))
    (with (actor (record/get (launch/saved launch/instance work) 'executor_ref)
           reader (launch/reader actor) writer (launch/writer actor))
      (let saved (launch/edit (function ()
        (with (job (cwr/read--resource reader work)
               target (record/get job 'conversation_ref)
               decision (when plan (launch/chat-schedule job target plan))
               answer (if decision (first decision) text))
          (cwr/request--invocation writer target 'reply_to--message
            (record/create 'request_id key 'fulfills_invocation_ref work 'reply (record/create 'text answer))
            (cwr/get--session-grants writer))
          (let outcome (cwr/read--resource writer (cwr/await--outcome writer work))
            (launch-store/stamp launch/draft (record/get (record/get outcome 'result) 'reply_message_ref) time nil updates))
          (or (launch/mark work (if (= failed "failed") "failed" "completed") time)
              (second decision)))))
        (when saved (launch/index saved)))
      (set launch/queue (filter launch/queue (function (ref) (not (= ref work)))))
      (let outcome (cwr/read--resource reader (cwr/await--outcome reader work))
        (launch/deliver (record/get (record/get outcome 'result) 'reply_message_ref))))))
```

## One scheduled turn for the room assistant

The authenticated actor and client key identify one immutable instruction.
The host owns the timer. Only the graph decides whether a wake is due.
The in-memory index contains pending refs only and is rebuilt on open.

A schedule can outlive a member’s access. Before accepting work, check
that the member can still request a response, that both participants can
read the room and that the assistant can answer there.

```rbel code=schedule-access
(define-function launch/saved (graph ref)
  (let row (cwr/find--record graph ref (first (cwr/get--graph-state graph)))
    (when row
      (let data (first (drop row 3))
        (if (identical? (second ref) 'schedule) (launch-store/read--schedule data) data)))))

(define-function launch/can-reply ()
  (safe (cwr/authorize--operation launch/assistant 'reply_to--message
          (cwr/get--session-grants launch/assistant))))

(define-function launch/allowed (name target)
  (safe
    (with (member (launch/session name launch/sessions)
           grants (cwr/get--session-grants member)
           fixture (first launch/instance))
      (cwr/authorize--operation member 'send-message grants)
      (cwr/authorize--operation member 'respond_to--message grants)
      (cwr/authorize--operation launch/assistant 'execute--invocation
        (cwr/get--session-grants launch/assistant))
      (cwr/read--resource member target)
      (cwr/read--resource launch/assistant target)
      (and (launch/can-reply)
           (= "open" (first (drop (get (third target) (launch/directory)) 4)))
           (identical? 'assistant (record/get (record/get fixture 'bindings) 'assistant))
           (contains? (record/get fixture 'manual_integrations) '(assistant assistant))
           (record/get (record/get fixture 'execution_grants) '(assistant assistant))
           (record/get (record/get fixture 'actions) '(assistant respond_to--message))))))
```

### Decide when to wake

Replace the old timer whenever a schedule changes. Only pending schedules
need a timer. If two deadlines tie, the checkpoint that set each deadline
determines their order, even after a restart.

```rbel code=timer-index
(define-function launch/index (ref)
  (set launch/timers (filter launch/timers (function (row) (not (= ref (first row))))))
  (let (_ version readers data)
       (cwr/find--record launch/instance ref (first (cwr/get--graph-state launch/instance)))
    (when (= "pending" (record/get data 'status))
      (set launch/timers (bel/cons (list ref (record/get (launch-store/read--schedule data) 'due) version) launch/timers)))))

(define-function launch/earlier (a b)
  (if (= (second a) (second b)) (< (third a) (third b)) (< (second a) (second b))))

(define-function launch/next-time ()
  (let earliest nil
    (map launch/timers (function ((ref due version))
      (when (or (not earliest) (< due earliest)) (set earliest due))))
    (list (or earliest 'null))))
```

### Save or cancel a schedule

A new schedule starts pending. Only its owner can cancel it through chat
in the original room. Cancelling a series prevents future runs. A response
already in the queue has its own Stop command.

```rbel code=schedule-changes
(define-function launch/create-schedule (ref name target due instruction (optional interval))
  (launch-store/save--schedule launch/draft ref
    (record/create 'name name 'target target 'coworker 'assistant 'instruction instruction
                   'revision 1 'interval (when interval (rbel/integer/from-text interval)) 'due due 'status "pending")))

(define-function launch/cancellable? (data)
  (or (= "pending" (record/get data 'status))
      (and (record/get data 'interval)
           (contains? '("queued" "running") (record/get data 'status)))))

(define-function launch/cancel-chat (actor target key)
  (with (ref (cwr/create--ref launch/instance 'schedule (list actor key))
         data (launch/saved launch/draft ref))
    (if (and data (= target (record/get data 'target)) (launch/cancellable? data))
        (do (launch-store/save--schedule launch/draft ref (record/with data 'status "cancelled"))
            (list (append "Cancelled future runs of " key ".") ref))
        (list "No matching active schedule of yours in this conversation."))))
```

Save the chat confirmation and its schedule in one log batch. The original
request identifies the caller and room. Its message number supplies the
key, so a retry refers to the same schedule.

```rbel code=schedule-from-chat
(define-function launch/chat-schedule (job target plan)
  (with (actor (record/get job 'caller_ref)
         name (symbol-to-text actor)
         source (record/get job 'source_message_ref)
         original (cwr/read--resource launch/assistant source)
         posted (launch-store/posted-time original)
         key (append "chat:" (rbel/integer/to-text (third source)))
         ref (cwr/create--ref launch/instance 'schedule (list actor key))
         due (second plan)
         room (get (third target) (launch/directory)))
    ; Codex did not answer this turn. Keep both halves in public history,
    ; but never inject the already handled request as unanswered context.
    (launch-store/handled launch/draft source)
    (if (= "cancel" (first plan)) (launch/cancel-chat actor target (first (drop plan 2)))
        (not due) (list (first plan))
        (or (not posted) (<= due posted))
        (list "Nothing scheduled. That time has passed. Please specify a future time, for example 3 pm Eastern tomorrow.")
        (or (not (launch/allowed name target)) (launch/saved launch/draft ref))
        (list "I couldn't save a schedule in this conversation.")
        (do (launch/create-schedule ref name target due (first (drop plan 2)) (first (drop plan 3)))
            (list (append (if (drop plan 3) "Scheduled @assistant " "Scheduled @assistant for ") (first plan) " in " (second room)
                          " (conversation " (rbel/integer/to-text (third target)) "). Schedule " key "."
                          (if (drop plan 3) (append " To cancel, send @assistant cancel schedule " key ".") ""))
                  ref)))))
```

A direct host command supplies its own key. Reusing it to create a schedule
succeeds only if the destination, deadline and instruction still match.
A lookup leaves the timer alone.

```rbel code=schedule-command
(define-function launch/schedule (op name key text target due now)
  (with (member (launch/session name launch/sessions)
         actor (first (cwr/resolve--session member))
         ref (cwr/create--ref launch/instance 'schedule (list actor key))
         create (= op "schedule")
         data (launch/edit (function ()
           (let old (launch/saved launch/draft ref)
             (if old
                 (when (and (safe (cwr/read--resource member (record/get old 'target)))
                            (or (not create)
                                (and (= target (record/get old 'target)) (= due (record/get old 'due))
                                     (= text (record/get old 'instruction)))))
                   (if (and (= op "cancel-schedule") (launch/cancellable? old))
                       (launch-store/save--schedule launch/draft ref (record/with old 'status "cancelled"))
                       old))
                 (and create (> due now) (launch/allowed name target))
                 (launch/create-schedule ref name target due text))))))
    (if data
        (do (unless (= op "get-schedule") (launch/index ref))
            (list "schedule" key (record/get data 'status) (record/get data 'due)
              (third (record/get data 'target)) (record/get data 'instruction)
              (or (record/get data 'source) 'null) (or (record/get data 'reason) 'null)))
        (list "conflict" key))))
```

### Turn a deadline into a message

Check the deadline and access again inside the transaction. If access has
lapsed, record a skip. Otherwise save the message, response request and
schedule together. Each occurrence of a series gets its own request key
based on the scheduled time.

```rbel code=admit-schedule
(define-function launch/admit (ref now)
  (let data (launch/saved launch/draft ref)
    (when (and (= "pending" (record/get data 'status))
               (<= (record/get data 'due) now))
      (with (name (record/get data 'name) target (record/get data 'target))
        (if (not (launch/allowed name target))
            (do (launch-store/save--schedule launch/draft ref
                  (record/with data 'status "skipped" 'reason "destination or access unavailable")) nil)
            (with (slot (if (record/get data 'interval)
                       (append "interval:" (second (third ref)) ":"
                         (rbel/integer/to-text (record/get data 'due)))
                       (append "schedule:" (second (third ref))))
                   key (append name ":" slot)
                   writer launch/scheduler
                   grants (cwr/get--session-grants writer)
                   text (append "[Scheduled by " name " for @assistant] " (record/get data 'instruction))
                   joined (do (when (= target launch/thread)
                                (launch-store/separate--directory launch/draft target))
                              (launch-store/ensure--scheduler launch/draft target))
                   source (record/get (cwr/send--message writer target
                     (record/create 'send_id key 'text text) grants) 'message_ref)
                   work (cwr/request--invocation writer 'assistant 'respond_to--message
                     (record/create 'request_id key 'source_message_ref source) grants))
              (launch-store/stamp launch/draft source now nil nil ref)
              (launch-store/save--schedule launch/draft ref
                (record/with data 'status "queued" 'source (third source) 'response work))
              (list target source work)))))))
```

The log can retry the transaction. Update the in-memory queue and timer
index only after it commits so a retry cannot queue the same work twice.

```rbel code=wake
(define-function launch/wake (now)
  (let result nil
    (map (sort launch/timers launch/earlier) (function ((ref due version))
      (when (<= due now)
        (let admitted (launch/edit (function () (launch/admit ref now)))
          (launch/index ref)
          (when admitted
            (let (target source work) admitted
              (set launch/queue (append launch/queue (list work))
                   result (bel/cons (list (third target) (third source) (launch/deliver source)) result))))))))
    (reverse result)))
```

### List a member’s schedules

Pending schedules have timers. A series can also have a response in the
queue, so follow that response back to its schedule. Show only the
member’s own cancellable schedules in rooms they can still read.

```rbel code=list-schedules
(define-function launch/origin (work)
  (let source (record/get (launch/saved launch/instance work) 'source_message_ref)
    (record/get (cwr/read--resource launch/assistant source) 'schedule_ref)))

(define-function launch/schedules (name)
  (with (member (launch/session name launch/sessions)
         refs (append (map launch/timers first)
                (map launch/queue (function (work) (safe (launch/origin work)))))
         rows nil)
    (map refs (function (ref)
      (when (and ref (= name (symbol-to-text (first (third ref)))))
        (with (data (launch/saved launch/instance ref) target (record/get data 'target))
          (when (and (launch/cancellable? data) (safe (cwr/read--resource member target)))
            (bel/push (list (third target) (second (third ref)) (record/get data 'instruction)
                         (record/get data 'due) (or (record/get data 'interval) 0)
                         (record/get data 'status)) rows))))))
    rows))
```

### Keep the original cadence

Suppose an hourly run due at 3:17 finishes at 5:40. Skip the missed
slots and run again at 6:17. Even if the clock moves backwards, advance
at least one interval past the current deadline.

```rbel code=next-slot
(define-function launch/next-slot (data time)
  (with (step (record/get data 'interval)
         due (record/get data 'due)
         now (if (< time due) due time))
    (+ now (- step (mod (- now due) step)))))
```

Here the clock starts at 9:00. A job due every ten minutes finishes at 9:23.
The next deadline is 9:30, or 1,800,000 milliseconds after 9:00.
In the second case the clock reads 9:09:50 when the 9:10 run finishes.
The next deadline is still 9:20.

```rbel example=missed-slots
(let step (rbel/integer/from-text "600000")
  (rbel/integer/to-text
    (launch/next-slot (record/create 'due 0 'interval step) (rbel/integer/from-text "1380000"))))
=> "1800000"

(let step (rbel/integer/from-text "600000")
  (rbel/integer/to-text
    (launch/next-slot (record/create 'due step 'interval step) (rbel/integer/from-text "590000"))))
=> "1200000"
```

The [interval test](test_interval.rbel.md) follows the hourly example
through a restart. When a reply commits, return the schedule reference
only if the host needs to set another timer. A cancelled series stays
cancelled even if its last response finishes later.

```rbel code=mark-schedule
(define-function launch/mark (work status (optional time))
  (let ref (launch/origin work)
    (when ref
      (with (data (launch/saved launch/draft ref) previous (record/get data 'status)
             repeat? (and time (record/get data 'interval)))
        (unless (or (= status previous) (= previous "cancelled"))
          (launch-store/save--schedule launch/draft ref
            (if repeat?
                (record/with data 'status "pending" 'source nil 'response nil
                  'due (launch/next-slot data time))
                (= status "skipped")
                (record/with data 'status status 'reason "destination or access unavailable")
                (record/with data 'status status)))
          (when repeat? ref))))))
```

### Check access when a worker is free

Before starting a queued response, check that the room is still open,
the member can still request a response and the assistant can still reply.
If any access check fails, the executor skips the response and keeps the
source out of future assistant context.

```rbel code=start-scheduled
(define-function launch/skip (work)
  (let job (launch/saved launch/instance work)
    (launch/edit (function ()
      (cwr/fail--unfinished-response launch/draft 'assistant work)
      (launch/mark work "skipped")))
    (set launch/queue (filter launch/queue (function (ref) (not (= ref work))))
         launch/stopped (bel/cons
           (list (third (record/get job 'conversation_ref))
                        (third (record/get job 'source_message_ref))
                        (launch/owner job) "") launch/stopped))
    nil))

(define-function launch/start-scheduled (key)
  (let work (find launch/queue (function (ref) (= key (to-text ref))))
    (let data (launch/saved launch/instance (launch/origin work))
      (if (launch/allowed (record/get data 'name) (record/get data 'target))
          (do (launch/edit (function () (launch/mark work "running"))) '(t))
          (launch/skip work)))))
```

## Route a host command

The store greets the host with `(ready)`. Each command starts with the
operation name. Read it as data, without evaluating the form.

```rbel code=commands
(define-function launch/command (line)
  (rbel/capability "read-call" line))
; Work updates are for room readers, never input to later assistant turns.
(define-function launch/shared-data (actor ref audience)
  (let row (safe (cwr/read--record launch/instance actor ref
                   (first (cwr/get--graph-state launch/instance))))
    (when (and row (or (not audience)
                       (all? audience (function (person) (contains? (third row) person)))))
      (third (rest row)))))
(define-function launch/provider-history? (actor ref audience)
  (and (not (find launch/stopped (function (row) (= (second row) (third ref)))))
       (let data (launch/shared-data actor ref audience)
         (and data (not (record/get data 'handled_locally))))))

```

A resumed thread receives missed messages its own coworker can read.
A replacement thread replays only messages every current participant
can read. Check the parent and branch source against all current participants
on every turn, even when the session has already replayed its history.

```rbel code=undelivered
(def launch/undelivered (target through source mode coworker)
  (with (actor (text-to-symbol (or coworker "assistant"))
         reader (launch/reader actor)
         input (function (ref) (take (launch/read reader ref) 7))
         thread (cwr/read--resource reader target)
         ; Scheduler is a delivery identity and never receives provider context.
         participants (filter (record/get thread 'participants)
                        (function (member) (not (identical? member 'scheduler))))
         audience (when (= mode "upgrade") participants)
         checkpoint (first (cwr/get--graph-state launch/instance))
         current (when (> source 0)
                   (cwr/read--record launch/instance actor
                     (cwr/create--ref launch/instance 'message source) checkpoint))
         refs (record/get thread 'message_refs)
         directory (launch/directory)
         row (get (third target) directory)
         metadata (when row (cwr/read--conversation-metadata reader participants row))
         parent-id (record/get metadata 'parent)
         parent (when (and parent-id (> parent-id 0)
                           (launch/shared-data actor
                             (cwr/create--ref launch/instance 'conversation parent-id) participants))
                  (get parent-id directory))
         origin (record/get metadata 'source)
         readable (when (and parent (> origin 0))
                    (let ref (cwr/create--ref launch/instance 'message origin)
                      (when (launch/provider-history? actor ref participants) ref))))
    (let fresh (filter refs (function (ref)
                   (and (> (third ref) through) (or (= source 0) (< (third ref) source))
                        (launch/provider-history? actor ref audience))))
      (let settings (cwr/session-settings reader)
        (list (record/get settings 'instructions)
          (or (map fresh input) 'empty-list)
          ; The scheduled input names its requester. Public history keeps Scheduler as author.
          (if current
              (with (question (input (cwr/create--ref launch/instance 'message source))
                     schedule (record/get (third (rest current)) 'schedule_ref))
                (if schedule (prepend (rest question) (symbol-to-text (first (third schedule)))) question))
              'empty-list)
          (or (when (and (= through 0) readable) (safe (input readable))) 'empty-list)
          (or (record/get (record/get settings 'preferences) 'model) 'null)
          (if current (second current) 0)
          (if current
              (list (second row)
                    (if (record/get (third (rest current)) 'schedule_ref) "schedule" "mention")
                    (if parent (list parent-id (second parent) (if readable origin 0)) 'empty-list)
                    (record/get metadata 'summary ""))
              'empty-list))))))
```

## Find and edit coworkers

Refresh the roster before listing public references and action names.
Other sessions can register coworkers while the connection stays open.

```rbel code=roster
(define-function launch/list-coworkers (name)
  (let session (launch/session name launch/sessions)
    (launch/sync)
    (map (cwr/list--coworkers session)
        (function ((ref actions))
          (record/create "actions" (or (map actions symbol-to-text) 'empty-list)
                         "ref" (symbol-to-text ref))))))
```

The host supplies the authenticated member and checks the edit fields.
A retry uses that member’s original receipt even after a restart.
Translate the Desktop field names into the settings CWR uses.

```rbel code=coworker-changes
(define-function launch/changes (fields)
  (unless (record? fields) (error 'invalid-edit))
  (append (when (get "default" fields)
            (record/create 'default_integration (text-to-symbol (record/get fields "default"))))
          (when (get "model" fields) (record/create 'model (record/get fields "model")))
          (when (get "instructions" fields) (record/create 'instructions (record/get fields "instructions")))))

(define-function launch/change-coworker (op name key ref payload)
  (with (writer (launch/session name launch/writers)
         target (text-to-symbol ref)
         duplicate (= op "duplicate-coworker"))
    (launch/edit (function ()
      (try result
        (if duplicate (cwr/duplicate--coworker writer target (text-to-symbol payload) key)
            (cwr/edit--coworker writer target (launch/changes payload) key))
        (if (contains? '(duplicate-coworker reserved-coworker unknown-coworker unknown-integration
                         request-id-conflict permission-denied invalid-edit unregistered-action-code
                         invalid-coworker invalid-graph-configuration) result)
            (list "conflict" key (symbol-to-text result))
            (error result))
        (list (if duplicate "coworker-created" "coworker-edited")
              key (record/create "ref" (symbol-to-text result))))))))
```

## Invite a coworker

The member supplies a conversation and a coworker name. Save the
invitation with any directory change. Rejecting a request discards
the whole draft. The same request ID returns the original receipt.

```rbel code=invitation
(def launch/invite--coworker (name key text target)
  (let writer (launch/session name launch/writers)
    (try result
      (launch/edit (function ()
        (when (= target launch/thread)
          (launch-store/separate--directory launch/draft target))
        (cwr/invite--coworker writer target (text-to-symbol text) key)))
      (if (contains? '(invalid-recipient request-id-conflict permission-denied) result)
          (list "conflict" key (symbol-to-text result)) (error result))
      (list "coworker-invited" key text (third target)))))
```

## Run a member's personal action

The authenticated writer identifies the actor. Send the request to that
actor’s personal route and read the result as the writer. When an
assistant acts during a turn, keep the parent invocation on the request.

```rbel code=personal-action
(define-function launch/run-personal (name writer action key input parent)
  (with (actor (first (cwr/resolve--session writer))
         route (launch/route actor)
         request (append (record/create 'request_id key 'input input 'required_execution_integration_ref route)
                         (when parent (list (list 'parent_invocation_ref parent))))
         invocation (cwr/request--invocation writer actor action request (list route))
         executor (launch/session name launch/executors)
         outcome (cwr/run--invocation executor invocation (list route)))
    (record/get (cwr/read--resource writer outcome) 'result)))
```

### Read or record an observation

A message ID alone asks for the current version and its grades. To add a
grade, send the version, score and optional reason too. The grade stores
its own receipt. Check for an exact retry before rejecting a stale version
so someone who lost the reply can still recover it.

```rbel code=observe
(define-function launch/observation-row (ref data)
  (list (launch/ref ref) (symbol-to-text (record/get data 'grader_ref))
        (record/get data 'version_ref) (record/get data 'score)
        (or (record/get data 'reason) 'null)))

(define-function launch/observe (name key target payload enabled (optional parent))
  (with ((id . args) payload
         assistant (and enabled (= name "assistant"))
         reader (if assistant launch/assistant (launch/session name launch/sessions))
         writer (if assistant launch/responder (launch/session name launch/writers))
         actor (first (cwr/resolve--session reader))
         ref (cwr/create--ref launch/instance 'message id)
         visible (launch/session-visible reader target))
    (unless (contains? visible ref) (error 'hidden))
    (with (state (cwr/get--graph-state launch/instance)
           current (cwr/read--record launch/instance actor ref (first state))
           version (second current))
      (if (not args)
          (list "observations" key version (launch/read reader ref)
            (or (map (third current) symbol-to-text) 'empty-list)
            (or (map (cwr/list--grades reader ref)
              (function (g) (launch/observation-row (record/get g 'grade_ref) g))) 'empty-list))
          (with ((at score reason) args
                 note (unless (identical? reason 'null) reason)
                 request (list key target)
                 old (find (second state) (function ((r v readers data))
                   (and (pair? r) (pair? (rest r)) (identical? (second r) 'grade)
                        (identical? actor (record/get data 'grader_ref))
                        (record/get data 'observation_request) (= key (first (record/get data 'observation_request)))))))
            (if old
                (let (r v readers data) old
                  (if (and (= request (record/get data 'observation_request))
                           (= ref (record/get data 'subject_ref))
                           (= at (record/get data 'version_ref))
                           (= score (record/get data 'score)) (= note (record/get data 'reason)))
                      (do (cwr/read--record launch/instance actor ref at)
                          (list "observed" key (launch/observation-row r data)))
                      (list "observation-error" key "request-id-conflict")))
                (not (= at version)) (list "observation-error" key "stale")
                (with (input (record/create 'subject_ref ref 'version_ref at 'score score 'reason note 'request request)
                       result (launch/run-personal name writer 'observe--resource key input parent)
                       saved (or (record/get result 'grade_ref) (error 'missing-grade)))
                  (list "observed" key
                        (launch/observation-row saved (cwr/read--resource writer saved))))))))))
```

### Rebuild reaction history

Return the author and emoji for each reaction a member can see. An older
room may have reactions without a per-message index. In that case read
each visible post in the room.

```rbel code=reaction-history
(define-function launch/reaction-entries (writer source)
  (map (cwr/list--reactions writer source)
    (function (data)
      (list (symbol-to-text (record/get data 'author_ref))
            (record/get (record/get data 'reaction) 'emoji)))))

(define-function launch/room-reactions (writer n)
  (with (target (cwr/create--ref launch/instance 'conversation n)
         thread (cwr/read--resource writer target)
         index (get 'reactions_by_message thread)
         visible (when (record/get thread 'reaction_refs)
                   (launch/session-visible writer target)))
    (or (filter (map visible (function (source)
      (when (or (not index) (get source (second index)))
        (try entries (launch/reaction-entries writer source)
          (unless (contains? '(resource-unavailable unknown-resource permission-denied inaccessible-resource) entries)
            (error entries))
          (when entries
            (list "reaction-state" n (third source) entries))))))
      (function (item) item)) 'empty-list)))

(define-function launch/reaction-history (name)
  (let writer (launch/session name launch/writers)
    (map (launch/directory)
      (function (row) (launch/room-reactions writer (first row))))))
```

Check that the message is visible in the requested room even on a retry.
A message ID alone reads the reactions. Adding an operation and emoji
runs the action and returns its checkpoint.

```rbel code=reactions
(define-function launch/reactions (name key target payload (optional parent))
  (with ((raw-id . args) payload
         source (cwr/create--ref launch/instance 'message raw-id)
         writer (if parent launch/responder (launch/session name launch/writers)))
    (unless (and (contains? (launch/session-visible writer target) source)
                 (= target (record/get (cwr/read--resource writer source) 'conversation_ref)))
      (error 'hidden))
    (if (not args)
        (list "reactions" key (or (launch/reaction-entries writer source) 'empty-list))
        (with (input (record/create 'subject_ref source 'conversation_ref target
                       'operation (first args) 'emoji (second args))
               result (launch/run-personal name writer 'react--message key input parent)
               checkpoint (record/get result 'checkpoint_ref))
          (unless checkpoint (error 'permission-denied))
          (list "reacted" key checkpoint)))))
```

## Offer personal actions for the active mention

Check each grant separately. A worker can still make an observation when
it cannot react. Use the same offers to authorize calls by address.

```rbel code=personal-offers
(define-function launch/available-contract (action)
  (when (safe (cwr/authorize--operation launch/assistant action (cwr/get--session-grants launch/assistant)))
    (cwr/get--action-contract launch/instance (first (cwr/resolve--session launch/assistant)) action)))

(define-function launch/offer-observation (offered contract source version)
  (record/create
    "address" offered
    "description" (append (record/get contract 'description)
      " Only when explicitly asked. Supply integer score and optional string reason. The active message and version are bound by the host.")
    "input" '(("score" (("type" "integer") ("minimum" -3) ("maximum" 3) ("required" t)))
              ("reason" (("type" "string") ("maxLength" 2000))))
    "output" '(("grade_ref" "resource") ("version_ref" "integer"))
    "progress" 'null "message" source "version" version))

(define-function launch/offer-reaction (reaction-address reaction-contract source version)
  (record/create
    "address" reaction-address
    "description" (record/get reaction-contract 'description)
    "input" '(("operation" (("type" "string") ("enum" ("add" "remove")) ("required" t)))
              ("emoji" (("type" "string") ("required" t))))
    "output" '(("checkpoint_ref" "integer"))
    "progress" 'null "message" source "version" version))
```

The host checks that Codex supplied an input object and passes its
fields as an RBel record. Each call belongs to a pending mention.
Each reaction has a call ID so a worker can add and remove an emoji
during the same turn.

```rbel code=worker-action
(define-function launch/worker-reaction (actor source version fields call key target parent)
  (with (op (record/get fields "operation") emoji (record/get fields "emoji"))
    (if (not (= version (second (cwr/read--record launch/instance actor
                      (cwr/create--ref launch/instance 'message source)
                      (first (cwr/get--graph-state launch/instance))))))
        '(409 "stale")
        (not (and call (string? call)
                  (= 2 (length fields)) (contains? '("add" "remove") op)
                  emoji (string? emoji) (<= (length emoji) 64)))
        '(400 "invalid-input")
        (let result (launch/reactions "assistant" (append key "-" call) target
                      (list source op emoji) parent)
          (list 200 (record/create "checkpoint_ref" (third result)))))))

(define-function launch/worker-observation (source version fields key target parent)
  (with (score (record/get fields "score")
         reason (or (record/get fields "reason") 'null))
    (if (not (and (= (length fields) (if (get "reason" fields) 2 1))
                 (contains? '(-3 -2 -1 0 1 2 3) score)
                 (or (identical? reason 'null)
                     (and reason (string? reason) (not (> (length reason) 2000))))))
        '(400 "invalid-input")
        (let response (launch/observe "assistant" key target
                        (list source version score reason) t parent)
          (if (= "observed" (first response))
              (let (grade grader reviewed-version . details) (third response)
                (list 200 (record/create "grade_ref" grade "version_ref" reviewed-version)))
              (list 409 (third response)))))))

(define-function launch/worker-action (target payload)
  (with ((source version address input . calls) payload
         actor (first (cwr/resolve--session launch/assistant))
         parent (find launch/queue (function (ref)
           (let turn (launch/saved launch/instance ref)
             (and (identical? actor (record/get turn 'executor_ref))
                  (identical? (record/get turn 'state) 'pending)
                  (= (record/get turn 'source_message_ref)
                     (cwr/create--ref launch/instance 'message source))))))
         reaction-address (append "@" (symbol-to-text actor) "--react--message")
         reaction (launch/available-contract 'react--message)
         offered (append "@" (symbol-to-text actor) "--observe--resource")
         observation (launch/available-contract 'observe--resource)
         room (third target)
         key (append "source-" (to-text room) "-" (to-text source)))
    (unless (and parent
                 (contains? (launch/session-visible launch/assistant target)
                            (cwr/create--ref launch/instance 'message source)))
      (error 'permission-denied))
    (if (identical? address 'null)
        (list 200 (or (append
          (when observation (list (launch/offer-observation offered observation source version)))
          (when reaction (list (launch/offer-reaction reaction-address reaction source version)))) 'empty-list))
        (and reaction (= address reaction-address))
        (if (record? input)
            (launch/worker-reaction actor source version input (first calls) key target parent)
            '(400 "invalid-input"))
        (and observation (= address offered))
        (if (record? input)
            (launch/worker-observation source version input key target parent)
            '(400 "invalid-input"))
        '(403 "unavailable"))))
```

## Find the conversation that asked the question

The host looks up the pending job to identify the request and its
audience. Pass only the number, title, parent and source from each directory entry.
Listing conversations can start without any fields. The private pipe
carries that empty record as `empty-list`.

```rbel code=discovery
(define-function launch/discover (key name args target)
  (with (fields (unless (identical? args 'empty-list) args)
         work (find launch/queue (function (ref) (= key (to-text ref)))))
    (when (and work (record? fields))
      (let data (launch/saved launch/instance work)
        (when (and (identical? 'pending (record/get data 'state))
                   (= target (record/get data 'conversation_ref)))
          (cwr/discover--conversations (launch/reader (record/get data 'executor_ref)) target (record/get data 'source_message_ref)
            (map (launch/directory) (function (row) (take row 4))) name fields))))))

```

## Dispatch the command

The host supplies the authenticated member. Named fields keep a message
ID distinct from a conversation ID even when their order changes.
Reject missing or extra fields before looking up a session or writing.

```rbel code=reading
(define-function launch/named-command (op args)
  (let (fields . extra) args
    (unless (and (not extra) (record? fields)) (error 'invalid-command))
    (with (member (record/get fields "member")
           conversation (record/get fields "conversation")
           message (record/get fields "message")
           page (= op "history-page")
           offset (record/get fields "offset")
           needs-message (contains? '("read-through" "stop") op))
      (unless (and (= (length fields) (if (= op "stop") 4 (or needs-message page) 3 2))
                   (or (not page) (and (integer? offset) (or (= offset 0) (> offset 0))))
                   (string? member) member
                   (integer? conversation) (> conversation 0)
                   (or (not needs-message) (and (integer? message) (> message 0))))
        (error 'invalid-command))
      (if (or page (= op "history"))
          (launch/history member (cwr/create--ref launch/instance 'conversation conversation)
                          (when page offset))
          (= op "stop")
          (let receipt (record/get fields "receipt")
            (unless (and (string? receipt) receipt) (error 'invalid-command))
            (launch/stop member (cwr/create--ref launch/instance 'conversation conversation) message receipt))
          (list (launch/position member conversation message))))))
```

### Report action failures to the caller

A missing message and a hidden one look the same to the caller. Translate
those failures to `denied` and let unexpected errors propagate. Workers
receive a status code. Members receive the operation and request key so
they can match the error to the action.

```rbel code=action-commands
(define-function launch/access-denied? (reason)
  (contains? '(hidden resource-unavailable unknown-resource permission-denied inaccessible-resource) reason))

(define-function launch/worker-command (target text)
  (launch/edit (function ()
    (try result (launch/worker-action target text)
      (if (identical? result 'request-id-conflict) '(409 "request-id-conflict")
          (launch/access-denied? result)
          '(403 "denied") (error result))
      result))))

(define-function launch/reaction-command (name key target text)
  (launch/edit (function ()
    (try result (launch/reactions name key target text)
      (if (identical? result 'request-id-conflict) (list "reaction-error" key "request-id-conflict")
          (launch/access-denied? result)
          (list "reaction-error" key "denied") (error result))
      result))))

(define-function launch/observation-access (name target text)
  (try row (let reader (launch/session name launch/sessions)
             (let ref (cwr/create--ref launch/instance 'message text)
               (when (contains? (launch/session-visible reader target) ref)
                 (cwr/read--resource reader ref))))
    (if (launch/access-denied? row)
        '("denied") (error row))
    (if row '("visible") '("denied"))))

(define-function launch/observation-command (name key target text enabled)
  (launch/edit (function ()
    (try result (launch/observe name key target text enabled)
      (if (launch/access-denied? result)
          (list "observation-error" key "denied") (error result))
      result))))
```

### Send to an open conversation

Both `send` and `ask` need an open room. Only `ask` selects a recipient.
An omitted recipient means the room assistant.

```rbel code=send-command
(define-function launch/send-command (op name key text n target extra)
  (let row (get n (launch/directory))
    (if (and row (= "open" (third (drop row 2))))
      (let recipient (when (= op "ask") (text-to-symbol (or (first (drop extra 3)) "assistant")))
        (launch/send name key text recipient target (second extra)
                     (when (pair? (third extra)) (third extra))))
      '("conflict"))))
```

### Show pending and stopped responses

A member can see a response in these lists only while they can see its
source message. Check each source against its own conversation.

```rbel code=visible-work
(define-function launch/visible-pending (name)
  (filter (map launch/queue (function (ref)
    (with (data (launch/saved launch/instance ref)
           room (record/get data 'conversation_ref)
           source (record/get data 'source_message_ref))
      (when (contains? (launch/visible name room) source)
        (list (third room) (third source))))))
    (function (row) row)))

(define-function launch/visible-stops (name)
  (filter launch/stopped (function ((thread source who receipt))
    (contains? (launch/visible name (cwr/create--ref launch/instance 'conversation thread))
               (cwr/create--ref launch/instance 'message source)))))
```

### Route positional commands

The remaining commands share positional slots. For a send, the first
four values are the operation, sender, request key and text. The next
value selects the conversation and defaults to room 1.

```rbel code=positional
(define-function launch/positional (args enabled)
  (let (op name key text . extra) (append args '(nil nil nil nil))
    (with (n (or (first extra) 1)
           target (cwr/create--ref launch/instance 'conversation n))
    (if (= op "conversation-metadata")
        (launch/edit (function () (launch/metadata name key target text (second extra))))
        (= op "conversation-intent")
        (launch/edit (function () (launch/intent name key target text (second extra))))
        (and enabled (= op "worker-action"))
        (launch/worker-command target text)
        (= op "reactions")
        (launch/reaction-command name key target text)
        (= op "observation-access")
        (launch/observation-access name target text)
        (= op "observations")
        (launch/observation-command name key target text enabled)
        (= op "log-position") (list (launch/sync))
        (and enabled (= op "start-scheduled")) (launch/start-scheduled name)
        (and enabled (= op "schedules")) (launch/schedules name)
        (and enabled (= op "next-time")) (launch/next-time)
        (and enabled (= op "wake")) (launch/wake name)
        (and enabled (contains? '("schedule" "get-schedule" "cancel-schedule") op))
        (launch/schedule op name key text target (second extra) (third extra))
        (= op "invite-coworker")
        (if (and enabled (get n (launch/directory)))
            (launch/invite--coworker name key text target)
            (list "conflict" key "invalid-conversation"))
        (= op "list-coworkers") (launch/list-coworkers name)
        (contains? '("duplicate-coworker" "edit-coworker") op)
        (launch/change-coworker op name key text (first extra))
        (= op "directory") (map (launch/directory) launch/public)
        (= op "member-row") (launch/member-row name key)
        (= op "catalog-read")
        (map (launch/directory) (function (row) (launch/member-row name (launch/history-row row))))
        (= op "reaction-history") (launch/reaction-history name)
        (= op "desktop-catalog")
        (list (append (list "capabilities-v1" "conversation-metadata-v1" "conversation-intent-v1" "observations-v1" "observation-stream-v1" "reactions-v1" "reaction-stream-v1" "attach" "create-channel" "create" "rename" "archive"
                             "list-coworkers" "duplicate-coworker" "edit-coworker"
                             "rbel-list-coworkers" "rbel-duplicate-coworker")
                             (when enabled '("invite-coworker" "schedule-clock-v1")))
                     (launch/catalog name))
        (= op "catalog") (launch/catalog)
        (= op "create-channel") (launch/public (launch/create name key text 0 0 nil))
        (or (= op "create") (= op "ensure-branch"))
        (launch/public (launch/create name key text n (second extra) (= op "ensure-branch")))
        (= op "rename") (launch/public (launch/update-branch n text nil))
        (= op "archive") (launch/public (launch/update-branch n nil "archived"))
        (= op "restore") (launch/public (launch/update-branch n nil "open"))
        (and enabled (= op "discover"))
        (or (safe (launch/discover name key text target)) 'null)
        (and enabled (= op "undelivered"))
        (launch/undelivered target name key text (second extra))
        (= op "positions")
        (map (launch/directory) (function ((room . metadata))
          (list room (launch/position name room nil))))
        (= op "lookup-send")
        (or (launch/receipt name key text target (when (pair? (third extra)) (third extra)))
            '("maintenance"))
        (= op "files")
        (let ref (cwr/create--ref launch/instance 'message key)
          (safe
            (when (and (get n (launch/directory)) (contains? (launch/visible name target) ref))
              (launch-store/message-files (cwr/read--resource (launch/session name launch/sessions) ref)))))
        (or (= op "send") (and enabled (= op "ask")))
        (launch/send-command op name key text n target extra)
        (and enabled (= op "next")) (if launch/queue '(t) nil)
        (and enabled (= op "pending"))
        (launch/visible-pending name)
        (and enabled (= op "stops"))
        (launch/visible-stops name)
        (and enabled (= op "job-count")) (list (length launch/queue))
        (and enabled (= op "jobs"))
        (map launch/queue (function (work)
          (if (= name "worker") (launch/job work) (take (launch/job work) 5))))
        (and enabled (= op "chat-schedule"))
        (if (launch/can-reply) (launch/reply name nil text nil nil key)
            (launch/skip (find launch/queue (function (ref) (= name (to-text ref))))))
        (and enabled (= op "reply")) (launch/reply name key text (second extra) (third extra))
        (error 'invalid-command)))))
```

The operation selects the named or positional form. For discovery, the
host sends the job key, tool name, arguments and conversation number.
The store sends an empty list for no matches and null for no continuation.
An empty page can still have a cursor. A rejected request returns null
in place of the entire page.

```rbel code=dispatch
(define-function launch/discovery-reply (page)
  (if (identical? page 'null) page
      (record/with page
        "results" (or (record/get page "results") 'empty-list)
        "next" (or (record/get page "next") 'null))))

(define-function launch/request (args enabled)
  (if (or (contains? '("read-through" "read-position" "history" "history-page") (first args))
          (and enabled (= (first args) "stop")))
      (launch/named-command (first args) (rest args))
      (launch/positional args enabled)))
```

## Write the reply

A handler returns ordinary lists. An empty history needs no values,
so the writer sends `(messages)`. Within a message, `empty-list` tells
the writer to send `()` for missing files and `""` means empty text.

```rbel example=empty-history
(rbel/capability "write-call" '("messages"))
=> "(messages)"
```

```rbel code=write-reply
(define-function launch/write (operation values)
  (let kind (if (= operation "history") "messages"
                (= operation "catalog-read") "conversations"
                (= operation "read-through") "read-position"
                operation)
    (rbel/write-text (rbel/capability "write-call" (prepend values kind)) rbel/stdout))
  (rbel/write-text (list \lf) rbel/stdout))
```

## Open the graph before accepting work

The role selects the roster and determines whether the assistant can
respond. When enabled, the host recovers pending and stopped requests
before it announces that the graph is ready.

```rbel code=startup
(define-function project/open ((optional role nil) (optional cache))
  (set launch/people (if (identical? role 'protocol-prod) '(dan jose)
                         (identical? role 'protocol-eng) '(randall jose)
                         (identical? role 'launch) '(randall dan justin jose)
                         (identical? role 'team) '(randall dan justin) '(randall dan)))
  (let enabled (contains? '(assistant team launch protocol-prod protocol-eng) role)
    (launch/open enabled cache)
    (set launch/queue nil launch/timers nil)
    (when enabled (launch/recover))
    (launch/write "ready" nil)
    (bel/whilet line (rbel/read-line rbel/stdin)
      (let command (launch/command line)
        (let result (launch/request command enabled)
          (launch/write (first command)
            (if (= (first command) "discover") (list (launch/discovery-reply result)) result)))))))
```
