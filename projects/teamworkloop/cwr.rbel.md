# TeamWorkloop conversation host

The [chat host](chat.rbel.md) uses this graph to keep conversations
intact across restarts. Saving a request takes priority over starting
the assistant. If the worker stops, the host can recover the request.

The host authenticates people. CWR assigns authorship, checks reads and
commits the message and any response request together. Only the host can
drive the assistant session. The worker may restart between turns.

```rbel code=project
(namespace project)
(require "~@/pack.rbel.md")
(require "~@/directory.rbel.md")
(require "~@/intent.rbel.md")
```

The log host calls [`project/open`](test_project.rbel.md). The room state
stays private to this document. Define it first so the handlers share
the same bindings when the host opens the graph.

```rbel code=room-state
(set coordination-enabled nil room-members nil instance nil draft-graph nil sync nil edit nil first-conversation nil
     desktop-checkpoint nil desktop-catalogs nil desktop-positions nil
     member-sessions nil member-writers nil executors nil scheduler-session nil
     assistant-reader nil assistant-writer nil responder-sessions nil
     pending-work nil stopped-work nil timers nil watches nil)
```

## Coworker sessions

The host polls for pending work. Keep the assistant session name that
existing logs use, and give the worker the selected provider’s instructions.

```rbel code=queued-assistant
(define-function queue--assistant-replies (coworker)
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
(define-function personal-route (actor)
  (text-to-symbol (append (symbol-to-text actor) "/observe")))
```

### Check which messages a member can see

The session identifies the reader. A member who joined later sees
messages after the join point recorded in the conversation.

```rbel code=visibility
(define-function session-name (session) (symbol-to-text (first (cwr/resolve--session session))))
(define-function member-session (name sessions)
  (or (find sessions (function (s) (= name (session-name s)))) (error 'unknown-person)))

(define-function thread-messages (name thread)
  (with (refs (record/get thread 'message_refs)
          since (if (= name "justin") (record/get thread 'justin-joined)
                    (= name "jose") (record/get thread 'jose-joined)))
    (if since (filter refs (function (ref) (> (third ref) since))) refs)))

(define-function session-messages (session target)
  (thread-messages (session-name session) (cwr/read--adapter-resource session target)))

(define-function visible-messages (name target)
  (session-messages (member-session name member-sessions) target))
```

### Grade the version a member saw

If a message changes while someone is scoring it, the score could describe
the wrong text. Check the caller, visibility and current version before
saving the grade. Return both the grade and the version it describes.

