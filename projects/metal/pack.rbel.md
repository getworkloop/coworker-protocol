# Metal • renewal decisions

Each request owns an immutable proposal, team snapshot and source transcript.
Each seeded team has one request. Only the renewal has an exception
workflow. A decision closes the request and queues work in one revision.
Scout can consume that queue once, only after the corresponding decision.

```rbel code
(namespace metal)
(require "~cwr")
(require "~@/areas/cwp/compile-entity.rbel.md")
(require "~@/projects/teamworkloop/i2/views.rbel.md")

(set proposal '((team text) (lead text) (intent text) (title text) (due text)
                (summary text) (topic text) (health text) (usage text) (buyer text)))
(set fields (append proposal
  '((outcome (enum pending approved declined changes))
    (direction text) (stage (enum blocked queued prepared))
    (result text))))
(set submit
  (record/create 'mode 'create
    'input (append proposal '((workspace (ref ~workspace)) (worker (ref ~coworker))))
    'allow '(can-append? actor (input workspace) requests)
    'set (append (map proposal (function ((key kind)) (list key (list 'input key))))
                 '((outcome (constant pending)) (stage (constant blocked))
                   (direction (constant "")) (result (constant ""))))
    'link '((approver actor) (agent (input worker)) (workspace (input workspace)))))

(define-function decision (status)
  (record/create 'mode 'update 'input '((direction text)) 'allow 'approver
    'require '(and (= topic (constant "Acme renewal")) (= outcome (constant pending)))
    'set (list (list 'outcome (list 'constant status))
               '(direction (input direction)) '(stage (constant queued)))))
(define-function prepare (status message)
  (record/create 'mode 'update 'allow 'agent
    'require (list 'and (list '= 'outcome (list 'constant status)) '(= stage (constant queued)))
    'set (list '(stage (constant prepared)) (list 'result (list 'constant message)))))
(set actions (record/create
  'submit submit 'approve (decision 'approved) 'decline (decision 'declined)
  'revise (decision 'changes)
  'draft (prepare 'approved "Drafted a two-year offer at $102,000/year for Maya Patel to review. Acme has not accepted.")
  'standard (prepare 'declined "Prepared terms at the 10% limit, $108,000/year. Maya Patel will review.")
  'rework (prepare 'changes "Returned to Scout and Maya Patel for revision before another decision.")))
(set request (record/create 'name '~request 'fields fields
  'relationships '((workspace (one ~workspace) (inverse (ordered-many requests)))
                   (approver (one ~coworker)) (agent (one ~coworker)))
  'derived '((open? ((type boolean) (value (= outcome (constant pending))))))
  'read-policy (record/create 'allow '(approver agent)
    'fields (list (list (append (map fields first) '(open?)) '(approver agent)))
    'links '((approver (approver agent)) (agent (approver agent)) (workspace (approver agent))))
  'mutations actions))
```

## Publication and graph

The UUIDs belong to this fixture. The seed operator and worker each use a
separate grant. The second CEO session has its own CWR session handle.
Scout gets the approve capability in this fixture to exercise denial by
committed role even when a grant alone would permit a write.

```rbel code
(set pins
 '((types
   ((request ((publisher metal)
      (pin ((type_ref cwp://01950000-0000-7000-8000-000000000001)
            (definition_ref cwp://01950000-0000-7000-8000-000000000001@01950000-0000-7000-8000-000000000011)))))
    (workspace ((publisher metal)
      (pin ((type_ref cwp://01950000-0000-7000-8000-000000000002)
            (definition_ref cwp://01950000-0000-7000-8000-000000000002@01950000-0000-7000-8000-000000000012)))
      (fields ((name text)))
      (derived ((remaining ((type integer) (value (count (filter requests open?)))))))))
    (coworker ((publisher team)
      (pin ((type_ref cwp://01950000-0000-7000-8000-000000000003)
            (definition_ref cwp://01950000-0000-7000-8000-000000000003@01950000-0000-7000-8000-000000000013)))
      (participant t) (fields nil)))))
   (relationships nil)))
(define-function allocate (owner name purpose)
  (append "01950000-0000-7000-8000-0000000000"
    (if (= purpose 'logical) "2" "3")
    (or (record/get '((workspace "1") (approver "2") (agent "3")) name) (error 'unknown-link))))
(set publication (cwp/compile--entity request pins allocate))
(set people (map '(usman scout) (function (person)
  (cwp/define--coworker (record/create 'ref person 'integrations (list (list person 'local 'session))
                                      'default_integration person)))))
(set pack (cwp/define--pack (record/create 'ref 'metal 'coworkers people 'entity_schema publication
  'capabilities '(read-resource write-entities define-entities submit append-requests
                  approve decline revise draft standard rework))))
(set graph (cwr/create--graph pack 'usman
 '((ref demo) (runtime_ref local)
   (grants ((seed usman (read-resource write-entities define-entities submit append-requests))
            (decide usman (read-resource write-entities approve decline revise))
            (inspect scout (read-resource write-entities approve))
            (simulate scout (read-resource write-entities draft standard rework)))))
 '((local session nil))))
(set owner (cwr/open--session graph 'usman))
(set worker (cwr/open--session graph 'scout))
(set workspace '(demo workspace "01950000-0000-7000-8000-000000000040"))
(define-function revision (id suffix)
  (text-to-symbol (append "cwp://" id "@01950000-0000-7000-8000-0000000000" suffix)))
(set created (cwr/write--entity-revisions owner
  (list (list (revision (third workspace) "50")
    (record/get (cwp/resolve--entity-name publication 'metal '~workspace) 'definition_ref)
    '((name "Metal") (requests nil)) '(usman scout))) '(seed)))
```