```rbel code=grades
(define-function save--grade (session invocation input)
  (with (actor (first (cwr/resolve--session session))
         data (cwr/read--adapter-resource session invocation)
         subject (record/get input 'subject_ref)
         version (record/get input 'version_ref))
    (unless (and (identical? actor (record/get data 'caller_ref))
                 (contains? (session-messages session (second (record/get input 'request))) subject)
                 (= version (record/get (cwr/read--adapter-version session subject 'latest
                               (cwr/get--session-grants session)) 'version_ref)))
      (error 'permission-denied))
    (let grade (cwr/grade--resource session subject (record/get input 'score)
                 (record/get input 'reason) nil version (record/get input 'request))
      (record/create 'grade_ref grade 'version_ref version))))

(set observation-contract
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
(set reaction-spec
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

(define-function save--reaction (session invocation input)
  (with (actor (first (cwr/resolve--session session))
         data (cwr/read--adapter-resource session invocation)
         source (record/get input 'subject_ref)
         target (record/get input 'conversation_ref)
         action (if (= "add" (record/get input 'operation)) cwr/add--reaction cwr/remove--reaction))
    (unless (and (identical? actor (record/get data 'caller_ref))
                 (contains? (session-messages session target) source))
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
(define-function install--personal-actions (w)
  (with (route (personal-route (record/get w 'ref))
         installed (record/get w 'actions)
         missing (filter (list (list 'observe--resource observation-contract save--grade)
                               (list 'react--message reaction-spec save--reaction))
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
answer requests. Only the coordination profile also grants Assistant
creation, sending and invocation, gated by the scope checks below.

```rbel code=room-grants
(define-function create--graph (enabled)
  (with (declared (teamworkloop/pack room-members enabled coordination-enabled)
          base (if enabled
                 (record/with declared 'coworkers
                   (map (record/get declared 'coworkers)
                     (function (w) (if (identical? 'assistant (record/get w 'ref)) (queue--assistant-replies w) w))))
                 declared)
          members (append room-members (when enabled '(assistant)))
          pack (record/with base 'coworkers (append (map (record/get base 'coworkers) install--personal-actions)
                               (when enabled (list teamworkloop/scheduler)))
                 'capabilities (append (record/get base 'capabilities) '(observe--resource react--message add-reaction remove-reaction)
                     (unless enabled '(execute--invocation complete--invocation))))
          access (append '(send-message read-resource) (when enabled '(respond_to--message)))
          setup (record/create 'ref 'launch 'runtime_ref 'local 'parameters nil
                  'upgrade_coworkers (map members (function (a)
                    (list a install--personal-actions)))
                  'action_code (record/create 'observe--resource (list observation-contract save--grade)
                                   'react--message (list reaction-spec save--reaction))
                  ; These rooms have a defined sequence of add_member upgrades.
                  'reserved_coworker_refs (when enabled
                    (if (= room-members '(randall dan)) '(justin jose)
                        (= room-members '(randall dan justin)) '(jose)))
                  'grants (append
                            (map members (function (a) (list (personal-route a) a
                              '(observe--resource react--message add-reaction remove-reaction execute--invocation complete--invocation))))
                            (list (list 'host (first room-members) (prepend access 'create--conversation))
                                        (list 'guest (second room-members) access))
                            (when (contains? room-members 'justin) (list (list 'design 'justin access)))
                            (when (contains? (drop room-members 2) 'jose) (list (list 'jose 'jose access)))
                            (when coordination-enabled '((coordination assistant (send-message respond_to--message create--conversation))))
                            (when enabled '((delivery scheduler (send-message respond_to--message))
                                            (worker assistant (read-resource reply_to--message
                                                execute--invocation complete--invocation)))))
                  'execution_grants (append (map members (function (a)
                    (list (list a (personal-route a)) (list (personal-route a)))))
                    (when enabled '(((assistant assistant) (worker)))))))
    (cwr/create--graph pack (first room-members) setup
      (list '(rbel-session session nil)
            (list 'cwr/adapters/software 'action
              (function (handler session invocation input) (handler session invocation input)))))))
```

Readers use the committed graph. Writers and action executors use a draft
so their changes can commit together. Create the first conversation only
when the log is empty.

```rbel code=open-sessions
(define-function log-revision (enabled)
  (let revision (if (= room-members '(dan jose)) "protocol-prod-v1"
                       (= room-members '(randall jose)) "protocol-eng-v1"
                       (contains? room-members 'jose) "launch-v4"
                       (contains? room-members 'justin) "launch-v3"
                       enabled "launch-v2" "launch-v1")
    (if coordination-enabled (append revision "-coordination-v1") revision)))

(define-function open--sessions (enabled (optional cache))
  (with (graph (create--graph enabled)
          draft (list (first graph) (list (cwr/get--graph-state graph)))
          shared (graph-log/shared graph draft "log" (log-revision enabled) cache))
    (set draft-graph draft instance graph desktop-checkpoint nil desktop-catalogs nil desktop-positions nil
         sync (first shared) edit (third shared)
         first-conversation (cwr/create--ref graph 'conversation 1)
         member-sessions (map room-members (function (name) (cwr/open--session graph name)))
         member-writers (map room-members (function (name) (cwr/open--session draft name))))
    (set executors (map (append room-members (when enabled '(assistant)))
      (function (a) (cwr/open--session draft a (personal-route a)))))
    (when enabled
      (set scheduler-session (cwr/open--session draft 'scheduler)
           assistant-reader (cwr/open--session graph 'assistant)
           assistant-writer (cwr/open--session draft 'assistant)
           responder-sessions (list (list 'assistant assistant-reader assistant-writer))))
    (edit (function ()
      (when (= 0 (first (cwr/get--graph-state draft)))
        (cwr/create--conversation (first member-writers)
          (cwr/get--graph-resource-ref draft 'threads)))))))
```

## Read each message as its recipient

The host asks CWR what each reader can see. A reply can include a quote,
so the reader’s access also matters when looking up the original message.
Keep the stored fields together and add the reference, version and quote
for this read. The record stays in the store. Each caller selects the
fields it can send.

```rbel code=delivery
(define-function read-with (read-data ref message (optional version))
  (let source (record/get message 'reply_to_message_ref)
    (append (list (list 'message_ref ref)
                  (list 'version_ref version)
                  (list 'quote (when source (record/get (read-data source) 'text))))
            message)))

(define-function read--message (session ref)
  (read-with (function (key) (cwr/read--adapter-resource session key)) ref
             (cwr/read--adapter-resource session ref)))

(define-function read--message-version (reader ref)
  (let receipt (cwr/read--adapter-version reader ref 'latest (cwr/get--session-grants reader))
    (read-with (function (key) (cwr/read--adapter-resource reader key)) ref
               (record/get receipt 'data) (record/get receipt 'version_ref))))

```

## Deliver a message to Desktop

Desktop shows Scheduler as the author and includes the requester after
the version. Live deliveries and replay use the same fields. A message
in an observation can omit the version because the enclosing reply has it.

```rbel code=desktop-message
(define-function wire-ref (ref)
  (list (symbol-to-text (first ref)) (symbol-to-text (second ref)) (third ref)))

(define-function desktop-message (message)
  (with (author (record/get message 'author_ref)
         source (record/get message 'reply_to_message_ref)
         work (room-store/work-updates message)
         version (record/get message 'version_ref)
         schedule (record/get message 'schedule_ref))
    (append
      (list (symbol-to-text author) (record/get message 'text) (record/get message 'quote)
            (wire-ref (record/get message 'message_ref)) (if source (wire-ref source) 'empty-list)
            (or (room-store/posted-time message) 0) (or (room-store/message-files message) 'empty-list))
      (if (and schedule (identical? 'scheduler author))
          (list (or work 'null) (or version 'null) (symbol-to-text (first (third schedule))))
          version (list (or work 'null) version)
          work (list work)))))

; The map optimizer scans the callback's captured values for compact
; integers. During replay those values can include the entire graph.
; Some protocols keep one slot per room, even for an empty result.
; Only omit missing rows for a filtered projection.
(define-function replay-rows (items render (optional omit-missing nil))
  (let rows nil
    (while items
      (let row (render (first items))
        (when (or row (not omit-missing))
          (set rows (prepend rows row))))
      (set items (rest items)))
    (reverse rows)))

(define-function desktop-history (refs actor checkpoint)
  (with (read-row (function (key) (cwr/read--application instance actor key checkpoint))
         read-data (function (key) (first (drop (read-row key) 3))))
    (replay-rows refs (function (ref)
      (let row (read-row ref)
        (desktop-message (read-with read-data ref (first (drop row 3)) (second row))))))))

; Plan one bounded read at one checkpoint. Adjacent short rooms share
; authorization and a 32-message budget. Recheck each conversation, message
; and quoted source, and carry an offset only for the last unfinished room.
; Return the continuation directly from the scan. Only the first room
; inherits an offset. A partial final room heads the next turn.
(define-function history-scan (name rooms offset budget room-budget)
  (with (session (member-session name member-sessions)
         (actor graph) (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
         checkpoint (first (cwr/get--graph-state graph))
         pages nil)
    (unless (identical? graph instance) (error 'invalid-session))
    (while (and rooms (> room-budget 0) (> budget 0))
      (with (n (first rooms)
             target (cwr/create--ref graph 'conversation n)
             thread (third (rest (cwr/read--application graph actor target checkpoint)))
             refs (thread-messages (session-name session) thread)
             remaining (drop refs offset)
             page (take remaining budget)
             next (if (drop remaining budget) (+ offset budget) 0))
        (set pages (prepend pages (append (list n next) (desktop-history page actor checkpoint))))
        (set budget (if (> next 0) 0 (- budget (length page))))
        (set room-budget (- room-budget 1) offset next)
        (unless (> next 0) (set rooms (rest rooms)))))
    (prepend (reverse pages) (list (or rooms 'empty-list) offset))))

; Keep the original public page protocol for store callers.
(define-function history-pages (name rooms offset budget)
  (rest (history-scan name rooms offset budget 8)))

(define-function history-turn (member rooms offset mode)
  (if (= mode "recent")
      ; Offsets count only visible references. The extra boundary row lets
      ; Desktop verify continuity across independently authorized requests.
      (with (session (member-session member member-sessions)
             (actor graph) (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
             checkpoint (first (cwr/get--graph-state graph))
             n (first rooms))
        (unless (and (identical? graph instance) (not (rest rooms))) (error 'invalid-session))
        (with (target (cwr/create--ref graph 'conversation n)
               thread (third (rest (cwr/read--application graph actor target checkpoint)))
               refs (thread-messages (session-name session) thread)
               size (length refs)
               end (if (and (> offset 0) (<= offset size)) offset size)
               start (if (> end 32) (- end 32) 0)
               page (take (drop refs start) (- end start)))
          (list (list 'empty-list start)
                (append (list n 0) (desktop-history page actor checkpoint)))))
      (= mode "busy")
      (history-scan member rooms offset 8 2)
      (history-scan member rooms offset 32 8)))

(define-function message-history (name target)
  (with (session (member-session name member-sessions)
         (actor graph) (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
         checkpoint (first (cwr/get--graph-state graph)))
    (unless (identical? graph instance) (error 'invalid-session))
    (let thread (third (rest (cwr/read--application graph actor target checkpoint)))
      (desktop-history (thread-messages (session-name session) thread) actor checkpoint))))

(define-function deliver (ref)
  (map member-sessions
    (function (reader)
      (list (session-name reader) (desktop-message (read--message-version reader ref))))))
```

## Find the shared channel directory

A new graph starts with #general. Reading the catalog leaves the saved
directory alone, including channels created by earlier hosts.

Channels share a human roster. Each channel can invite its own responders. The [directory](directory.rbel.md)
records which channels the host can offer when someone joins.

```rbel code=directory
(define-function saved-data (graph ref)
  (let row (cwr/find--application graph ref (first (cwr/get--graph-state graph)))
    (when row
      (let data (first (drop row 3))
        (if (identical? (second ref) 'schedule) (room-store/read--schedule data) data)))))

(define-function directory-ref (graph)
  (or (record/get (saved-data graph first-conversation) 'directory_ref) first-conversation))

(define-function room-directory ()
  (with (reader (first member-sessions)
         thread (cwr/read--adapter-resource reader first-conversation)
         ref (record/get thread 'directory_ref))
    (or (record/get (if ref (cwr/read--adapter-resource reader ref) thread) 'directory)
        '((1 "#general" 0 0 "open" "" "")))))
```

The directory is shared, but an entry alone does not grant access. Build
each member’s replay list before sending titles or requesting history.
Keep unscoped maintenance reads in directory order.

```rbel code=member-directory
(define-function member-directory (name)
  (let rows (room-directory)
    (if name
        (with (session (member-session name member-sessions)
               (actor graph) (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
               checkpoint (first (cwr/get--graph-state graph)))
          (filter rows (function (row)
            (try result (cwr/read--application graph actor (cwr/create--ref graph 'conversation (first row)) checkpoint)
              (unless (identical? result 'resource-unavailable) (error result))
              t))))
        rows)))
```

## Read or edit Summary

Desktop supplies an authenticated member session. A coworker action supplies
the responder session after checking target participation. Read the current
revision inside the serialized edit. A negative expected revision selects
a read. Only the requesting connection receives the result.

```rbel code=metadata
(define-function conversation-metadata (session target text expected)
  (with (row (get (third target) (room-directory))
         data (and session row (cwr/read--conversation-metadata session nil row))
         current (record/get data 'revision))
    (if (not data) "denied"
        (< expected 0) data
        (not (= current expected)) "stale"
        (with (revision (+ current 1) editor (session-name session))
          (room-store/save--summary draft-graph target text revision editor)
          (record/with data 'summary text 'revision revision 'editor editor)))))

(define-function metadata-reply (name key target text expected)
  (let data (conversation-metadata (safe (member-session name member-sessions)) target text expected)
    (if (string? data) (list "conversation-metadata-error" key data)
        (list "conversation-metadata" key (third target) (record/get data 'title)
              (record/get data 'parent) (record/get data 'source)
              (record/get data 'summary) (record/get data 'revision) (record/get data 'editor) t))))
```

## Read or edit intent

Check current access before reading a snapshot with its own readers. Check
the conversation reference too, since checkpoint numbers are graph-wide.

```rbel code=intent
(define-function conversation-intent (session target request revision)
  (with (read? (= (first request) "read")
         pinned? (and read? (> revision 0))
         data (when (and session (get (third target) (room-directory)))
                (if pinned? (intent/read--snapshot session nil target revision)
                    (safe (cwr/read--adapter-resource session target))))
         current (if pinned? data (record/get data 'intent))
         rows (record/get current 'bullets)
         replace? (= "save" (first request)))
    (if (not data) "unavailable"
        read? (or current (record/create 'revision 0 'editor "" 'bullets nil))
        (not (= revision (record/get current 'revision 0))) "stale"
        (and replace? (not (all? (rest request) (function (row)
                        (or (= (first row) 0) (get (first row) rows))))))
        "unknown-bullet"
        (let change (if replace? request (intent/bullet-request rows (first request) (second request)))
          (if (string? change) change
              (room-store/save--intent draft-graph target (rest change) (session-name session)))))))
```

## Private read positions

Each authenticated member advances only through messages visible to them.
Replayed and out-of-order reads never move their position backwards.

```rbel code=positions
(define-function position-through (session graph cursor checkpoint)
  (if (cwr/find--application graph cursor checkpoint)
      (record/get (cwr/read--adapter-resource session cursor) 'through) 0))

(define-function read-position (name n id)
  (with (session (member-session name member-sessions)
          actor (first (cwr/resolve--session session))
          cursor (cwr/create--ref instance 'read-position (list actor n))
          graph instance
          through (position-through session graph cursor (first (cwr/get--graph-state graph))))
    (if (and id (> id through) (get n (room-directory))
             (contains? (visible-messages name (cwr/create--ref graph 'conversation n))
                        (cwr/create--ref graph 'message id)))
        (do (edit (function ()
              (room-store/save--position draft-graph cursor actor id)))
            id)
        through)))
```

## Rename a branch

Keep the title from creation so a retry can find the same branch and
older Desktop announcements still match. Existing seven-field rows
already carry their original title. Save it separately on the first
rename. Archive and restore preserve both titles.

Read the directory inside each edit. If another writer changes it while
we work, the graph log retries the whole decision with the current rows.
This keeps a stale writer from reopening an archived parent or dropping
a branch created by someone else.

```rbel code=branches
(define-function original-title (row)
  (or (first (drop row 7)) (second row)))

(define-function same-creation? (prior title parent source)
  (let birth (find (reverse (record/get (saved-data instance (directory-ref instance)) 'moves))
               (function (event) (= (first prior) (first event))))
    (and (= title (original-title prior))
         (= parent (if birth (second birth) (third prior)))
         (or (= source -1) (= source (third (rest (or birth prior))))))))

(define-function insert--conversation (rows name key title parent source)
  (with (ref (cwr/create--conversation (first member-writers)
                (cwr/get--graph-resource-ref draft-graph 'threads))
         row (list (third ref) title parent source "open" name key))
    (room-store/save--directory draft-graph (directory-ref draft-graph) (append rows (list row)))
    row))

(define-function create--conversation (name key title parent source shared)
  (edit (function ()
    (with (rows (room-directory)
            prior (find rows (function (r) (= (take (drop r 5) 2) (list name key))))
            root (get parent rows))
      (if prior
          (when (same-creation? prior title parent source) prior)
          ; Channel creation is serialized with branch creation and replay.
          (= parent 0)
          (unless (find rows (function (row) (and (= (third row) 0) (= (second row) title))))
            (insert--conversation rows name key title 0 0))
          (and root (= "open" (first (drop root 4))))
          (let refs (visible-messages name (cwr/create--ref instance 'conversation parent))
            (when (or (= source 0) (= source -1)
                      (contains? refs (cwr/create--ref instance 'message source)))
              ; Never combine independent title-only starts.
              (or (and shared (> source 0)
                       (find rows (function (r) (and (= parent (third r)) (= source (third (rest r)))))))
                  (insert--conversation rows name key title parent
                    (if (= source -1) (if refs (third (first (reverse refs))) 0) source))))))))))

(define-function update--branch (n title status (optional receipts) (optional authorized-edit))
  ((or authorized-edit edit) (function ()
    (with (rows (room-directory) old (get n rows))
      (when (and old (> (third old) 0))
        (let (id current parent source state creator key . original) old
          (let row (append (list id (or title current) parent source (or status state) creator key)
                           (if (and title (not (= title current)) (not original))
                               (list current) original))
            (when (or receipts (not (= row old)))
              (when receipts (room-store/separate--directory draft-graph first-conversation))
              (room-store/save--directory draft-graph (directory-ref draft-graph)
                (map rows (function (r) (if (= r old) row r))) receipts))
            row)))))))
```

## Identify the original announcement

Older Desktop clients used the same request ID to create a branch and
post its announcement in the parent channel. Check the creator, channel
and exact announcement before returning the message number. Zero tells
Desktop to keep every post visible. The request key stays on the host.

```rbel code=announcement
(define-function announcement-id ((n title parent source status name key . original))
  (if (and (> parent 0) (> source 0) (not (= name "assistant")))
    (with (actor (first (cwr/resolve--session (member-session name member-sessions)))
            sends (third (cwr/get--graph-state instance))
            send (get (list actor (append "desktop:" key)) sends))
      (if (and send
               (= (second send) (cwr/create--ref instance 'conversation parent))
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
(define-function history-row (row)
  (append (take row 5) (list (announcement-id row))))
(define-function desktop-row (row)
  (if row
    (let (_ title parent source state . metadata) row
      (append (history-row row)
        (list (if (= parent 0) (list "CHANNEL" "attach" "start-branch")
                  (= state "archived") (list "BRANCH" "rename")
                  (list "BRANCH" "attach" "rename" "start-branch")))))
    nil))

; Desktop also receives origin IDs during replay and live branch changes.
; The directory is shared by the human roster, earlier posts are not.
(define-function member-row (name row)
  (let (id title parent source state announcement . actions) row
    (if (and name (> source 0))
        (with (session (member-session name member-sessions)
               data (cwr/read--conversation-metadata session nil row)
               posted (and (> announcement 0)
                           (safe (cwr/read--adapter-resource session
                             (cwr/create--ref instance 'message announcement)))))
          (append (list id title (record/get data 'parent 0) (record/get data 'source 0)
                        state (if posted announcement 0)) actions))
        row)))

```

During replay, member-directory has already checked each conversation.
Use one reader for the whole catalog. Check the parent before reading
the source, and verify that the message belongs to that parent. Check
the announcement independently. Live changes still use member-row
because they arrive without the directory check.

```rbel code=catalog-rows
(define-function catalog-row (row read-data)
  (let (id title parent source state announcement . actions) row
    (if (not (> source 0)) row
      (with (origin (and (> parent 0) (cwr/create--ref instance 'conversation parent))
             visible (and origin (read-data origin))
             message (and visible (read-data (cwr/create--ref instance 'message source)))
             posted (and (> announcement 0) (read-data (cwr/create--ref instance 'message announcement))))
        (append (list id title (if visible parent 0)
                      (if (and message (= origin (record/get message 'conversation_ref))) source 0)
                      state (if posted announcement 0)) actions)))))

(define-function directory-catalog (name render rows)
  (if (not name) (replay-rows rows render)
    (with (session (member-session name member-sessions)
           (actor graph) (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
           checkpoint (first (cwr/get--graph-state graph))
           read-data (function (ref)
             (safe (third (rest (cwr/read--application graph actor ref checkpoint))))))
      (replay-rows rows (function (entry) (catalog-row (render entry) read-data))))))

(define-function catalog-rows (name render)
  (directory-catalog name render (member-directory name)))

(define-function catalog ((optional name))
  (catalog-rows name desktop-row))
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
(define-function responder? (conversation actor)
  (and actor (not (identical? actor 'scheduler)) (not (contains? room-members actor))
       (contains? (record/get (saved-data draft-graph conversation) 'participants) actor)))

(define-function post--message (name key text recipient target time files)
  (let writer (member-session name member-writers)
    (edit (function ()
      (with (grants (cwr/get--session-grants writer)
              post (cwr/send--message writer target
                     (record/create 'send_id key 'text text) grants)
              source (record/get post 'message_ref))
        (room-store/stamp draft-graph source time files)
        (list source (when (responder? target recipient)
          (cwr/request--invocation writer recipient 'respond_to--message
            (record/create 'request_id key 'source_message_ref source) grants))))))))

(define-function send-receipt (name key text target files)
  (with (session (member-session name member-sessions)
          actor (first (cwr/resolve--session session))
          sends (third (cwr/get--graph-state instance))
          previous (get (list actor key) sends))
    (when previous
        (let (id thread original receipt) previous
          (if (and (= thread target) (= original text)
                   (= files (room-store/message-files (cwr/read--adapter-resource session (record/get receipt 'message_ref)))))
              (list "replay" (wire-ref (record/get receipt 'message_ref)))
              '("conflict"))))))

(define-function send--message (name key text recipient target time files)
  (or (send-receipt name key text target files)
      (let (source work) (post--message name key text recipient target time files)
        (when work (set pending-work (append pending-work (list work))))
        (let deliveries (deliver source)
          (if work (list "queued" deliveries) deliveries)))))
```

## One scheduled turn for the room assistant

The authenticated actor and client key identify one immutable instruction.
The host owns the timer. Only the graph decides whether a wake is due.
The in-memory index contains pending refs only and is rebuilt on open.

A schedule can outlive a member’s access. Before accepting work, check
that the member can still request a response, that both participants can
read the room and that the assistant can answer there.

```rbel code=schedule-access
(define-function can-reply? ()
  (safe (cwr/authorize--operation assistant-reader 'reply_to--message
          (cwr/get--session-grants assistant-reader))))

(define-function can-schedule? (name target)
  (safe
    (with (member (member-session name member-sessions)
           grants (cwr/get--session-grants member)
           fixture (first instance))
      (cwr/authorize--operation member 'send-message grants)
      (cwr/authorize--operation member 'respond_to--message grants)
      (cwr/authorize--operation assistant-reader 'execute--invocation
        (cwr/get--session-grants assistant-reader))
      (cwr/read--adapter-resource member target)
      (cwr/read--adapter-resource assistant-reader target)
      (and (can-reply?)
           (= "open" (first (drop (get (third target) (room-directory)) 4)))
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
(define-function index--schedule (ref)
  (set timers (filter timers (function (row) (not (= ref (first row))))))
  (let (_ version readers data)
       (cwr/find--application instance ref (first (cwr/get--graph-state instance)))
    (when (= "pending" (record/get data 'status))
      (set timers (prepend timers (list ref (record/get (room-store/read--schedule data) 'due) version))))))

(define-function earlier? (a b)
  (if (= (second a) (second b)) (< (third a) (third b)) (< (second a) (second b))))

(define-function next-time ()
  (let earliest nil
    (map timers (function ((ref due version))
      (when (or (not earliest) (< due earliest)) (set earliest due))))
    earliest))
```

### Save or cancel a schedule

A new schedule starts pending. Only its owner can cancel it through chat
in the original room. Cancelling a series prevents future runs. A response
already in the queue has its own Stop command.

```rbel code=schedule-changes
(define-function create--schedule (ref name target due instruction (optional interval))
  (room-store/save--schedule draft-graph ref
    (record/create 'name name 'target target 'coworker 'assistant 'instruction instruction
                   'revision 1 'interval interval 'due due 'status "pending")))

(define-function cancellable? (data)
  (or (= "pending" (record/get data 'status))
      (and (record/get data 'interval)
           (contains? '("queued" "running") (record/get data 'status)))))

```

A direct host command supplies its own key. Reusing it to create a schedule
succeeds only if the destination, deadline and instruction still match.
A lookup leaves the timer alone.

```rbel code=schedule-command
(define-function schedule-command? (op)
  (contains? '("schedule" "get-schedule" "cancel-schedule") op))

(define-function handle--schedule (op name key text target due now)
  (with (member (member-session name member-sessions)
         actor (first (cwr/resolve--session member))
         ref (cwr/create--ref instance 'schedule (list actor key))
         create (= op "schedule")
         data (edit (function ()
           (let old (saved-data draft-graph ref)
             (if old
                 (when (and (safe (cwr/read--adapter-resource member (record/get old 'target)))
                            (or (not create)
                                (and (= target (record/get old 'target)) (= due (record/get old 'due))
                                     (= text (record/get old 'instruction)))))
                   (if (and (= op "cancel-schedule") (cancellable? old))
                       (room-store/save--schedule draft-graph ref (record/with old 'status "cancelled"))
                       old))
                 (and create (> due now) (can-schedule? name target))
                 (create--schedule ref name target due text))))))
    (when (and data (not (= op "get-schedule"))) (index--schedule ref))
    (list key data)))
```

### Turn a deadline into a message

Check the deadline and access again inside the transaction. If access has
lapsed, record a skip. Otherwise save the message, response request and
schedule together. Each occurrence of a series gets its own request key
based on the scheduled time.

```rbel code=admit-schedule
(define-function save-delivery (graph ref data)
  (if (identical? (second ref) 'watch) (room-store/save--delivery graph ref data)
      (room-store/save--schedule graph ref data)))

(define-function queue-delivery (ref data now slot text)
  (with (name (record/get data 'name) target (record/get data 'target)
         key (append name ":" slot)
         writer scheduler-session
         grants (cwr/get--session-grants writer)
         joined (do (when (= target first-conversation)
                      (room-store/separate--directory draft-graph target))
                    (room-store/ensure--scheduler draft-graph target))
         source (record/get (cwr/send--message writer target
           (record/create 'send_id key 'text text) grants) 'message_ref)
         work (cwr/request--invocation writer 'assistant 'respond_to--message
           (record/create 'request_id key 'source_message_ref source) grants))
    (room-store/stamp draft-graph source now nil nil ref)
    (save-delivery draft-graph ref
      (record/with data 'status "queued" 'source (third source) 'response work))
    (list target source work)))

(define-function admit (ref now)
  (let data (saved-data draft-graph ref)
    (when (and (= "pending" (record/get data 'status))
               (<= (record/get data 'due) now))
      (with (name (record/get data 'name) target (record/get data 'target))
        (if (not (can-schedule? name target))
            (do (room-store/save--schedule draft-graph ref
                  (record/with data 'status "skipped" 'reason "destination or access unavailable")) nil)
            (let slot (if (record/get data 'interval)
                       (append "interval:" (second (third ref)) ":"
                         (rbel/integer/to-text (record/get data 'due)))
                       (append "schedule:" (second (third ref))))
              (queue-delivery ref data now slot
                (append "[Scheduled by " name " for @assistant] " (record/get data 'instruction)))))))))
```

The log can retry the transaction. Update the in-memory queue and timer
index only after it commits so a retry cannot queue the same work twice.

```rbel code=wake
(define-function wake (now)
  (let result nil
    (map (sort timers earlier?) (function ((ref due version))
      (when (<= due now)
        (let admitted (edit (function () (admit ref now)))
          (index--schedule ref)
          (when admitted
            (let (target source work) admitted
              (set pending-work (append pending-work (list work))
                   result (prepend result (list (third target) (third source) (deliver source))))))))))
    (reverse result)))
```

### List a member’s schedules

Pending schedules have timers. A series can also have a response in the
queue, so follow that response back to its schedule. Show only the
member’s own cancellable schedules in rooms they can still read.

```rbel code=list-schedules
(define-function schedule-origin (work)
  (let source (record/get (saved-data instance work) 'source_message_ref)
    (record/get (cwr/read--adapter-resource assistant-reader source) 'schedule_ref)))

(define-function schedules (name)
  (with (member (member-session name member-sessions)
         refs (append (replay-rows timers first)
                (replay-rows pending-work (function (work) (safe (schedule-origin work))) t))
         rows nil)
    (while refs
      (let ref (first refs)
        (when (and ref (= name (symbol-to-text (first (third ref)))))
          (with (data (saved-data instance ref) target (record/get data 'target))
            (when (and (cancellable? data) (safe (cwr/read--adapter-resource member target)))
              (let row (list (third target) (second (third ref)) (record/get data 'instruction)
                             (record/get data 'due) (or (record/get data 'interval) 0)
                             (record/get data 'status))
                (set rows (prepend rows row)))))))
      (set refs (rest refs)))
    rows))
```

### Keep the original cadence

Suppose an hourly run due at 3:17 finishes at 5:40. Skip the missed
slots and run again at 6:17. Even if the clock moves backwards, advance
at least one interval past the current deadline.

```rbel code=next-slot
(define-function next-slot (data time)
  (with (step (record/get data 'interval)
         due (record/get data 'due)
         now (if (< time due) due time))
    (+ now (- step (mod (- now due) step)))))
```

The [interval test](test_interval.rbel.md) follows the hourly example
through a restart. When a reply commits, return the schedule reference
only if the host needs to set another timer. A cancelled series stays
cancelled even if its last response finishes later.

```rbel code=mark-schedule
(define-function mark--schedule (work status (optional time))
  (let ref (schedule-origin work)
    (when ref
      (with (data (saved-data draft-graph ref) previous (record/get data 'status)
             repeat? (and time (record/get data 'interval)))
        (unless (or (= status previous) (= previous "cancelled"))
          (save-delivery draft-graph ref
            (if repeat?
                (record/with data 'status "pending" 'source nil 'response nil
                  'due (next-slot data time))
                (= status "skipped")
                (record/with data 'status status 'reason "destination or access unavailable")
                (record/with data 'status status)))
          (when repeat? ref))))))
```

## Recover unanswered requests

On restart, the host walks records from oldest to newest to rebuild the
queue, stops and schedules. Each pending job carries its executor, even
when its worker never started.

Recovery uses a loop because it only needs the effects of visiting each
row. Here `each` expands to `map`, which can spend minutes scanning the
history for compact integers before recovery finishes.

```rbel code=recovery
; Old records predate stopped_by. Reconstruct the original requester
; for their receipts, including the owner of scheduled work.
(define-function owner (job)
  (let caller (record/get job 'caller_ref)
    (if (identical? caller 'scheduler)
        (with (source (saved-data instance (record/get job 'source_message_ref))
               ref (record/get source 'schedule_ref))
          (symbol-to-text (first (third ref))))
        (symbol-to-text caller))))

(define-function recover--response (ref version data)
  (let state (record/get data 'state)
    (when (identical? 'respond_to--message (record/get data 'action))
      (if (identical? 'pending state)
          (when (= version (third ref)) (set pending-work (append pending-work (list ref))))
          (set pending-work (filter pending-work (function (work) (not (= work ref)))))))
    (when (contains? '(stopped failed) state)
      (let row (list (third (record/get data 'conversation_ref))
                     (third (record/get data 'source_message_ref))
                     (if (record/get data 'stopped_by) (symbol-to-text (record/get data 'stopped_by)) (owner data))
                     (or (record/get data 'stop_request_id) ""))
        (set stopped-work (prepend stopped-work row))))))

(define-function index--watch (ref)
  (set watches (filter watches (function (other) (not (= ref other)))))
  (when (= "pending" (record/get (saved-data instance ref) 'status))
    (set watches (prepend watches ref))))

(define-function recover ()
  (set stopped-work nil)
  (let rows (reverse (second (cwr/get--graph-state instance)))
    (while rows
      ; Published entities never enqueue a Desktop job, even with the same kind.
      (let (ref version readers data . metadata) (first rows)
        (when (and (not metadata) (pair? ref))
          (if (identical? (second ref) 'response) (recover--response ref version data)
              (and (identical? (second ref) 'watch) (= "pending" (record/get data 'status)))
              (index--watch ref)
              (and (identical? (second ref) 'schedule) (= "pending" (record/get data 'status)))
              (index--schedule ref))))
      (set rows (rest rows))))
  (set stopped-work (reverse stopped-work)))
```

Keep one pair of sessions per responder. The reader sees committed
work and the writer publishes the reply inside the graph transaction.

```rbel code=responder
(define-function sessions-for (actor)
  (or (get actor responder-sessions)
      (let pair (list actor (cwr/open--session instance actor)
                            (cwr/open--session draft-graph actor))
        (set responder-sessions (prepend responder-sessions pair))
        pair)))

(define-function responder-reader (actor) (second (sessions-for actor)))
(define-function responder-writer (actor) (third (sessions-for actor)))

(define-function job-details (work)
  (with (job (saved-data instance work)
         actor (record/get job 'executor_ref)
         source (record/get job 'source_message_ref))
    (let message (cwr/read--adapter-resource (responder-reader actor) source)
      (list (to-text work) (record/get message 'text)
            (symbol-to-text (record/get message 'author_ref))
            (third (record/get message 'conversation_ref)) (third source)
            (if (record/get message 'schedule_ref) t 'false)
            (symbol-to-text actor)))))
```

## Commit a reply

```rbel code=reply
(define-function reply (key text time updates failed)
  (let work (find pending-work (function (ref) (= key (to-text ref))))
    (unless work (error 'wrong-response))
    (with (actor (record/get (saved-data instance work) 'executor_ref)
           reader (responder-reader actor) writer (responder-writer actor))
      (let saved (edit (function ()
        (with (job (cwr/read--adapter-resource reader work)
               target (record/get job 'conversation_ref))
          (cwr/request--invocation writer target 'reply_to--message
            (record/create 'request_id key 'fulfills_invocation_ref work 'reply (record/create 'text text))
            (cwr/get--session-grants writer))
          (let outcome (cwr/read--adapter-resource writer (cwr/await--outcome writer work))
            (room-store/stamp draft-graph (record/get (record/get outcome 'result) 'reply_message_ref) time nil updates))
          (mark--schedule work (if (= failed "failed") "failed" "completed") time))))
        (when saved (index--schedule saved)))
      (set pending-work (filter pending-work (function (ref) (not (= ref work)))))
      (let outcome (cwr/read--adapter-resource reader (cwr/await--outcome reader work))
        (deliver (record/get (record/get outcome 'result) 'reply_message_ref))))))
```

## Check access when a worker is free

Before starting a queued response, check that the room is still open,
the member can still request a response and the assistant can still reply.
If any access check fails, the executor skips the response and keeps the
source out of future assistant context.

```rbel code=start-scheduled
(define-function skip (work)
  (let job (saved-data instance work)
    (edit (function ()
      (cwr/fail--unfinished-response draft-graph 'assistant work)
      (mark--schedule work "skipped")))
    (set pending-work (filter pending-work (function (ref) (not (= ref work))))
         stopped-work (prepend stopped-work
           (list (third (record/get job 'conversation_ref))
                 (third (record/get job 'source_message_ref)) (owner job) "")))
    nil))
```

## Route a host command

The store greets the host with `(ready)`. Each command starts with the
operation name. Read it as data, without evaluating the form.

```rbel code=commands
(define-function read--command (line)
  (rbel/capability "read-call" line))
; Work updates are for room readers, never input to later assistant turns.
(define-function shared-data (actor ref audience)
  (let row (safe (cwr/read--application instance actor ref
                   (first (cwr/get--graph-state instance))))
    (when (and row (or (not audience)
                       (all? audience (function (person) (contains? (third row) person)))))
      (third (rest row)))))
(define-function provider-history? (actor ref audience)
  (and (not (find stopped-work (function (row) (= (second row) (third ref)))))
       (let data (shared-data actor ref audience)
         (and data (not (record/get data 'handled_locally))))))

```

### Choose what the worker can read

A resumed thread receives missed messages its own coworker can read.
A replacement thread replays only messages every current participant
can read. Check the parent and branch source against all current participants
on every turn, even when the session has already replayed its history.

```rbel code=undelivered
; Scheduler is a delivery identity and never receives provider context.
(define-function turn-audience (thread)
  (filter (record/get thread 'participants)
    (function (member) (not (identical? member 'scheduler)))))

```

## Resolve governing intent and move an idle branch

Read every level at the current checkpoint. Never skip a hidden ancestor
and present the remaining levels as a complete chain. An empty intent
still has a position in the chain.

```rbel code=governance
(define-function intent-chain (rows id actor audience)
  (let chain (map (room-store/ancestry rows id) (function (n)
    (with (ref (cwr/create--ref instance 'conversation n)
           data (shared-data actor ref audience)
           intent (record/get data 'intent))
      (when data (list n (second (get n rows)) (record/get intent 'revision 0)
                       (or (record/get intent 'bullets) 'empty-list))))))
    (when (all? chain (function (level) level)) chain)))

(define-function move-plan (rows name id from to rules)
  (with (old (get id rows) dest (get to rows)
         path (room-store/ancestry rows id)
         next-path (room-store/ancestry rows to)
         actor (text-to-symbol name)
         read (function (n) (shared-data actor (cwr/create--ref instance 'conversation n) nil))
         audience (turn-audience (read id))
         allow (function (p) (cwp/grants/permits? rules name p "move"))
         open (function (row) (= (first (drop row 4)) "open")))
    (when (and coordination-enabled old dest (> from 0) (= from (third old))
               (not (= from to)) (not (contains? next-path id))
               (open old) (open dest) (open (get from rows))
               (allow (room-store/ancestry rows from)) (allow path) (allow next-path))
      (with (branch (append (list id (second old) to 0) (drop old 4))
             updated (map rows (function (r) (if (= id (first r)) branch r)))
             subtree (filter rows (function (r) (contains? (room-store/ancestry rows (first r)) id)))
             ids (map subtree first)
             before (intent-chain rows id actor audience)
             after (intent-chain updated id actor audience))
        (when (and before after audience
                   (all? ids (function (n) (and (allow (room-store/ancestry rows n))
                                                 (allow (room-store/ancestry updated n)))))
                   (all? (append (list from to) ids) (function (n)
                     (let people (turn-audience (read n))
                       (and (= (length audience) (length people))
                            (all? people (function (person) (contains? audience person)))))))
                   (not (any? pending-work (function (work)
                     (contains? ids (third (record/get (saved-data instance work) 'conversation_ref)))))))
          (list updated branch before after))))))

(define-function govern (name id request rules now)
  (edit (function ()
    (with (rows (room-directory) (from to expected reason) request
           checkpoint (first (cwr/get--graph-state instance))
           actor (first (cwr/resolve--session (member-session name member-sessions)))
           ref (directory-ref draft-graph)
           moves (record/get (saved-data draft-graph ref) 'moves))
      (if (= to 0)
          (let chain (intent-chain rows id actor nil)
            (when chain
              (list checkpoint chain 'empty-list
                (or (filter moves (function (event)
                      (and (= id (first event))
                           (or (= 0 (third (rest event)))
                               (contains? (visible-messages name (cwr/create--ref instance 'conversation (second event)))
                                 (cwr/create--ref instance 'message (third (rest event)))))
                           (all? (take (rest event) 2) (function (n)
                             (shared-data actor (cwr/create--ref instance 'conversation n) nil))))))
                    'empty-list))))
          (and (pair? rules) (or (= expected 0) (= expected checkpoint)))
          (let plan (move-plan rows name id from to rules)
            (when plan
              (let (updated branch before after) plan
                (if (= expected 0) (list checkpoint before after 'empty-list)
                    (let event (list id from to (third (rest (get id rows))) name now reason)
                      (room-store/separate--directory draft-graph first-conversation)
                      (room-store/save--directory draft-graph (directory-ref draft-graph) updated nil (prepend moves event))
                      (desktop-row branch)))))))))))
```

```rbel code=deliver-turn
(define-function undelivered (target through source mode coworker)
  (with (actor (text-to-symbol (or coworker "assistant"))
         reader (responder-reader actor)
         read-message (function (ref) (read--message reader ref))
         thread (cwr/read--adapter-resource reader target)
         participants (turn-audience thread)
         audience (when (= mode "upgrade") participants)
         question (when (> source 0)
                    (read--message-version reader (cwr/create--ref instance 'message source)))
         refs (record/get thread 'message_refs)
         directory (room-directory)
         row (get (third target) directory)
         metadata (when row (cwr/read--conversation-metadata reader participants row))
         parent-id (record/get metadata 'parent)
         parent (when (and parent-id (> parent-id 0)
                           (shared-data actor
                             (cwr/create--ref instance 'conversation parent-id) participants))
                  (get parent-id directory))
         origin (record/get metadata 'source)
         readable (when (and parent (> origin 0))
                    (let ref (cwr/create--ref instance 'message origin)
                      (when (provider-history? actor ref participants) ref))))
    (with (fresh (filter refs (function (ref)
                   (and (> (third ref) through) (or (= source 0) (< (third ref) source))
                        (provider-history? actor ref audience))))
           settings (cwr/session-settings reader))
      (record/create
        'instructions (record/get settings 'instructions)
        'history (replay-rows fresh read-message)
        'question question
        'origin (when (and (= through 0) readable) (safe (read-message readable)))
        'model (record/get (record/get settings 'preferences) 'model)
        'chain (when question (intent-chain directory (third target) actor participants))
        'title (when question (second row))
        'parent (when (and question parent)
                  (record/create 'id parent-id 'title (second parent)
                                 'source (when readable origin)))
        'summary (when question (record/get metadata 'summary ""))))))
```

## Match incoming field names

The host sends field names as text. Match each name to a symbol the
command or action accepts. Reject unknown names so a misspelled
optional field cannot disappear from a request.

```rbel code=call-fields
(define-function call-fields (keys input (optional failure 'invalid-input))
  (unless (record? input) (error failure))
  ; Keep field order and validation, without a scheduled map inspection
  ; of the callback's lexical environment on every store request.
  (replay-rows input (function ((name value))
    (let key (find keys (function (field) (= name (symbol-to-text field))))
      (unless key (error failure))
      (list key value)))))
```

## Find and edit coworkers

Refresh the roster before listing public references and action names.
Other sessions can register coworkers while the connection stays open.

```rbel code=roster
(define-function list--coworkers (name)
  (let session (member-session name member-sessions)
    (sync)
    (cwr/list--coworkers session)))
```

Desktop calls the default integration `default`. CWR compares the
ordered changes with the original receipt on a retry. Keep the same
order even when Desktop sends the fields in a different order.

```rbel code=coworker-changes
(define-function changes (input)
  (with (fields (call-fields '(default model instructions) input 'invalid-edit)
         route (get 'default fields))
    (when (and route (not (string? (second route)))) (error 'invalid-edit))
    (remove (list (when route
                    (list 'default_integration (text-to-symbol (second route))))
                  (get 'model fields)
                  (get 'instructions fields))
            nil)))

(define-function change--coworker (op name key ref payload)
  (with (writer (member-session name member-writers)
         target (text-to-symbol ref)
         duplicate (= op "duplicate-coworker"))
    (edit (function ()
      (try result
        (if duplicate (cwr/duplicate--coworker writer target (text-to-symbol payload) key)
            (cwr/edit--coworker writer target (changes payload) key))
        (if (contains? '(duplicate-coworker reserved-coworker unknown-coworker unknown-integration
                         request-id-conflict permission-denied invalid-edit unregistered-action-code
                         invalid-coworker invalid-graph-configuration) result)
            (list 'conflict key result)
            (error result))
        (list (if duplicate 'coworker-created 'coworker-edited) key result))))))
```

## Invite a coworker

The member supplies a conversation and a coworker name. Save the
invitation with any directory change. Rejecting a request discards
the whole draft. The same request ID returns the original receipt.

```rbel code=invitation
(define-function invite--coworker (name key text target)
  (let writer (member-session name member-writers)
    (try result
      (edit (function ()
        (when (= target first-conversation)
          (room-store/separate--directory draft-graph target))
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
(define-function run-personal (name writer action key input parent)
  (with (actor (first (cwr/resolve--session writer))
         route (personal-route actor)
         request (append (record/create 'request_id key 'input input 'required_execution_integration_ref route)
                         (when parent (list (list 'parent_invocation_ref parent))))
         invocation (cwr/request--invocation writer actor action request (list route))
         executor (member-session name executors)
         outcome (cwr/run--invocation executor invocation (list route)))
    (record/get (cwr/read--adapter-resource writer outcome) 'result)))
```

### Read or record an observation

A message ID alone asks for the current version and its grades. To add a
grade, send the version, score and optional reason too. The grade stores
its own receipt. Check for an exact retry before rejecting a stale version
so someone who lost the reply can still recover it.

```rbel code=observe
(define-function observation-row (ref data)
  (list ref (record/get data 'grader_ref) (record/get data 'version_ref)
        (record/get data 'score) (record/get data 'reason)))

(define-function observe (name key target payload enabled (optional parent))
  (with ((id . args) payload
         assistant (and enabled (= name "assistant"))
         reader (if assistant assistant-reader (member-session name member-sessions))
         writer (if assistant assistant-writer (member-session name member-writers))
         actor (first (cwr/resolve--session reader))
         ref (cwr/create--ref instance 'message id)
         visible (session-messages reader target))
    (unless (contains? visible ref) (error 'hidden))
    (with (state (cwr/get--graph-state instance)
           current (cwr/read--application instance actor ref (first state))
           version (second current))
      (if (not args)
          (list "observations" key version (read--message reader ref)
            (third current)
            (map (cwr/list--grades reader ref)
              (function (g) (observation-row (record/get g 'grade_ref) g))))
          (with ((at score note) args
                 request (list key target)
                 old (find (second state) (function ((r v readers data . metadata))
                   (and (not metadata) (pair? r) (pair? (rest r)) (identical? (second r) 'grade)
                        (identical? actor (record/get data 'grader_ref))
                        (record/get data 'observation_request) (= key (first (record/get data 'observation_request)))))))
            (if old
                (let (r v readers data) old
                  (if (and (= request (record/get data 'observation_request))
                           (= ref (record/get data 'subject_ref))
                           (= at (record/get data 'version_ref))
                           (= score (record/get data 'score)) (= note (record/get data 'reason)))
                      (do (cwr/read--application instance actor ref at)
                          (list "observed" key (observation-row r (cwr/read--adapter-resource reader r))))
                      (list "observation-error" key "request-id-conflict")))
                (not (= at version)) (list "observation-error" key "stale")
                (with (input (record/create 'subject_ref ref 'version_ref at 'score score 'reason note 'request request)
                       result (run-personal name writer 'observe--resource key input parent)
                       saved (or (record/get result 'grade_ref) (error 'missing-grade)))
                  (list "observed" key
                        (observation-row saved (cwr/read--adapter-resource writer saved))))))))))
```

### Rebuild reaction history

Read the committed graph when a member subscribes. After a post, the
draft can hold computed IDs that prevent indexed lookups. The committed
graph uses the same IDs as a fresh replay.

Return the author and emoji for each reaction a member can see. An older
room may have reactions without a per-message index. In that case read
each visible post in the room.

```rbel code=reaction-history
(define-function reaction-entries (reader source)
  (map (cwr/list--reactions reader source)
    (function (data)
      (list (symbol-to-text (record/get data 'author_ref))
            (record/get (record/get data 'reaction) 'emoji)))))

(define-function room-reactions (reader name n thread)
  (when (record/get thread 'reaction_refs)
    (with (index (get 'reactions_by_message thread)
           visible (thread-messages name thread))
      (filter (map visible (function (source)
        (when (or (not index) (get source (second index)))
          (try entries (reaction-entries reader source)
            (unless (contains? '(resource-unavailable unknown-resource permission-denied inaccessible-resource) entries)
              (error entries))
            (when entries
              (list "reaction-state" n (third source) entries))))))
        (function (item) item)))))

(define-function reaction-history (name)
  ; Authorize the replay once, as for directory-index. Keep the full
  ; adapter projection when a schema can restrict individual fields.
  (with (reader (member-session name member-sessions)
         (actor graph) (cwr/authorize--operation reader 'read-resource (cwr/get--session-grants reader))
         state (cwr/get--graph-state graph))
    (replay-rows (member-directory name)
      (function ((n . metadata))
        (with (target (cwr/create--ref graph 'conversation n)
               thread (if (cwr/entity-plan state) (cwr/read--adapter-resource reader target)
                          (third (rest (cwr/read--application graph actor target (first state))))))
          (room-reactions reader name n thread))))))
```

Check that the message is visible in the requested room even on a retry.
A message ID alone reads the reactions. Adding an operation and emoji
runs the action and returns its checkpoint.

```rbel code=reactions
(define-function reactions (name key target payload (optional parent))
  (with ((raw-id . args) payload
         source (cwr/create--ref instance 'message raw-id)
         writer (if parent assistant-writer (member-session name member-writers)))
    (unless (and (contains? (session-messages writer target) source)
                 (= target (record/get (cwr/read--adapter-resource writer source) 'conversation_ref)))
      (error 'hidden))
    (if (not args)
        (list "reactions" key (reaction-entries writer source))
        (with (input (record/create 'subject_ref source 'conversation_ref target
                       'operation (first args) 'emoji (second args))
               result (run-personal name writer 'react--message key input parent)
               checkpoint (record/get result 'checkpoint_ref))
          (unless checkpoint (error 'permission-denied))
          (list "reacted" key checkpoint)))))
```

## Offer personal actions for the active mention

Check each grant separately. A worker can still make an observation when
it cannot react. Only offer actions the responder can call.

```rbel code=personal-offers
(define-function available-contract (action)
  (when (safe (cwr/authorize--operation assistant-reader action (cwr/get--session-grants assistant-reader)))
    (cwr/get--action-contract instance (first (cwr/resolve--session assistant-reader)) action)))
```

Each call belongs to a pending mention. A reaction also has a call ID
so a worker can add and remove an emoji during the same turn. Check
the message version before interpreting the requested change.

```rbel code=worker-action
(define-function worker-reaction (actor source version input call key target parent)
  (if (not (record? input)) '(400 "invalid-input")
      (not (= version (second (cwr/read--application instance actor
                    (cwr/create--ref instance 'message source)
                    (first (cwr/get--graph-state instance))))))
      '(409 "stale")
      (with (fields (call-fields '(operation emoji) input)
             op (record/get fields 'operation)
             emoji (record/get fields 'emoji))
        (unless (and call (string? call) (contains? '("add" "remove") op)
                     emoji (string? emoji) (<= (length emoji) 64))
          (error 'invalid-input))
        (let result (reactions "assistant" (append key "-" call) target
                      (list source op emoji) parent)
          (list 'reacted (third result))))))

(define-function read--reason (value)
  (unless (identical? value 'null) value))

(define-function worker-observation (source version input key target parent)
  (with (fields (call-fields '(score reason) input)
         score (record/get fields 'score)
         reason (read--reason (record/get fields 'reason)))
    (if (not (and (contains? '(-3 -2 -1 0 1 2 3) score)
                 (or (not reason) (and (string? reason) (<= (length reason) 2000)))))
        '(400 "invalid-input")
        (let response (observe "assistant" key target
                        (list source version score reason) t parent)
          (if (= "observed" (first response))
              (let (grade grader reviewed-version . details) (third response)
                (list 'observed grade reviewed-version))
              (list 409 (third response)))))))

```

### Edit a conversation as a participant

Use the same action names to offer tools and to match a call against
the active responder's address. Intent edits use the revision of the
whole list and the stable ID of one bullet. Match incoming names to
the symbols in the offer so an omitted summary stays distinct from
an empty summary that clears the previous text.

```rbel code=participant-actions
(set participant-actions
  '((set--conversation_summary "Read with conversation alone. Save with revision and summary (up to 4096 characters of Markdown). Empty text clears."
      (summary string) () (revision summary))
    (read--conversation_intent "Read revision and ordered [id, section, Markdown] bullets."
      (bullets array) () ())
    (add--intent_bullet "Append one bullet and return its ID. Sections include Purpose, Constraints, Values (what to favor when a choice is ambiguous), Risk Tolerance and Escalation Conditions."
      (bullet integer) (revision section text) ())
    (edit--intent_bullet "Change section, Markdown text or both. Omitted fields stay unchanged."
      () (revision bullet) (section text))
    (remove--intent_bullet "Remove one bullet by ID. Earlier citations remain readable."
      () (revision bullet) ())
    (move--intent_bullet "Move a bullet before another ID. Use before 0 for the end."
      () (revision bullet before) ())))

(define-function participant-keys ((action description output required optional))
  (prepend (append required optional) 'conversation))
```

Check participation even if the target is the parent of the active
conversation. Only return stored text when everyone in this turn can
read it. Writes return a revision and, for an addition, the allocated ID.

```rbel code=participant-edit
(define-function participant-action (reader origin fields action)
  (with (actor (first (cwr/resolve--session reader))
         target (cwr/create--ref instance 'conversation (record/get fields 'conversation))
         summary? (identical? action 'set--conversation_summary)
         read? (or (identical? action 'read--conversation_intent) (and summary? (= 1 (length fields))))
         revision (record/get fields 'revision))
    (unless (and (responder? target actor) (safe (cwr/read--adapter-resource reader target)))
      (error 'permission-denied))
    (when read?
      (unless (shared-data actor target (turn-audience (cwr/read--adapter-resource reader origin)))
        (error 'permission-denied)))
    (let result (if summary?
                    (conversation-metadata reader target (record/get fields 'summary) (if read? -1 revision))
                    (conversation-intent reader target
                      (if read? '("read") (list action fields)) (if read? 0 revision)))
      (if (string? result) (list 409 result)
          (let saved (record/get result 'revision)
            (if read?
                (if summary? (list 'summary saved (record/get result 'summary))
                    (list 'intent saved (record/get result 'bullets)))
                (identical? action 'add--intent_bullet)
                (list 'added saved (first (first (reverse (record/get result 'bullets)))))
                (list 'saved saved)))))))
```

### Schedule work for the member who requested this response

Use the same owner, room, clock and storage as Desktop. One create per
source message makes a retry safe even after the worker restarts. Neither
scheduled deliveries nor coworker posts can delegate a member's authority.

```rbel code=scheduler-actions
(set notification-actions
  '((register--watch "Wake Assistant here once when a descendant has no queued or running responses. Use after delegation with return_on post. Supply a unique request_id here and a public review instruction. Idle includes failure and stop."
       ((conversation integer required) (request_id string required) (instruction string required)))
    (list--watches "List this requester's pending watches here as [request_id,conversation,instruction]." ())
    (cancel--watch "Cancel a pending watch here by request_id. Use Stop for admitted work."
       ((request_id string required)))))

(set schedule-actions
  '((create--schedule "Schedule Assistant here only on explicit request. Supply future Unix milliseconds and optionally a whole-minute interval in milliseconds. One schedule per message. Confirm the returned ID and time."
       ((due_ms integer required) (instruction string required) (interval_ms integer ())))
    (list--schedules "List this requester's cancellable schedules here as [conversation,id,instruction,due_ms,interval_ms,status]."
       ())
    (get--schedule "Inspect this requester's schedule here by ID."
       ((id string required)))
    (cancel--schedule "Cancel this requester's future runs here by ID. A queued or running turn may still finish."
       ((id string required)))))

(define-function delivery-address (action)
  (append (if (get action notification-actions) "@notifications--" "@scheduler--") (symbol-to-text action)))
```

The private pipe uses `empty-list` for discovery and scheduler requests
with no fields and for replies with no work updates. Decode it only in
those slots.

```rbel code=list-field
(define-function read--list-field (value)
  (unless (identical? value 'empty-list) value))
```

Use the fields in each offer to recognize its inputs. The active turn
supplies the owner and conversation, so callers cannot specify either.

```rbel code=schedule-action
(define-function schedule-action (caller target source (action description inputs) input now)
  (with (name (symbol-to-text caller)
         fields (call-fields (map inputs first) (if inputs input (read--list-field input)))
         create (identical? action 'create--schedule)
         cancel (identical? action 'cancel--schedule))
    (if (identical? action 'list--schedules)
        (list 'schedules (filter (schedules name) (function (row) (= (third target) (first row)))))
        (with (key (if create (append "chat:" (rbel/integer/to-text source)) (record/get fields 'id))
               ref (cwr/create--ref instance 'schedule (list caller key))
               old (saved-data draft-graph ref)
               due (record/get fields 'due_ms)
               step (record/get fields 'interval_ms)
               instruction (record/get fields 'instruction))
          (if (and old (not (= target (record/get old 'target)))) '(404 "not-found")
              (and create old (not (and (= due (record/get old 'due))
                                        (= instruction (record/get old 'instruction))
                                        (= step (record/get old 'interval))))) '(409 "schedule-conflict")
              (and create (not (and (string? instruction) instruction
                                   (or (not step) (and (integer? step) (> step 0)
                                       (= 0 (mod step (rbel/integer/from-text "60000"))))))))
              '(400 "invalid-input")
              (and create (not old) (not (and now (integer? due) (> due now))))
              '(400 "expected-future-time")
              (and (not create) (not old)) '(404 "not-found")
              (with (data (if (not old)
                              (create--schedule ref name target due instruction step)
                              (and cancel (cancellable? old))
                              (room-store/save--schedule draft-graph ref (record/with old 'status "cancelled"))
                              old)
                     reply (list 'schedule data key))
                (if (or create cancel) (list 'schedule-change ref reply) reply)))))))
```

## Wake Assistant once after a descendant finishes

The request ID belongs to one member in one origin. Only the active
member-requested turn can register. Like delegation, both endpoints
must allow send and invoke. Recheck the original post too, so adding a
reader to both rooms cannot publish an old instruction to a new audience.

```rbel code=idle-watch
(define-function watch-access? (data rules)
  (safe
    (and coordination-enabled (pair? rules)
      (with (origin (record/get data 'target) branch (record/get data 'branch)
             rows (room-directory) room (third origin) id (third branch)
             path (room-store/ancestry rows id) home (room-store/ancestry rows room)
             grants (map rules (function ((effect actor scope action))
                      (list effect actor (if (= scope "tree") (first home) scope) action)))
             audience (turn-audience (cwr/read--adapter-resource assistant-reader origin))
             readers (turn-audience (cwr/read--adapter-resource assistant-reader branch)))
        (and (not (= room id)) (contains? path room)
             (can-schedule? (record/get data 'name) origin)
             (all? (list assistant-reader scheduler-session) (function (session)
               (all? '(send-message respond_to--message) (function (op)
                 (cwr/authorize--operation session op (cwr/get--session-grants session))))))
             (= "open" (first (drop (get id rows) 4)))
             (contains? readers 'assistant)
             (= (length audience) (length readers))
             (all? audience (function (actor) (contains? readers actor)))
             (provider-history? 'assistant (record/get data 'request) audience)
             (all? '("send" "invoke") (function (op)
               (and (cwp/grants/permits? grants "assistant" home op)
                    (cwp/grants/permits? grants "assistant" path op)))))))))

(define-function start--scheduled-response (key rules)
  (sync)
  (with (work (find pending-work (function (ref) (= key (to-text ref))))
         data (saved-data instance (schedule-origin work))
         allowed (if (record/get data 'branch) (watch-access? data rules)
                     (can-schedule? (record/get data 'name) (record/get data 'target))))
    (if allowed (do (edit (function () (mark--schedule work "running"))) '(t))
        (skip work))))

(define-function notification-action (caller target source (action description inputs) input rules)
  (with (fields (call-fields (map inputs first) (if inputs input (read--list-field input)))
         key (record/get fields 'request_id)
         id (record/get fields 'conversation)
         instruction (record/get fields 'instruction)
         create (identical? action 'register--watch))
    (if (identical? action 'list--watches)
        (list 'watches (map (filter watches (function (ref)
          (and (= caller (first (third ref))) (= (third target) (third (third ref)))
               (watch-access? (saved-data instance ref) rules))))
          (function (ref)
            (let data (saved-data instance ref)
              (list (second (third ref)) (third (record/get data 'branch)) (record/get data 'instruction))))))
        (not (and key (string? key) (<= (length key) 64))) '(400 "invalid-input")
        (and create (not (and (integer? id) (> id 0) instruction (string? instruction)
                              (<= (length instruction) 4096)))) '(400 "invalid-input")
        (with (ref (cwr/create--ref instance 'watch (list caller key (third target)))
               old (saved-data draft-graph ref)
               branch (cwr/create--ref instance 'conversation id)
               data (or old (record/create 'name (symbol-to-text caller) 'target target
                       'branch branch 'request (cwr/create--ref instance 'message source)
                       'instruction instruction 'status "pending")))
          (if (and (not create) (not old)) '(404 "not-found")
              (and create (not (watch-access? data rules))) '(403 "denied")
              (and create old (or (not (= branch (record/get old 'branch)))
                                  (not (= instruction (record/get old 'instruction))))) '(409 "watch-conflict")
              (let saved (if (not old) (room-store/save--delivery draft-graph ref data)
                             (and (not create) (cancellable? old))
                             (room-store/save--delivery draft-graph ref (record/with old 'status "cancelled"))
                             old)
                (list 'watch-change ref (list 200 (record/create "request_id" key
                                                       "status" (record/get saved 'status))))))))))
```

The queue includes running jobs. Check it on recovery and when work leaves
the queue. Wait for the registering response to finish even when the
branch was already idle. Commit the receipt, post and invocation together.

```rbel code=idle-wake
(define-function admit-watch (ref rules now)
  (let data (saved-data draft-graph ref)
    (when (and (cancellable? data)
               (not (any? pending-work (function (work)
                 (let job (saved-data draft-graph work)
                   (or (= (record/get job 'conversation_ref) (record/get data 'branch))
                       (= (record/get job 'source_message_ref) (record/get data 'request))))))))
      (if (not (watch-access? data rules))
          (do (room-store/save--delivery draft-graph ref (record/with data 'status "skipped")) nil)
          (queue-delivery ref data now
            (append "watch:" (rbel/integer/to-text (third (record/get data 'request))) ":" (second (third ref)))
            (append "[@notifications for " (record/get data 'name)
              "] Watched branch idle. Check for stopped or failed work. " (record/get data 'instruction)))))))

(define-function idle-wakes (rules now)
  (let rows nil
    (map watches (function (ref)
      (let admitted (edit (function () (admit-watch ref rules now)))
        (index--watch ref)
        (when admitted
          (let (target source work) admitted
            (set pending-work (append pending-work (list work))
                 rows (prepend rows (list (third target) (third source) (deliver source)))))))))
    (prepend (reverse rows) (length watches))))
```

### Bind each call to the active response

Only Assistant has the optional observation and reaction routes. Every
responder can discover its own conversation actions.

Only reactions and observations need a retry key. Preserve the decimal
IDs used by existing receipts and skip formatting when listing actions.

```rbel code=worker-key
(define-function worker-key (room source)
  (append "source-" (rbel/integer/to-text room) "-" (rbel/integer/to-text source)))
```

```rbel code=worker-dispatch
(define-function active-turn (actor target source)
  (let message (cwr/create--ref instance 'message source)
    (find pending-work (function (ref)
      (let turn (saved-data instance ref)
        (and (= target (record/get turn 'conversation_ref))
             (identical? actor (record/get turn 'executor_ref))
             (identical? 'pending (record/get turn 'state))
             (= message (record/get turn 'source_message_ref))))))))

(define-function worker-action (name target (source version address input call) personal now rules)
  (with (actor (text-to-symbol name)
         parent (active-turn actor target source)
         personal? (and (identical? personal t) (identical? actor 'assistant))
         prefix (append "@" name "--")
         spec (find participant-actions (function (item) (= address (append prefix (symbol-to-text (first item))))))
         reaction-address (append prefix "react--message")
         reaction (and personal? (available-contract 'react--message))
         offered (append prefix "observe--resource")
         observation (and personal? (available-contract 'observe--resource))
         room (third target))
    (unless (and parent (responder? target actor)
                 (contains? (session-messages (responder-reader actor) target)
                            (cwr/create--ref instance 'message source)))
      (error 'permission-denied))
    (with (caller (record/get (saved-data instance parent) 'caller_ref)
           schedule (find schedule-actions (function (item) (= address (delivery-address (first item)))))
           notification (find notification-actions (function (item) (= address (delivery-address (first item)))))
           delivery? (and (identical? actor 'assistant) (contains? room-members caller)
                          (or (identical? address 'offers) schedule notification)
                          (can-schedule? (symbol-to-text caller) target))
           notifications? (and delivery? coordination-enabled (pair? rules)))
      (if (identical? address 'offers)
          (list 'offers prefix source version
                (when observation (list offered observation))
                (when reaction (list reaction-address reaction)) delivery? notifications?)
          (and notification notifications?)
          (notification-action caller target source notification input rules)
          (and delivery? schedule)
          (schedule-action caller target source schedule input now)
          spec (participant-action (responder-reader actor) target
                 (call-fields (participant-keys spec) input) (first spec))
          (and reaction (= address reaction-address))
          (worker-reaction actor source version input call (worker-key room source) target parent)
          (and observation (= address offered))
          (worker-observation source version input (worker-key room source) target parent)
          '(403 "unavailable")))))
```

## Find the conversation that asked the question

The host looks up the pending job to identify the request and its
audience. Pass only the number, title, parent and source from each directory entry.
Listing conversations can start without any fields. The job must still
be pending in the conversation where the question arrived.

```rbel code=discovery
(define-function discovery-mode (name)
  (record/get '(("cwr_list_conversations" list)
                ("cwr_search_conversations" search)
                ("cwr_browse_conversation" browse)
                ("cwr_navigate_conversation" navigate)
                ("cwr_resolve_ref" resolve)) name))

(define-function discovery-fields (fields)
  (let args nil
    (each key '(conversation_id message_id branch_id offset query)
      (let entry (get (symbol-to-text key) fields)
        (when entry (set args (prepend args (list key (second entry)))))))
    args))

; Select the path before reading. Never return a partial chain on denial.
(define-function read--worker-intent (actor target source fields)
  (with (reader (responder-reader actor)
         audience (turn-audience (cwr/read--adapter-resource reader target))
         count (record/get fields "ancestors" 0)
         id (record/get fields "conversation_id" (third target)))
    (unless (and (responder? target actor) (contains? (session-messages reader target) source)
                 (integer? id) (> id 0)
                 (or (= count "all") (and (integer? count) (>= count 0)))
                 (all? fields (function (field) (contains? '("conversation_id" "ancestors") (first field)))))
      (error 'permission-denied))
    (with (path (room-store/ancestry (room-directory) id)
           levels (if (or (= count "all") (>= count (length path))) path
                      (drop path (- (- (length path) count) 1))))
      (record/create 'results (map levels (function (n)
        (let ref (cwr/create--ref instance 'conversation n)
          (unless (and (responder? ref actor) (shared-data actor ref audience))
            (error 'permission-denied))
          (let intent (record/get (cwr/read--adapter-resource reader ref) 'intent)
            (record/create 'conversation_id n 'revision (record/get intent 'revision 0)
                           'bullets (or (record/get intent 'bullets) 'empty-list))))))))))

(define-function discover (key name fields target)
  (let work (find pending-work (function (ref) (= key (to-text ref))))
    (when (and work (record? fields))
      (let data (saved-data instance work)
        (when (and (identical? 'pending (record/get data 'state))
                   (= target (record/get data 'conversation_ref)))
          (if (= name "cwr_read_intent")
              (read--worker-intent (record/get data 'executor_ref) target
                                   (record/get data 'source_message_ref) fields)
              (cwr/discover--teamworkloop-conversations
                (responder-reader (record/get data 'executor_ref))
                target (record/get data 'source_message_ref)
                (map (room-directory) (function (row) (take row 5)))
                (discovery-mode name) (discovery-fields fields))))))))

```

## Independent objectives and contributions

Only the active Assistant can use this route. The UUID host opts in before
forwarding calls. A direct request from the graph owner can create immutable
records for the current audience. Parentage is fixed at creation, so its
target always predates the child. A contribution cites one earlier post in
the current conversation. Never infer a contribution from membership.

```rbel code=objectives
(define-function objective-post (origin source key audience)
  (when (provider-history? 'assistant key audience)
    (let page (safe (cwr/discover--teamworkloop-conversations assistant-reader
                      origin source (map (room-directory) (function (row) (take row 5)))
                      'resolve (record/create 'message_id (third key))))
      (first (record/get page 'results)))))

(define-function objective-row (ref data audience relation)
  (let parent (record/get data 'parent_ref)
    (append (record/create 'relation relation 'intent_id (third ref)
                           'text (record/get data 'text) 'revision (record/get data 'revision))
            (when (and parent (shared-data 'assistant parent audience))
              (record/create 'parent_id (third parent))))))

(define-function contribution-fields (ref objective goal room post audience)
  (append (objective-row objective goal audience "advances")
          (record/create 'advance_id (third ref) 'conversation_id (third room)
                         'message_id (third post))))

(define-function contribution-row (ref data origin source audience)
  (with (objective (record/get data 'intent_ref)
         goal (shared-data 'assistant objective audience)
         room (record/get data 'conversation_ref)
         post (record/get data 'message_ref))
    (when (and goal (shared-data 'assistant room audience)
               (= (third room) (record/get (objective-post origin source post audience) 'conversation_id)))
      (contribution-fields ref objective goal room post audience))))

(define-function trace-objective (fields rows origin source audience)
  (with (id (record/get fields "intent_id")
         key (when id (cwr/create--ref instance 'objective id))
         goal (when key (shared-data 'assistant key audience))
         message (record/get fields "message_id")
         room (if message (record/get (objective-post origin source
                  (cwr/create--ref instance 'message message) audience) 'conversation_id)
                  (record/get fields "conversation_id"))
         results nil)
    (unless (and (= 1 (length fields))
                 (or goal (and room (shared-data 'assistant
                       (cwr/create--ref instance 'conversation room) audience))))
      (error 'unavailable))
    (when goal (bel/push (objective-row key goal audience "self") results))
    (each (ref version readers data) rows
      (when (and (contains? readers 'assistant)
                 (all? audience (function (actor) (contains? readers actor))))
        (if (and key (identical? 'objective (second ref)) (= key (record/get data 'parent_ref)))
            (bel/push (objective-row ref data audience "child") results)
            (and (identical? 'advance (second ref))
                 (if key (= key (record/get data 'intent_ref))
                     (= room (third (record/get data 'conversation_ref)))))
            (let row (contribution-row ref data origin source audience)
              (when row (bel/push row results))))))
    (reverse results)))

(define-function write-objective (fields rows origin source audience create)
  (with (request (record/get fields "request_id")
         id (record/get fields (if create "parent_id" "intent_id"))
         target (when id (cwr/create--ref instance 'objective id))
         goal (when target (shared-data 'assistant target audience))
         text (record/get fields "text")
         message (record/get fields "message_id")
         post (when message (cwr/create--ref instance 'message message))
         kind (if create 'objective 'advance)
         receipt (list origin request)
         old (find rows (function (row) (= receipt (record/get (first (drop row 3)) 'receipt))))
         original (when old (first (drop old 3)))
         data (append (record/create 'receipt receipt 'revision 1
                       'source_ref (if old (record/get original 'source_ref) source))
                (if create (record/create 'text text 'parent_ref target)
                    (record/create 'intent_ref target 'conversation_ref origin 'message_ref post))))
    (unless (and (string? request) request (<= (length request) 64)
                 (or (not id) (and goal (= (record/get fields "revision") (record/get goal 'revision))))
                 (if create (and (= (length fields) (if id 4 2)) (string? text) text (<= (length text) 512))
                     (and (= (length fields) 4) goal post
                          (= (third origin) (record/get (objective-post origin source post audience) 'conversation_id))))
                 (or (not old) (and (identical? kind (second (first old)))
                                    (= data original)
                                    (shared-data 'assistant (first old) audience))))
      (error 'unavailable))
    (let ref (first (or old (room-store/append--objective draft-graph kind audience data)))
      (list (if create (objective-row ref data audience "self")
                (contribution-fields ref target goal origin post audience))))))

; Newest first in the log. Never expose an older, wider audience.
(define-function objective-records ()
  (with (seen nil rows nil)
    (each row (second (cwr/get--graph-state instance))
      (let ref (first row)
        (when (and (not (cwr/row-pin row)) (pair? ref) (contains? '(objective advance) (second ref))
                   (not (contains? seen ref)))
          (bel/push ref seen)
          (bel/push row rows))))
    rows))

(define-function objective-command (job name fields origin)
  (with (work (find pending-work (function (ref) (= job (to-text ref))))
         turn (cwr/read--adapter-resource assistant-reader work)
         source (record/get turn 'source_message_ref)
         audience (turn-audience (cwr/read--adapter-resource assistant-reader origin))
         input (shared-data 'assistant source audience))
    (unless (and coordination-enabled (identical? 'assistant (record/get turn 'executor_ref))
                 (identical? 'pending (record/get turn 'state))
                 (= origin (record/get turn 'conversation_ref))
                 (= origin (record/get input 'conversation_ref))
                 (contains? audience 'assistant) (provider-history? 'assistant source audience)
                 (= "open" (first (drop (get (third origin) (room-directory)) 4))))
      (error 'unavailable))
    (record/create 'results
      (if (= name "cwr_trace_intent") (trace-objective fields (objective-records) origin source audience)
          (and (contains? '("cwr_create_intent" "cwr_link_intent") name)
               (not (record/get input 'schedule_ref))
               (identical? (first room-members) (record/get input 'author_ref)))
          (write-objective fields (objective-records) origin source audience (= name "cwr_create_intent"))
          (error 'unavailable))
      'next nil)))
```

## Coordinate under a live conversation grant

Only the private worker pipe supplies the active job and operator policy.
The provider chooses a destination, request ID and text. The response
reference scopes retries across tool calls and provider restarts.

The graph log can refresh the draft and retry an edit. Reject that attempt
if the checkpoint changed since authorization. A retry with the same ID
then checks the new audience and reads the current directory and receipts.

```rbel code=coordination
(define-function coordinate-edit (change)
  (let checkpoint (first (cwr/get--graph-state instance))
    (edit (function ()
      (unless (= checkpoint (first (cwr/get--graph-state draft-graph)))
        (error 'stale-authorization))
      (change)))))
```

## Remember who stopped a response

Stop visible work and its visible delegates together. Follow the saved
parent invocation, including through completed intermediates. Unrelated
requests in the same branch keep running. Only the root owns the receipt.

```rbel code=stops
(define-function visible-work-source? (name room source)
  (try refs (visible-messages name room)
    (unless (identical? refs 'resource-unavailable) (error refs))
    (contains? refs source)))

(define-function stop-visible? (name job scope)
  (with (room (record/get job 'conversation_ref) source (record/get job 'source_message_ref))
    (if scope (and (scope room) (shared-data 'assistant source nil))
        (and (contains? room-members (text-to-symbol name))
             (visible-work-source? name room source)))))

(define-function delegated-by? (name work root scope)
  (let job (saved-data instance work)
    (let parent (record/get (saved-data instance (record/get job 'source_message_ref))
                             'parent_invocation_ref)
      (and parent (stop-visible? name job scope)
           (or (= parent root) (delegated-by? name parent root scope))))))

(define-function stop (name target source receipt time (optional scope))
  (with (thread (third target)
         work (find pending-work (function (ref)
           (let data (saved-data instance ref)
             (and (= target (record/get data 'conversation_ref))
                  (= source (third (record/get data 'source_message_ref)))
                  (stop-visible? name data scope)))))
         row (list thread source name receipt)
         prior (find stopped-work (function ((n id who key))
                  (and (= who name) (= key receipt)))))
    (if prior (if (= prior row) '("replay") '("denied"))
        work
        (with (children (filter pending-work (function (ref) (delegated-by? name ref work scope)))
               group (prepend children work)
               rows (map children (function (ref)
                 (let job (saved-data instance ref)
                   (list (third (record/get job 'conversation_ref))
                         (third (record/get job 'source_message_ref)) name "")))))
          (coordinate-edit (function ()
            (let member (if scope assistant-writer (member-session name member-writers))
              (each ref group
                (cwr/stop--response member ref (if (= ref work) receipt "")
                  (when time (rbel/capability "room/saved-time" time)))
                (mark--schedule ref "cancelled")))))
          (set pending-work (filter pending-work (function (ref) (not (contains? group ref))))
               stopped-work (append stopped-work (prepend rows row)))
          (prepend (map rows (function ((n id who key)) (list n id))) "stopped"))
        '("denied"))))

```

Keep the source and original title in the branch receipt. Carry only the
additional responders the caller has permission to include.

```rbel code=coordinate-branch
(define-function coordinate-branch (rows parent source text key participants responders)
  (with (prior (find rows (function (r) (= (take (drop r 5) 2) (list "assistant" key))))
         ref (cwr/create--ref instance 'message source)
         message (cwr/read--adapter-resource assistant-reader ref))
    (unless (and (= parent (record/get message 'conversation_ref))
                 (provider-history? 'assistant ref participants))
      (error 'unavailable))
    (if prior
        (when (same-creation? prior text (third parent) source)
          (list 'branch (first prior)))
        (let row (coordinate-edit (function ()
          (with (child (cwr/create--conversation assistant-writer
                         (cwr/get--graph-resource-ref draft-graph 'threads))
                 row (list (third child) text (third parent) source "open" "assistant" key))
            (each actor responders
              (cwr/invite--coworker assistant-writer child actor
                (append key "/" (symbol-to-text actor))))
            (room-store/save--directory draft-graph (directory-ref draft-graph) (append rows (list row)))
            row)))
          (list 'branch (first row) (desktop-row row))))))
```

Commit a post and its optional request together. Only the first delivery
enters the queue. A retry can read a completed reply even when every
worker slot is occupied.

```rbel code=coordinate-post
(define-function coordinate-post (work target text key recipient time admit)
  (with (writer assistant-writer grants (cwr/get--session-grants writer)
         sends (third (cwr/get--graph-state instance))
         prior (get (list 'assistant key) sends))
    (unless (or prior admit) (error 'busy))
    (let (source child) (coordinate-edit (function ()
      (let source (record/get (cwr/send--message writer target
                            (record/create 'send_id key 'text text) grants) 'message_ref)
        (unless prior (room-store/stamp draft-graph source time nil nil nil work))
        (list source (when recipient
          (cwr/request--invocation writer recipient 'respond_to--message
            (record/create 'request_id key 'source_message_ref source) grants))))))
      (unless prior
        (when child (set pending-work (append pending-work (list child)))))
      (if (and child (not (contains? pending-work child)))
          (with (outcome (cwr/read--adapter-resource assistant-reader (cwr/await--outcome assistant-reader child))
                 ref (record/get (record/get outcome 'result) 'reply_message_ref)
                 reply (cwr/read--adapter-resource assistant-reader ref))
            (unless (and (= source (record/get reply 'reply_to_message_ref))
                         (= target (record/get reply 'conversation_ref))
                         (provider-history? 'assistant ref
                           (turn-audience (cwr/read--adapter-resource assistant-reader target))))
              (error 'unavailable))
            (list 'answered (third source) (third ref)
                  (record/get reply 'author_ref) (record/get reply 'text)))
          (append (list (if child 'pending 'sent) (third source))
                  (unless prior (list (deliver source))))))))
```

Use the same operations for discovery and admission. A request needs
permission to post and a destination below the active conversation.
Creating a branch with other responders also requires permission to
include them. Compare the same readers used for provider history. Scheduler
joins a conversation for delivery and never receives provider context.
Keep it out of both audiences and the list of responders to invite. A
running schedule can rotate branches only in its own conversation. Recheck
the scheduling member’s access on every call, including permission discovery.

```rbel code=coordinate
; Save each edit and receipt together. Only pending turns can retry.
; A replay acknowledges the original operation without publishing a stale row.
(define-function coordinate-update (work key op id text open idle)
  (with (ref (directory-ref instance)
         receipts (record/get (saved-data instance ref) 'branch_receipts)
         prior (get key receipts)
         receipt (list key work id text)
         status (if (= op "rename") 'renamed (= op "archive") 'archived 'restored))
    (if prior (when (= prior receipt) (list status id))
        (if (= op "restore") (not open) (and open (or (= op "rename") idle)))
        (with (live (filter receipts (function (r) (contains? pending-work (second r))))
               row (update--branch id (when (= op "rename") text)
                     (if (= op "archive") "archived" (= op "restore") "open")
                     (prepend live receipt) coordinate-edit))
          (when row (list status id (desktop-row row)))))))

(define-function coordinate (job room fields rules time admit)
  (sync)
  (with (work (find pending-work (function (ref) (= job (to-text ref))))
         turn (cwr/read--adapter-resource assistant-reader work)
         origin (record/get turn 'conversation_ref)
         input (cwr/read--adapter-resource assistant-reader (record/get turn 'source_message_ref))
         schedule (record/get input 'schedule_ref)
         rows (room-directory)
         (op id request text source mention) fields
         path (room-store/ancestry rows id)
         target (cwr/create--ref instance 'conversation id)
         members (turn-audience (cwr/read--adapter-resource assistant-reader target))
         audience (turn-audience (cwr/read--adapter-resource assistant-reader origin))
         origin-path (unless (= room id) (room-store/ancestry rows room))
         ; The default scope covers only the active top-level conversation.
         rules (map rules (function ((effect actor scope action))
                  (list effect actor (if (= scope "tree") (first (or origin-path path)) scope) action)))
         allowed (function (cap)
                   (and (or (not schedule)
                            (and (= room id) (contains? '("branch" "include") cap))
                            (and (= cap "archive") (= room (third (get id rows)))))
                        (cwp/grants/permits? rules "assistant" path cap)
                        (or (not origin-path)
                            (cwp/grants/permits? rules "assistant" origin-path cap))))
         responders (filter members (function (actor)
                      (not (or (identical? actor 'assistant) (contains? room-members actor)))))
         descendant (and (not (= room id)) (contains? path room))
         open (= "open" (first (drop (get id rows) 4)))
         manage (and descendant (contains? '("rename" "archive" "restore") op) (allowed op))
         restore (and (= op "permissions") (not open) descendant (allowed "restore"))
         idle (and descendant (contains? '("permissions" "archive") op)
                   (allowed "archive")
                   (not (any? pending-work (function (ref)
                     (= target (record/get (saved-data instance ref) 'conversation_ref))))))
         send (allowed "send")
         invoke (and send descendant (allowed "invoke"))
         include (allowed "include")
         branch (and (or (not responders) include) (allowed "branch"))
         key (append "coordinate/" job "/" (if (= op "start") "send" op) "/" request)
         recipient (unless (= mention "-") (text-to-symbol mention)))
    (unless (and coordination-enabled (identical? 'assistant (record/get turn 'executor_ref))
                 (identical? 'pending (record/get turn 'state))
                 (= room (third origin))
                 (or (not schedule)
                     (let data (saved-data instance schedule)
                       ; A watch uses Scheduler for delivery only.
                       (and (identical? 'schedule (second schedule))
                            (= "running" (record/get data 'status))
                            (= work (record/get data 'response))
                            (= origin (record/get data 'target))
                            (can-schedule? (record/get data 'name) origin))))
                 (= (length members) (length audience))
                 (all? members (function (actor) (contains? audience actor)))
                 (contains? members 'assistant)
                 (= "open" (first (drop (get room rows) 4)))
                 (provider-history? 'assistant (record/get turn 'source_message_ref) members)
                 (or open manage restore))
      (error 'unavailable))
    (if (and manage admit) (coordinate-update work key op id text open idle)
        (and (= op "permissions") (not open)) '(permissions (restore))
        (= op "permissions")
        (list 'permissions (append (when send '(send)) (when invoke '(invoke))
                                   (when branch '(branch)) (when (and include (not schedule)) '(include))
                                   (when (and descendant (allowed "rename")) '(rename))
                                   (when idle '(archive))))
        (and (= op "branch") branch admit)
        (coordinate-branch rows target source text key members responders)
        (and (= op "stop") invoke)
        (with (scope (function (room-ref)
                       (with (branch-path (room-store/ancestry rows (third room-ref))
                              people (turn-audience (cwr/read--adapter-resource assistant-reader room-ref)))
                         (and (cwp/grants/permits? rules "assistant" branch-path "send")
                              (cwp/grants/permits? rules "assistant" branch-path "invoke")
                              (= (length people) (length audience))
                              (all? people (function (person) (contains? audience person))))))
               result (stop "assistant" target source key time scope))
          (when (contains? '("stopped" "replay") (first result))
            (append (list (text-to-symbol (first result)) source) (rest result))))
        (and (contains? '("send" "start") op) send
             (or (not recipient) (and invoke (contains? members recipient)
                                      (not (contains? room-members recipient)))))
        (coordinate-post work target text key recipient time admit))))
```

## Dispatch the command

The host supplies the authenticated member. Named fields keep a message
ID distinct from a conversation ID even when their order changes.
Reject missing or extra fields before looking up a session or writing.

```rbel code=reading
(set named-commands
  '((history member conversation)
    (history-page member conversation offset)
    (history-pages member conversations offset limit)
    (history-turn member conversations offset mode)
    (read-position member conversation)
    (read-through member conversation message)
    (stop-at member conversation message receipt time)
    (stop member conversation message receipt)))

(define-function valid-command-field? ((key value))
  (if (contains? '(member receipt) key) (and (string? value) value)
      (contains? '(conversation message) key) (and (integer? value) (> value 0))
      (identical? key 'mode) (contains? '("normal" "busy" "recent") value)
      (identical? key 'limit) (and (integer? value) (> value 0) (<= value 32))
      (identical? key 'conversations)
      (and (pair? value) (<= (length value) 8)
           (all? value (function (n) (and (integer? n) (> n 0)))))
      (contains? '(offset time) key) (nonnegative-integer? value)))

(define-function named-command ((op . keys) args)
  (let (input . extra) args
    (when extra (error 'invalid-command))
    (let fields (call-fields keys input 'invalid-command)
      (unless (and (= (length fields) (length keys)) (all? fields valid-command-field?))
        (error 'invalid-command))
      (with (member (record/get fields 'member)
             conversation (record/get fields 'conversation)
             message (record/get fields 'message))
        (if (identical? op 'history-turn)
            (history-turn member (record/get fields 'conversations)
                          (record/get fields 'offset) (record/get fields 'mode))
            (identical? op 'history-pages)
            (history-pages member (record/get fields 'conversations)
                           (record/get fields 'offset) (record/get fields 'limit))
            (identical? op 'history-page)
            (rest (first (history-pages member (list conversation) (record/get fields 'offset) 32)))
            (identical? op 'history)
            (message-history member (cwr/create--ref instance 'conversation conversation))
            (contains? '(stop stop-at) op)
            (stop member (cwr/create--ref instance 'conversation conversation) message
                  (record/get fields 'receipt) (record/get fields 'time))
            (list (read-position member conversation message)))))))
```

### Report action failures to the caller

A missing message and a hidden one look the same to the caller. Translate
those failures to `denied` and let unexpected errors propagate. Workers
receive a status code. Members receive the operation and request key so
they can match the error to the action.

A null address asks for the available tools. Only a text address can
invoke one. An observation with a null reason has the same meaning as
one with no reason field. Update the timer index after a schedule
change commits. Looking up a schedule leaves the timer alone.

```rbel code=action-commands
(define-function access-denied? (reason)
  (contains? '(hidden resource-unavailable unknown-resource permission-denied inaccessible-resource) reason))

(define-function worker-command (name target (source version address input . calls) personal now rules)
  (with (action (if (identical? address 'null) 'offers (string? address) address 'invalid)
         call (list source version action input (first calls)))
    (let response (edit (function ()
      (try result (worker-action name target call personal now rules)
        (if (identical? result 'request-id-conflict) '(409 "request-id-conflict")
            (identical? result 'invalid-input) '(400 "invalid-input")
            (access-denied? result) '(403 "denied")
            (error result))
        result)))
      (if (identical? (first response) 'watch-change)
          (do (index--watch (second response)) (third response))
          (identical? (first response) 'schedule-change)
          (do (index--schedule (second response)) (third response))
          response))))

(define-function reaction-command (name key target text)
  (edit (function ()
    (try result (reactions name key target text)
      (if (identical? result 'request-id-conflict) (list "reaction-error" key "request-id-conflict")
          (access-denied? result)
          (list "reaction-error" key "denied") (error result))
      result))))

(define-function observation-access (name target text)
  (try row (let reader (member-session name member-sessions)
             (let ref (cwr/create--ref instance 'message text)
               (when (contains? (session-messages reader target) ref)
                 (cwr/read--adapter-resource reader ref))))
    (if (access-denied? row)
        '("denied") (error row))
    (if row '("visible") '("denied"))))

(define-function observation-command (name key target payload enabled)
  (edit (function ()
    (with ((id . args) payload
           input (if args (list id (first args) (second args) (read--reason (third args))) payload))
      (try result (observe name key target input enabled)
        (if (access-denied? result)
            (list "observation-error" key "denied") (error result))
        result)))))
```

### Send to an open conversation

Both `send` and `ask` need an open room. Only `ask` selects a recipient.
An omitted recipient means the room assistant.

```rbel code=send-command
(define-function send-command (op name key text n target extra)
  (let row (get n (room-directory))
    (if (and row (= "open" (third (drop row 2))))
      (let recipient (when (= op "ask") (text-to-symbol (or (first (drop extra 3)) "assistant")))
        (send--message name key text recipient target (second extra)
                     (when (pair? (third extra)) (third extra))))
      '("conflict"))))
```

### Show pending and stopped responses

A member can see a response in these lists only while they can see its
source message. Check each source against its own conversation.

```rbel code=visible-work
(define-function visible-pending (name)
  (replay-rows pending-work (function (ref)
    (with (data (saved-data instance ref)
           room (record/get data 'conversation_ref)
           source (record/get data 'source_message_ref))
      (when (visible-work-source? name room source)
        (list (third room) (third source))))) t))

(define-function visible-stops (name)
  (replay-rows stopped-work (function (row)
    (when (visible-work-source? name (cwr/create--ref instance 'conversation (first row))
                                    (cwr/create--ref instance 'message (second row)))
      row)) t))
```

### Describe the Desktop session

The greeting lists the operations the host supports. Only a room with
an assistant can invite another coworker or run scheduled work.

```rbel code=desktop-catalog
; The sidebar needs the latest post and the latest non-self post even
; when the newest message is our own. Never count pre-join references.
(define-function directory-index (name attention rows)
  (with (session (member-session name member-sessions)
         (actor graph) (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
         checkpoint (first (cwr/get--graph-state graph))
         data (function (ref) (third (rest (cwr/read--application graph actor ref checkpoint)))))
    (replay-rows rows (function ((room . metadata))
      (with (thread (data (cwr/create--ref graph 'conversation room))
             refs (thread-messages name thread)
             tail (reverse refs)
             latest (if tail (third (first tail)) 0)
             posted 0 other 0 own nil alerts nil)
        (if attention
          (do
            ; Preserve attribution and bounded notification previews even when
            ; the referenced requests have not been paged into the timeline.
            (map refs (function (ref)
              (with (message (data ref)
                     author (record/get message 'author_ref)
                     schedule (record/get message 'schedule_ref)
                     owner (if (and schedule (identical? author 'scheduler)) (first (third schedule)) author)
                     source (record/get message 'reply_to_message_ref)
                     text (record/get message 'text))
                (set latest (third ref) posted (or (room-store/posted-time message) 0))
                (when (= name (symbol-to-text owner)) (set own (prepend own latest)))
                (unless (= name (symbol-to-text author))
                  (set other latest)
                  (when (if source (contains? own (third source)) (starts-with? text "@"))
                    (set alerts (prepend alerts (list latest (symbol-to-text author) (take text 180)
                                                       (if source (third source) 0) posted))))))))
            (list room (or own 'empty-list) (or (reverse alerts) 'empty-list)))
          (do
            (while (and tail (= other 0))
              (with (ref (first tail) message (data ref))
                (when (= latest (third ref)) (set posted (or (room-store/posted-time message) 0)))
                (unless (= name (symbol-to-text (record/get message 'author_ref))) (set other (third ref))))
              (set tail (rest tail)))
            (list room (length refs) latest other posted))))))))

(define-function history-index (name attention)
  (directory-index name attention (member-directory name)))

(define-function desktop-capabilities (enabled)
  (let capabilities '("capabilities-v1" "thread-source-v1" "conversation-metadata-v1" "conversation-intent-v1" "intent-chain-v1"
                      "observations-v1" "observation-stream-v1" "reactions-v1" "reaction-stream-v1"
                      "attach" "create-channel" "create" "rename" "archive"
                      "list-coworkers" "duplicate-coworker" "edit-coworker"
                      "rbel-list-coworkers" "rbel-duplicate-coworker")
    (append capabilities (when enabled '("invite-coworker" "schedule-clock-v1")))))

; The serialized writer owns one graph. Keep at most one projection per
; authorized actor at the current checkpoint. Even a post can change
; announcement visibility, so invalidate on every committed change.
(define-function desktop-reader (name)
  (with (session (member-session name member-sessions)
         (actor graph) (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
         checkpoint (first (cwr/get--graph-state graph)))
    (unless (= checkpoint desktop-checkpoint)
      (set desktop-catalogs nil desktop-positions nil desktop-checkpoint checkpoint))
    (list session actor graph checkpoint)))

(define-function desktop-catalog (name enabled)
  (with (actor (second (desktop-reader name))
         hit (get actor desktop-catalogs))
    (list (desktop-capabilities enabled)
      (if hit (second hit)
        (let rows (catalog name)
          (set desktop-catalogs (prepend desktop-catalogs (list actor rows)))
          rows)))))

; A subscription may follow a pinned sidebar or an intervening write.
; Only reuse a directory checked for this actor at this writer checkpoint.
(define-function desktop-read-positions (name)
  (with ((session actor graph checkpoint) (desktop-reader name)
         hit (get actor desktop-positions))
    (if hit (second hit)
      (with (entry (get actor desktop-catalogs)
             rooms (if entry (second entry) (member-directory name))
             rows (replay-rows rooms (function ((room . metadata))
               (let ref (cwr/create--ref graph 'read-position (list actor room))
                 (list room (position-through session graph ref checkpoint))))))
        (set desktop-positions (prepend desktop-positions (list actor rows)))
        rows))))

; Begin generated sidebar
(define-function i2-sidebar (member enabled)
  (with (rows (member-directory member)
         result (record/create 'capabilities (desktop-capabilities enabled)
                               'conversations (or (directory-catalog member desktop-row rows) 'empty-list)
                               'historyIndex (or (directory-index member nil rows) 'empty-list)))
    (list (record/get result 'capabilities) (record/get result 'conversations)
          (record/get result 'historyIndex))))
; End generated sidebar
```

### Read one thread source

Resolve the parent and post from the authorized thread. The client never
chooses either. Apply the same join cutoff as history before returning any
content. The serialized store runs this read at one checkpoint.

```rbel code=thread-source
; Begin generated thread source
(define-function i2-source-row (parent source message)
  (json/encode
    (record/create
      "author" (symbol-to-text (record/get message 'author_ref))
      "files" (room-store/message-files message)
      "id" source
      "parent" parent
      "reply" (or (third (record/get message 'reply_to_message_ref)) 0)
      "text" (record/get message 'text))
    '(("type" "object")
      ("properties"
        (("author" (("type" "string")))
         ("files" (("type" "array") ("items" (("type" "array") ("items" (("type" "string")))))))
         ("id" (("type" "integer")))
         ("parent" (("type" "integer")))
         ("reply" (("type" "integer")))
         ("text" (("type" "string"))))))))
; End generated thread source

; Begin generated history page
(define-function i2-page (member room before)
  (let (continuation page) (history-turn member (list room) before "recent")
    (let result (record/create 'room (first page) 'rows (or (drop page 2) 'empty-list) 'start (second continuation))
      (list (record/get result 'room) (record/get result 'start) (record/get result 'rows)))))
; End generated history page

(define-function thread-source (name room)
  (with (session (member-session name member-sessions)
         row (get room (room-directory))
         metadata (and row (cwr/read--conversation-metadata session nil row))
         parent (record/get metadata 'parent 0)
         source (record/get metadata 'source 0))
    (when (and (> parent 0) (> source 0))
      (with (target (cwr/create--ref instance 'conversation parent)
             thread (cwr/read--adapter-resource session target)
             ref (cwr/create--ref instance 'message source))
        (when (contains? (thread-messages name thread) ref)
          (let message (cwr/read--adapter-resource session ref)
            (when (= target (record/get message 'conversation_ref))
              (i2-source-row parent source message))))))))
```

### Route positional commands

The remaining commands share positional slots. For a send, the first
four values are the operation, sender, request key and text. The next
value selects the conversation and defaults to room 1.

```rbel code=positional
(define-function handle--positional-command (args enabled)
  (let (op name key text . extra) (append args '(nil nil nil nil))
    (with (n (or (first extra) 1)
           target (cwr/create--ref instance 'conversation n))
    (if (and enabled coordination-enabled (= op "coordinate"))
        (safe (coordinate name n key text (second extra) (= (third extra) 1)))
        (= op "govern")
        (safe (govern name n text (second extra) (third extra)))
        (= op "conversation-metadata")
        (edit (function () (metadata-reply name key target text (second extra))))
        (= op "conversation-intent")
        (list key (third target)
          (edit (function ()
            (conversation-intent (safe (member-session name member-sessions)) target text (second extra)))))
        (and enabled (= op "worker-action"))
        (worker-command name target text (second extra) (third extra) (first (drop extra 3)))
        (= op "reactions")
        (reaction-command name key target text)
        (= op "observation-access")
        (observation-access name target text)
        (= op "observations")
        (observation-command name key target text enabled)
        (= op "log-position") (list (sync))
        (and enabled (= op "start-scheduled")) (start--scheduled-response name key)
        (and enabled (= op "idle-wakes")) (idle-wakes key name)
        (and enabled (= op "schedules")) (schedules name)
        (and enabled (= op "next-time")) (next-time)
        (and enabled (= op "wake")) (wake name)
        (and enabled (schedule-command? op))
        (handle--schedule op name key text target (second extra) (third extra))
        (= op "invite-coworker")
        (if (and enabled (get n (room-directory)))
            (invite--coworker name key text target)
            (list "conflict" key "invalid-conversation"))
        (= op "list-coworkers") (list--coworkers name)
        (contains? '("duplicate-coworker" "edit-coworker") op)
        (change--coworker op name key text (first extra))
        (= op "directory") (map (room-directory) desktop-row)
        (= op "member-row") (member-row name key)
        (= op "catalog-read")
        (catalog-rows name history-row)
        (= op "reaction-history") (reaction-history name)
        (= op "i2-historyPage")
        (try problem
             (let (room start rows) (i2-page name key text)
               (list "ok" start rows))
             (if (access-denied? problem) '("unavailable") '("error")) problem)
        (= op "i2-threadSource")
        (try problem (let payload (thread-source name key)
                       (if payload (list "ok" payload) '("unavailable")))
             (if (access-denied? problem) '("unavailable") '("error")) problem)
        (= op "desktop-catalog") (desktop-catalog name enabled)
        (= op "catalog") (catalog)
        (= op "create-channel") (desktop-row (create--conversation name key text 0 0 nil))
        (or (= op "create") (= op "ensure-branch"))
        (desktop-row (create--conversation name key text n (second extra) (= op "ensure-branch")))
        (= op "rename") (desktop-row (update--branch n text nil))
        (= op "archive") (desktop-row (update--branch n nil "archived"))
        (= op "restore") (desktop-row (update--branch n nil "open"))
        (and enabled coordination-enabled (= op "intent-graph"))
        (safe (edit (function () (objective-command name key (read--list-field text) target))))
        (and enabled (= op "discover"))
        (safe (discover name key (read--list-field text) target))
        (and enabled (= op "undelivered"))
        (undelivered target name key text (second extra))
        (= op "history-index") (history-index name nil)
        (= op "history-attention") (history-index name t)
        (= op "positions") (desktop-read-positions name)
        (= op "lookup-send")
        (or (send-receipt name key text target (when (pair? (third extra)) (third extra)))
            '("maintenance"))
        (= op "files")
        (let ref (cwr/create--ref instance 'message key)
          (safe
            (when (and (get n (room-directory)) (contains? (visible-messages name target) ref))
              (room-store/message-files (cwr/read--adapter-resource (member-session name member-sessions) ref)))))
        (or (= op "send") (and enabled (= op "ask")))
        (send-command op name key text n target extra)
        (and enabled (= op "next")) (if pending-work '(t) nil)
        (and enabled (= op "pending"))
        (visible-pending name)
        (and enabled (= op "stops"))
        (visible-stops name)
        (and enabled (= op "job-count")) (list (length pending-work))
        (and enabled (= op "jobs"))
        (map pending-work (function (work)
          (if (= name "worker") (job-details work) (take (job-details work) 5))))
        (and enabled (= op "reply"))
        (reply name key text (read--list-field (second extra)) (third extra))
        (error 'invalid-command)))))
```

```rbel code=dispatch
(define-function handle--request (args enabled)
  (let spec (find named-commands (function (item) (= (first args) (symbol-to-text (first item)))))
    (if (and spec (or enabled (not (contains? '(stop stop-at) (first spec)))))
        (named-command spec (rest args))
        (handle--positional-command args enabled))))
```

## Write the reply

### Send the next turn to the worker

The worker receives the requester as the author of a scheduled question.
Earlier messages and branch sources retain their original authors.
Work updates and Desktop replay versions stay out of the model's history.

```rbel code=worker-message
(define-function worker-message (message (optional requester))
  (let source (record/get message 'reply_to_message_ref)
    (list (symbol-to-text (or requester (record/get message 'author_ref)))
          (record/get message 'text) (record/get message 'quote)
          (wire-ref (record/get message 'message_ref)) (if source (wire-ref source) 'empty-list)
          (or (room-store/posted-time message) 0) (or (room-store/message-files message) 'empty-list))))

(define-function worker-reply (turn)
  (with (question (record/get turn 'question)
         schedule (when question (record/get question 'schedule_ref))
         parent (record/get turn 'parent)
         origin (record/get turn 'origin))
    (list (record/get turn 'instructions)
          (or (replay-rows (record/get turn 'history) worker-message) 'empty-list)
          (if question (worker-message question (when schedule (first (third schedule)))) 'empty-list)
          (or (when origin (safe (worker-message origin))) 'empty-list)
          (or (record/get turn 'model) 'null)
          (if question (record/get question 'version_ref) 0)
          (if question
              (list (record/get turn 'title) (if schedule "schedule" "mention")
                    (if parent (list (record/get parent 'id) (record/get parent 'title)
                                     (or (record/get parent 'source) 0)) 'empty-list)
                    (record/get turn 'summary)
                    (if (and schedule (identical? (second schedule) 'watch))
                        (third (record/get (saved-data instance schedule) 'branch)) 0)
                    (or (record/get turn 'chain) 'empty-list))
              'empty-list))))
```

### Return intent to a member or a worker

Desktop needs the conversation number and editor. A worker reads only
the revision and bullets. Both receive an empty list before the first edit.

```rbel code=intent-reply
(define-function intent-reply ((key room data))
  (if (string? data) (list "conversation-intent-error" key data)
      (list "conversation-intent" key room (record/get data 'revision)
            (record/get data 'editor) (or (record/get data 'bullets) 'empty-list))))
```

### Describe the actions available to Codex

The active turn determines which tools to offer. The tool descriptions
use the host's schema names. None of these actions reports progress.

```rbel code=worker-offers
(define-function offer-observation ((offered contract) source version)
  (record/create
    "address" offered
    "description" (append (record/get contract 'description)
      " Only when explicitly asked. Supply integer score and optional string reason. The active message and version are bound by the host.")
    "input" '(("score" (("type" "integer") ("minimum" -3) ("maximum" 3) ("required" t)))
              ("reason" (("type" "string") ("maxLength" 2000))))
    "output" '(("grade_ref" "resource") ("version_ref" "integer"))
    "progress" 'null "message" source "version" version))

(define-function offer-reaction ((reaction-address reaction-contract) source version)
  (record/create
    "address" reaction-address
    "description" (record/get reaction-contract 'description)
    "input" '(("operation" (("type" "string") ("enum" ("add" "remove")) ("required" t)))
              ("emoji" (("type" "string") ("required" t))))
    "output" '(("checkpoint_ref" "integer"))
    "progress" 'null "message" source "version" version))

(define-function delivery-offer ((action description inputs))
  (record/create "address" (delivery-address action) "description" description
    "input" (or (map inputs (function ((key type required))
                  (list (symbol-to-text key)
                    (append (record/create "type" (symbol-to-text type))
                            (when required '(("required" t)))))))
                'empty-list)
    "output" (if (identical? action 'list--watches) '(("watches" "array"))
                 (get action notification-actions) '(("request_id" "string") ("status" "string"))
                 (identical? action 'list--schedules) '(("schedules" "array"))
                 '(("id" "string") ("status" "string") ("due_ms" "integer")
                   ("interval_ms" "integer") ("instruction" "string")))
    "progress" 'null))

(define-function offer-details (prefix spec)
  (with ((action description output required optional) spec
         fields (participant-keys spec))
    (record/create "address" (append prefix (symbol-to-text action)) "description" description
      "input" (map fields (function (field)
        (list (symbol-to-text field) (append
          (record/create "type" (if (contains? '(text summary section) field) "string" "integer"))
          (unless (contains? optional field) '(("required" t)))))))
      "output" (append '(("revision" "integer"))
                  (when output (list (map output symbol-to-text))))
      "progress" 'null)))

```

Action replies include only the fields promised by the tool. A schedule
receipt includes the instruction and timing. A one-time schedule has
an interval of zero. The owner and internal resource references stay
in the store.

```rbel code=worker-action-reply
(define-function worker-action-reply (result)
  (let (kind data . extra) result
    (if (identical? kind 'offers)
        (let (source version observation reaction scheduler? notifications?) extra
          (list 200 (append
            (when observation (list (offer-observation observation source version)))
            (when reaction (list (offer-reaction reaction source version)))
            (map participant-actions (function (item) (offer-details data item)))
            (when scheduler? (map schedule-actions delivery-offer))
            (when notifications? (map notification-actions delivery-offer)))))
        (identical? kind 'watches)
        (list 200 (record/create "watches" (or data 'empty-list)))
        (identical? kind 'schedules)
        (list 200 (record/create "schedules" (or data 'empty-list)))
        (identical? kind 'schedule)
        (list 200 (record/create "id" (first extra) "status" (record/get data 'status)
                    "due_ms" (record/get data 'due) "interval_ms" (or (record/get data 'interval) 0)
                    "instruction" (record/get data 'instruction)))
        (identical? kind 'intent)
        (list 200 (record/create "revision" data "bullets" (or (first extra) 'empty-list)))
        (identical? kind 'summary)
        (list 200 (record/create "revision" data "summary" (first extra)))
        (identical? kind 'added)
        (list 200 (record/create "revision" data "bullet" (first extra)))
        (identical? kind 'saved)
        (list 200 (record/create "revision" data))
        (identical? kind 'reacted)
        (list 200 (record/create "checkpoint_ref" data))
        (identical? kind 'observed)
        (list 200 (record/create "grade_ref" (wire-ref data) "version_ref" (first extra)))
        result)))
```

### Return a discovery page or coordination result

A successful search can return no matches and still have a cursor.
A permissions check can likewise succeed with no allowed operations.
Keep those empty lists distinct from a rejected request.

```rbel code=tool-replies
(define-function discovery-row (row)
  (map row (function ((key value))
    (list (symbol-to-text key)
          (if (identical? key 'author) (symbol-to-text value) value)))))

(define-function discovery-reply (page)
  (if (not page) 'null
      (with (conversation (record/get page 'conversation)
             next (record/get page 'next))
        (append (when conversation (record/create "conversation" (discovery-row conversation)))
                (record/create
                  "results" (or (map (record/get page 'results) discovery-row) 'empty-list)
                  "next" (if next (discovery-row next) 'null))))))

(define-function coordination-reply (result)
  (if (not result) '("denied")
      (let (status . fields) result
        (if (identical? status 'permissions)
            (list "permissions" (or (map (first fields) symbol-to-text) 'empty-list))
            (identical? status 'answered)
            (let (source reply author text) fields
              (list "answered" source reply (symbol-to-text author) text))
            (prepend fields (symbol-to-text status))))))
```

### Write empty and optional fields

An empty history needs no values,
so the writer sends `(messages)`. Within a message, `empty-list` tells
the writer to send `()` for missing files and `""` means empty text.

A grade without a reason carries null. An empty set of readers, grades
or reactions carries an empty list. Each room keeps its place in a
reaction history even when it has no visible reactions.

A schedule receipt carries the request key even on conflict. Desktop
receives only the public schedule fields. A pending schedule has neither
a source message nor a reason for skipping it, so both slots carry null.

Each roster row pairs a reference with its action names. Scheduler
has no actions, so its row is `("scheduler" ())`. A coworker change
returns the event, receipt and either a reference or a conflict reason.
Chat adds field names when it writes the client reply.

The [chat test](test_chat.rbel.md) checks the empty history frame with
the same writer the host uses.

```rbel code=write-reply
(define-function schedule-reply ((key data))
  (if data
      (list "schedule" key (record/get data 'status) (record/get data 'due)
            (third (record/get data 'target)) (record/get data 'instruction)
            (or (record/get data 'source) 'null) (or (record/get data 'reason) 'null))
      (list "conflict" key)))

(define-function coworker-frame ((ref actions))
  (list (symbol-to-text ref) (or (map actions symbol-to-text) 'empty-list)))

(define-function coworker-change-frame ((event key result))
  (list (symbol-to-text event) key (symbol-to-text result)))

(define-function grade-frame ((ref grader version score reason))
  (list (wire-ref ref) (symbol-to-text grader) version score (or reason 'null)))

(define-function observation-reply (result)
  (let (event key . fields) result
    (if (= event "observed") (list event key (grade-frame (first fields)))
        (= event "observations")
        (let (version message readers grades) fields
          (list event key version (desktop-message message)
                (or (map readers symbol-to-text) 'empty-list)
                (or (map grades grade-frame) 'empty-list)))
        result)))

(define-function reply-values (operation result)
  (if (= operation "undelivered") (worker-reply result)
      (= operation "conversation-intent") (intent-reply result)
      (= operation "worker-action") (worker-action-reply result)
      (= operation "list-coworkers") (map result coworker-frame)
      (contains? '("duplicate-coworker" "edit-coworker") operation)
      (coworker-change-frame result)
      (= operation "observations") (observation-reply result)
      (and (= operation "reactions") (= (first result) "reactions"))
      (list "reactions" (second result) (or (third result) 'empty-list))
      (= operation "reaction-history") (map result (function (room) (or room 'empty-list)))
      (contains? '("discover" "intent-graph") operation) (list (discovery-reply result))
      (= operation "coordinate") (coordination-reply result)
      (schedule-command? operation) (schedule-reply result)
      (= operation "next-time") (list (or result 'null))
      result))

(define-function write--reply (operation result)
  (with (values (reply-values operation result)
         kind (if (= operation "history") "messages"
                (= operation "catalog-read") "conversations"
                (= operation "read-through") "read-position"
                operation))
    (rbel/write-text (rbel/capability "write-call" (prepend values kind)) rbel/stdout))
  (rbel/write-text (list \lf) rbel/stdout))
```

## Open the graph before accepting work

The role selects the roster and determines whether the assistant can
respond. When enabled, the host recovers pending and stopped requests
before it announces that the graph is ready.

```rbel code=startup
(define-function configure-room (role)
  (set coordination-enabled (and role (starts-with? (symbol-to-text role) "coordinate-")))
  (when coordination-enabled (set role (text-to-symbol (drop (symbol-to-text role) 11))))
  (set room-members (if (identical? role 'protocol-prod) '(dan jose)
                         (identical? role 'protocol-eng) '(randall jose)
                         (identical? role 'launch) '(randall dan justin jose)
                         (identical? role 'team) '(randall dan justin) '(randall dan)))
  (let enabled (contains? '(assistant team launch protocol-prod protocol-eng) role)
    ; Restore the stored profile even when tools are disabled or policy is removed.
    (let header (second (log/read "log" 0))
      (when (and enabled header)
        (set coordination-enabled (starts-with? (reverse (third header)) (reverse "-coordination-v1")))))
    enabled))

; A separate host follows committed rows only. Never initialize an empty
; graph, run recovery, or install writers and executors on this path.
(define-function open-reader ((optional role nil))
  (let enabled (configure-room role)
    (set reader-enabled enabled instance (create--graph enabled)
       sidebar-position nil sidebar-cache nil
       sync (graph-log/reader instance "log" (log-revision enabled))
       first-conversation (cwr/create--ref instance 'conversation 1)
       member-sessions (map room-members (function (name) (cwr/open--session instance name)))))
  (write--reply "ready" nil)
  nil)
(export open-reader)

; Prepare the immutable event groups once, off the connection loop.
; Socket-specific capabilities, UUID conversion and replay stay per peer.
(define-function sidebar-batches (rows frame)
  (let batches nil
    (while rows
      (set batches (prepend batches (map (take rows 32) frame))
           rows (drop rows 32)))
    (or (reverse batches) 'empty-list)))

(define-function prepare-sidebar ((capabilities catalog index))
  (with (rows (unless (identical? catalog 'empty-list) catalog)
         rooms (map rows first)
         open (map (filter rows (function (row) (= "open" (first (drop row 4))))) first))
    (list capabilities (or rooms 'empty-list) (or open 'empty-list)
          (sidebar-batches rows (function (row) (list "conversation" row 'null)))
          (sidebar-batches (unless (identical? index 'empty-list) index)
            (function (row) (list "history-index" row))))))

; At most one authorized result per roster member for this reader's current
; pin. Revalidate the writer position in chat even when this lookup hits.
(define-function pinned-sidebar (member)
  (let hit (get member sidebar-cache)
    (if hit (second hit)
      (let value (prepare-sidebar (i2-sidebar member reader-enabled))
        (set sidebar-cache (prepend sidebar-cache (list member value)))
        value))))

(define-function pin-reader ()
  (let position (sync)
    (unless (= position sidebar-position)
      (set sidebar-cache nil sidebar-position position))
    position))

; Refresh only between replays. Every page until the next pin reads the
; same in-memory state without holding a SQLite transaction open.
(define-function read-turn ()
  (let line (rbel/read-line rbel/stdin)
    (when line
      (let command (read--command line)
        (if (= command '("pin")) (write--reply "pin" (list (pin-reader)))
            (= (first command) "i2-sidebar")
            (write--reply "i2-sidebar" (pinned-sidebar (second command)))
            (contains? '("history-page" "history-pages" "history-turn" "history-attention" "reaction-history" "i2-historyPage") (first command))
            (write--reply (first command) (handle--request command nil))
            (error 'invalid-reader-command)))
      t)))
(export read-turn)

(define-function open ((optional role nil) (optional cache))
  (let enabled (configure-room role)
    (open--sessions enabled cache)
    (set pending-work nil timers nil watches nil)
    (when enabled (recover))
    (write--reply "ready" nil)
    (bel/whilet line (rbel/read-line rbel/stdin)
      (let command (read--command line)
        (write--reply (first command) (handle--request command enabled))))))
(export open)
```