## Five pending decisions

The transcript is scoped to the proposal. The account review contains
two child conversations, with no external API or customer contact.

```rbel code
(set fixtures
 '(("1" "Customer Success" "Scout" "Retain at least 95% of customers while protecting renewal margins."
    "Approve 15% off Acme’s renewal" "Today"
    "Acme renews in 14 days. The team can offer 10% off $120,000. At 15% the price is $102,000/year for two years, an extra $12,000 concession over the term."
    "Acme renewal" "Usage fell before renewal. I checked the account and contacted Maya Patel."
    "Weekly active seats fell from 100 to 58 in four weeks, down 42%. No open support incidents explain the drop."
    "Acme is trying a cheaper vendor. Their buyer would consider two years at $102,000 a year.")
   ("2" "Engineering" "Forge" "Keep sign-in reliable during the passkey rollout."
    "Add $4,000 for launch capacity" "Today" "Load tests show a shortfall during launch week." "Cloud capacity" "" "" "")
   ("3" "Sales" "Piper" "Tailor enterprise proposals to each buyer."
    "Extend Northstar’s payment terms" "Tomorrow" "Northstar requests 60 days. Sales can authorize 30." "Northstar terms" "" "" "")
   ("4" "Marketing" "Echo" "Help customers complete their first setup."
    "Move $8,000 into the launch campaign" "Dec 31" "Transfers over $5,000 need your approval." "Launch budget" "" "" "")
   ("5" "Operations" "Ledger" "Reconcile vendor spending before month-end."
    "Renew the data warehouse contract" "Jan 4" "The vendor offers $36,000 for one year. The signing limit is $30,000." "Warehouse renewal" "" "" "")))
(define-function target (n) (list 'demo 'request (append "01950000-0000-7000-8000-00000000004" n)))
(set renewal (target "1"))
(set seeded (each fixture fixtures
  (with (n (first fixture) ref (target n)
         input (append (bel/map list (map proposal first) (rest fixture))
                       (record/create 'workspace workspace 'worker 'scout)))
    (cwr/mutate--entity owner ref 'submit input '(seed)
      (revision (third ref) (append "6" n)) (revision (third workspace) (append "5" n))))))
```

## A single authorized dashboard projection

The compiler pins the ordered collection and validates each text input
against the update declaration. The server supplies the target and revision.
A blank direction is a valid text value.

```rbel code
(set buttons '((approve "Approve") (decline "Decline") (revise "Request changes")))
(set commands (map buttons (function ((key label))
  (list key (record/create 'label label 'input '((direction (text)))
                           'invoke (list key '(direction (input direction))))))))
(set views (record/create
  '~dashboard '((name ~dashboard) (entity ~workspace)
    (body ((name heading) (remaining number) (requests (list (row ~entry))))))
  '~entry (record/create 'name '~entry 'entity '~request
    'body (append (map proposal (function ((key type)) (list key 'text)))
      '((outcome badge) (stage badge) (direction text) (result text) (approver person)))
    'actions commands)
  '~queue '((name ~queue) (entity ~request) (body ((stage badge) (outcome badge))))))
(set dashboard (i2/compile--view publication 'metal views '~dashboard))
(set queue (i2/compile--view publication 'metal views '~queue))
(define-function advance ()
  (with (job (i2/read--view worker '(simulate) queue (third renewal))
         name (record/get '((approved draft) (declined standard) (changes rework))
                           (record/get job 'outcome)))
    (when (= 'queued (record/get job 'stage))
      (cwr/mutate--entity worker renewal name nil '(simulate) (revision (third renewal) "72")))))
```

## Lower the view into keyed controls

Each disclosure is local navigation. All five sections share one delivery.
The proposal key stays stable when it moves from inbox to history.

```rbel code
(define-function controls (actor data)
  (with (result nil rows (record/get data 'requests)
         pending? (function (row) (= 'pending (record/get row 'outcome)))
         history (filter rows (function (row) (not (pending? row)))))
    (define-function emit (entry) (bel/push entry result))
    (define-function group (label key meta)
      (emit (list "group" label key meta)))
    (define-function end () (emit '("end")))
    (define-function line (label value) (emit (list "line" value label)))
    (define-function evidence (row)
      (group "Review account health" "health" "Completed")
      (line "Scout" (record/get row 'health))
      (group "Check product usage" "usage" "Completed")
      (line "Analytics" (record/get row 'usage))
      (end)
      (group "Consult Maya Patel" "buyer" "Completed")
      (line "Maya Patel" (record/get row 'buyer))
      (end)
      (end))
    (define-function receipt (row)
      (line "Usman Gul · Proposal 1" (to-text (record/get row 'outcome)))
      (unless (= "" (record/get row 'direction)) (line "Direction" (record/get row 'direction)))
      (line "Scout" (if (= 'queued (record/get row 'stage))
                      "Follow-up queued" (record/get row 'result))))
    (define-function entry (row)
      (with (topic (record/get row 'topic) pending (pending? row))
        (group (if pending (record/get row 'title) topic) topic
          (if pending (record/get row 'due) (to-text (record/get row 'outcome))))
        (line (record/get row 'team) (record/get row 'summary))
        (when (= topic "Acme renewal")
          (unless pending (receipt row))
          (when (and pending (= actor (record/get row 'approver)))
            (emit '("input" "Optional direction · 280 characters max" "proposal-1")))
          (evidence row)
          (when (and pending (= actor (record/get row 'approver)))
            (each (key spec) commands
              (emit (list "command" (record/get spec 'label) (to-text key) "proposal-1")))))
        (end)))
    (emit (list "session" (if (= actor 'usman) "Usman Gul · CEO" "Scout")))
    (emit (list "heading" (record/get data 'name)))
    (emit (list "number" (to-text (record/get data 'remaining)) "Inbox"))
    (emit '("section" "Decision requests"))
    (each row (filter rows pending?) (entry row))
    (emit '("section" "History"))
    (unless history (emit '("empty" "No decisions yet")))
    (each row history (entry row))
    (emit '("section" "Teams"))
    (each row rows
      (with (team (record/get row 'team) topic (record/get row 'topic))
        (group team team (if (pending? row) "1 pending" "0 pending"))
        (line (record/get row 'lead) (record/get row 'intent))
        (when (= topic "Acme renewal")
          (group topic "branch" (if (pending? row) "Needs input" "In progress"))
          (evidence row)
          (line (if (= 'changes (record/get row 'outcome)) "Revise proposal" "Prepare renewal offer")
                (to-text (record/get row 'stage)))
          (unless (pending? row) (receipt row))
          (end))
        (end)))
    (emit '("section" "Recent activity"))
    (each row history
      (line (record/get row 'topic) (append "Usman Gul · " (to-text (record/get row 'outcome))))
      (line "Scout" (if (= 'queued (record/get row 'stage)) "Follow-up queued" (record/get row 'result))))
    (each row rows (line (record/get row 'lead) (append "Requested · " (record/get row 'topic))))
    (reverse result)))
```

## Local sessions

Only a named, checked action crosses the boundary. The request has a
single immutable proposal and no reopen transition. CWR checks the current
role and pending state even if the transport version check is bypassed.

```rbel code
(set schema (list (json/schema/types/array)
              (json/schema/items (json/schema/types/array)
                (json/schema/items (json/schema/types/string)))))
(set streaming nil)
(define-function send--page (key page)
  (rbel/write-text (append "page " key (list \lf)
                    (json/encode page schema) (list \lf)) rbel/stdout))
(define-function listen ((key person grants))
  (with (session (cwr/open--session graph person)
         actor (first (cwr/resolve--session session)) latest nil
         close (i2/subscribe--view session grants dashboard
           (function (status at value)
             (set latest (when (= status 'ok) (controls actor value)))
             (when streaming (send--page key latest)))
           (third workspace)))
    (function (message)
      (if (not message) latest
          (with ((id value) message
                 spec (second (find commands (function ((key command)) (= id (to-text key)))))
                 call (record/get spec 'invoke))
            (unless (and call (string? value) (<= (length value) 280)) (error 'invalid-input))
            (cwr/mutate--entity session renewal (first call)
              (record/create (first (second call)) value) grants (revision (third renewal) "71"))
            'ok)))))
(set listeners (map '(("0" usman (decide)) ("1" usman (decide)) ("2" scout (inspect))) listen))
(define-function report (status)
  (rbel/write-text (append (to-text status) (list \lf)) rbel/stdout)
  (unless streaming
    (each read listeners
      (rbel/write-text (append (json/encode (read nil) schema) (list \lf)) rbel/stdout))))
(do (cwr/start--readers graph) (report 'ready)
    (set streaming (rbel/snapshot 'enabled nil))
    (when streaming (rbel/write-text (append "stream" (list \lf)) rbel/stdout))
    (bel/whilet line (rbel/read-line rbel/stdin)
      (with ((slot id value) (json/decode line)
             handler (record/get (bel/map list '("0" "1" "2") listeners) slot)
             before (cwr/get--graph-state graph)
             outcome (try reason (handler (list id value)) reason 'ok))
        (if (= outcome 'ok)
            (do (cwr/drain--reads) (report 'progress) (advance) (cwr/drain--reads))
            (unless (identical? before (cwr/get--graph-state graph)) (error 'unexpected-write)))
        (report outcome))))
```
