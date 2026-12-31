# Entity checkpoint checks

These checks use the [graph log adapter](adapters/graph-log.rbel.md) with
a list in place of SQLite. The writer records only the same header and
changes that cross the host boundary. Reopening starts from an empty graph.

```sh
coworkers/bin/rbel test --dir areas/cwr entity-registration entity-append pack-discussion-names discussion-mutation-identity application-row-origins
```

## Define a type in one graph

Lee can define a label and use it immediately. Sam can inspect labels
and cannot change them. A rejected registration leaves the open view
and the writer position intact.

```rbel example=entity-registration
(do
  (require "entity-index.rbel.md")
  (require "adapters/graph-log.rbel.md")
  (set entries nil
       log/read (function (cap position)
         (let rows (drop entries position)
           (when rows (list (+ position 1) (first rows)))))
       log/append (function (cap position value)
         (if (= (length entries) position)
             (do (set entries (append entries (list value))) (+ position 1))
             'stale)))
  (define-function fresh ()
    (cwr/initialize--graph
      '((ref local) (runtime_ref here) (bindings ((lee app) (sam app)))
        (manual_integrations ((lee app)))
        (execution_grants (((lee app) (edit))))
        (actions (((lee respond_to--message) t)))
        (grants ((edit lee (define-entities write-entities read-resource execute--invocation))
                 (inspect sam (read-resource)))))))
  (set graph (graph-log/open (fresh) "test" "one")
       lee (cwr/open--session graph 'lee) sam (cwr/open--session graph 'sam)
       schema '((types ((label ((publisher local) (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0))) (fields ((title text)))))))
                (relationships nil))
       rows '(((local label 7) ((title "Ready")) (lee sam)))
       before (cwr/get--graph-state graph))
  (list (try reason (cwr/define--entities sam schema '(edit)) reason 'unexpected)
        (try reason (cwr/write--entities sam rows '(edit)) reason 'unexpected)
        (identical? before (cwr/get--graph-state graph)) (length entries)))
=> (permission-denied permission-denied t 1)

(do
  (define-function blocked (kind)
    (let declaration (record/with schema 'types
                        (record/create kind (record/get (record/get schema 'types) 'label)))
      (try reason (cwr/define--entities lee declaration '(edit))
           (identical? reason 'invalid-entity-schema) nil)))
  (list (all? '(invocation outcome issued-grant
                entity-schema entity-invocation entity-outcome) blocked)
        (identical? before (cwr/get--graph-state graph)) (length entries)
        (cwr/next--response lee '(edit))))
=> (t t 1 nil)

(list (cwr/define--entities lee schema '(edit)) (cwr/write--entities lee rows '(edit)))
=> (1 2)

(do
  (set view (cwr/open--entity-index sam '(inspect))
       saved (cwr/get--graph-state graph))
  (list (try reason
          (cwr/define--entities lee
            '((types ((label ((publisher local) (pin ((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fe883eda58))) (fields nil))))) (relationships nil)) '(edit))
          reason 'unexpected)
        (identical? saved (cwr/get--graph-state graph)) (length entries)
        (view 'read '(local label 7))))
=> (conflicting-entity-definition t 3 ((checkpoint_ref 2) (version_ref 2) (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73fcabc65913@01a2c7e6-dd36-7683-8cbe-73fd9a675cc0) (data ((title "Ready")))))

(do
  (set other (fresh)
       recovered (graph-log/open (fresh) "test" "one")
       restored (cwr/open--entity-index (cwr/open--session recovered 'sam) '(inspect)))
  (list ((cwr/open--entity-index (cwr/open--session other 'sam) '(inspect)) 'read '(local label 7))
        (= (view 'read '(local label 7)) (restored 'read '(local label 7)))
        (length entries)))
=> (nil t 3)

(do
  (cwr/write--entities lee '(((local label 7) ((title "Private")) (lee))) '(edit))
  (list (try reason (view 'read '(local label 7)) reason 'unexpected)
        ((cwr/open--entity-index sam '(inspect)) 'read '(local label 7))
        (try reason
          (cwr/write--entities (cwr/open--session recovered 'lee) rows '(edit))
          reason 'unexpected)
        (first (cwr/get--graph-state recovered))))
=> (stale-entity-index nil stale-graph 2)

(do
  (cwr/write--entities lee
    '(((local label 8) ((title "Ordinary") (state pending) (action respond_to--message)
                       (executor_ref lee) (execution_integration_ref app)) (lee))) '(edit))
  (set saved (cwr/get--graph-state graph))
  (list (cwr/next--response lee '(edit))
        (try reason (cwr/receive--invocation lee '(local label 8) '(edit)) reason 'unexpected)
        (identical? saved (cwr/get--graph-state graph)) (length entries)))
=> (nil invocation-unavailable t 5)
```

## Append one link

A second post shares the original ordered tail, identity entry and
history. The log receives a single reference for the change. Replaying
the batch restores both directions and the original send receipt.

```rbel example=entity-append
(do
  (require "~@/projects/cwp-launch/examples/conversations/index.rbel.md")
  (require "adapters/graph-log.rbel.md")
  (set entries nil
       log/read (function (cap position)
         (let rows (drop entries position)
           (when rows (list (+ position 1) (first rows)))))
       log/append (function (cap position value)
         (do (set entries (append entries (list value))) (+ position 1))))
  (define-function fresh ()
    (conversation/initialize--conversation-graph
      '((ref demo) (runtime_ref here) (bindings ((lee app)))
        (grants ((edit lee (send-message read-resource write-entities))))
        (resources (((demo conversation 0) ((message_refs nil)) (lee)))))))
  (set graph (graph-log/open (fresh) "test" "two")
       follower (fresh) refresh (graph-log/reader follower "test" "two")
       follower-session (cwr/open--session follower 'lee)
       before (cwr/open--entity-index follower-session '(edit))
       room '(demo conversation 0) lee (cwr/open--session graph 'lee))
  (define-function post (session id)
    (cwr/send--message session room (record/create 'send_id id 'text id) '(edit)))
  (define-function ordered ()
    (first (record/get (second (cwr/latest-entry graph room)) 'message_refs)))
  (set receipt (post lee "first") tail (ordered) original (cwr/latest-entry graph '(demo message 1))
       first-state (cwr/get--graph-state graph))
  (post lee "second")
  (list (identical? tail (rest (ordered)))
        (identical? original (cwr/latest-entry graph '(demo message 1)))
        (identical? (second first-state) (drop (second (cwr/get--graph-state graph)) 4))
        (third (rest (second (third (third entries)))))))
=> (t t t ((message_refs (append-link (demo message 2)))))

(list (before 'outgoing room 'contains) (refresh)
      (try reason (before 'outgoing room 'contains) reason 'unexpected)
      ((cwr/open--entity-index follower-session '(edit)) 'latest room 'contains 1))
=> (nil 3 stale-entity-index ((demo message 2)))

(do
  (set recovered (graph-log/open (fresh) "test" "two")
       reader (cwr/open--session recovered 'lee)
       view (cwr/open--entity-index reader '(edit)))
  (list (view 'latest room 'contains 1) (view 'incoming '(demo message 1) 'contains)
        (= receipt (post reader "first")) (length entries)
        (record/get (cwr/read--resource reader room) 'message_refs)
        (record/get (record/get (cwr/read--resource-version reader room 1 '(edit)) 'data) 'message_refs)))
=> (((demo message 2)) (demo conversation 0) t 3 ((demo message 1) (demo message 2)) ((demo message 1)))

; A broad grant cannot replace either recovered row or create a forged post.
(list (try reason (cwr/write--entities reader
        '(((demo conversation 0) ((message_refs nil)) (lee))) '(edit)) reason 'unexpected)
      (try reason (cwr/write--entities reader
        '(((demo message 1) ((author_ref sam) (text "replacement")) (lee))) '(edit)) reason 'unexpected)
      (try reason (cwr/write--entities reader
        '(((demo message 3) ((author_ref sam) (text "new")) (lee))) '(edit)) reason 'unexpected)
      (= receipt (post reader "first")) (length entries))
=> (permission-denied permission-denied permission-denied t 3)

; A pre-upgrade retry marker advances the reader without a new checkpoint.
(do
  (log/append "test" 3 '(commit 2 nil (retry)))
  (set reopened (graph-log/open (fresh) "test" "two"))
  (list (refresh) (first (third (cwr/get--graph-state reopened)))
        (= receipt (post (cwr/open--session reopened 'lee) "first")) (length entries)))
=> (4 retry t 4)
```

## The pack owns both names

Lee already has an open session when the pack registers the names.
A legacy grant cannot route a post through these definitions. Sam sees
the pack's message appear and then disappear on the same subscription.

```rbel example=pack-discussion-names
(do
  (require "live-query.rbel.md")
  (set graph (cwr/initialize--graph
        '((ref demo) (runtime_ref here) (bindings ((lee app) (sam app)))
          (grants ((edit lee (define-entities write-entities read-resource send-message))
                   (see sam (read-resource))))))
       lee (cwr/open--session graph 'lee) sam (cwr/open--session graph 'sam)
       schema '((types
          ((conversation ((publisher discussion)
            (pin ((type_ref cwp://01940000-0000-7000-8000-000000000001)
                  (definition_ref cwp://01940000-0000-7000-8000-000000000001@01940000-0000-7000-8000-000000000011)))
            (fields ((title text)))))
           (message ((publisher discussion)
            (pin ((type_ref cwp://01940000-0000-7000-8000-000000000002)
                  (definition_ref cwp://01940000-0000-7000-8000-000000000002@01940000-0000-7000-8000-000000000012)))
            (fields ((text text)))))))
          (relationships nil))
       events nil)
  (cwr/define--entities lee schema '(edit))
  (set cancel (cwr/subscribe--entity-query sam '(see)
    '(entity-query (id integer) (cwp://01940000-0000-7000-8000-000000000002@01940000-0000-7000-8000-000000000012 (text text)))
    '((id 1)) (function (status checkpoint value) (bel/push (list status checkpoint value) events))))
  (cwr/write--entities lee '(((demo conversation 0) ((title "Desk")) (lee sam))
                             ((demo message 1) ((text "Hello")) (lee sam))) '(edit)))
=> 2

(list (try reason (cwr/send--message lee '(demo conversation 0)
                    '((send_id "x") (text "wrong route")) '(edit)) reason 'unexpected)
      (cwr/read--conversation-metadata lee '(lee) '(0 "Desk" 0 0))
      (try reason (cwr/write--entities sam '(((demo message 1) ((text "edit")) (sam))) '(edit))
           reason 'unexpected)
      (cwr/write--entities lee '(((demo message 1) ((text "Private")) (lee))) '(edit))
      (reverse events))
=> (resource-unavailable nil permission-denied 3 ((ok 1 nil) (ok 2 ((text "Hello"))) (ok 3 nil)))

; Rebuilding cannot reinterpret unpinned history as a new publication.
; Registration preserves the session and the receipt in their own namespace.
(do
  (set old (cwr/initialize--graph
              (record/with (first graph) 'resources
                '(((demo conversation 0) ((message_refs nil)) (lee)))))
       writer (cwr/open--session old 'lee)
       request '((send_id "original") (text "Legacy"))
       receipt (cwr/send--message writer '(demo conversation 0) request '(edit))
       installed (cwr/define--entities writer schema '(edit)))
  (list installed (safe (cwr/read--resource writer '(demo message 1)))
        (record/get (cwr/read--adapter-resource writer '(demo message 1) '(edit)) 'text)
        (= receipt (cwr/send--message writer '(demo conversation 0) request '(edit)))))
=> (2 nil "Legacy" t)
```

## A different label cannot grant a legacy mutation

Publish the same contract twice in separate graphs. Only the logical
identity changes. Both graphs grant Lee the named operation.

```rbel example=discussion-mutation-identity
(do
  (require "entity-index.rbel.md")
  (require "~@/areas/cwp/entities/conversation.rbel.md")
  (define-function attempt (pin)
    (with (type (record/with (record/get (cwp/define--conversation-types) 'message)
                 'pin pin 'policy
                 '((read readers)
                   (mutations ((draft ((mode create) (allow readers) (input ((text text)))
                     (set ((text (input text)) (author_ref (session actor))))))))))
           graph (cwr/initialize--graph
             '((ref demo) (runtime_ref here) (bindings ((lee app)))
               (grants ((edit lee (read-resource write-entities draft)))))
             (record/create 'types (record/create 'entry type) 'relationships nil))
           lee (cwr/open--session graph 'lee))
      (list (try reason (cwr/mutate--entity lee '(demo entry 1) 'draft '((text "Hi")) '(edit))
                 reason 'ok)
            (first (cwr/get--graph-state graph)))))
  (list (attempt '((type_ref cwp://01a2c7e6-dd36-7683-8cbe-73c00540c3cc)
                   (definition_ref cwp://01a2c7e6-dd36-7683-8cbe-73c00540c3cc@01940000-0000-7000-8000-000000000012)))
        (attempt '((type_ref cwp://01940000-0000-7000-8000-000000000002)
                   (definition_ref cwp://01940000-0000-7000-8000-000000000002@01940000-0000-7000-8000-000000000012)))))
=> ((permission-denied 0) (ok 1))
```

## Application and published records at the same address

Open the original four-field discussion log, register every application
name, then create collisions with previous and future commits. A published
grade cannot satisfy review. A published response cannot become executable.
Recovery must retain the original receipt, even after a pack edit.

```rbel example=application-row-origins
(do
  (require "entity-index.rbel.md")
  (require "adapters/graph-log.rbel.md")
  (set entries nil
       log/read (function (cap position)
         (let rows (drop entries position)
           (when rows (list (+ position 1) (first rows)))))
       log/append (function (cap position value)
         (do (set entries (append entries (list value))) (+ position 1))))
  (define-function fresh ()
    (cwr/initialize--graph
      '((ref demo) (runtime_ref here) (bindings ((lee app) (sam app)))
        (manual_integrations ((lee app))) (execution_grants (((lee app) (edit))))
        (actions (((lee respond_to--message) t)))
        (grants ((edit lee (define-entities write-entities read-resource send-message
                            respond_to--message execute--invocation add-reaction publish-read-receipt))
                 (see sam (read-resource))))
        (resources (((demo conversation 0) ((message_refs nil)) (lee))
                    (proposal ((title "Review")) (lee)))))))
  (define-function post (writer)
    (cwr/send--message writer '(demo conversation 0)
      '((send_id "old") (text "Legacy")) '(edit)))
  ; Captured from post on ebb36722, before the adapter extraction.
  (set entries '((cwr-log-v1 demo "origins")
        (commit 1
          (((demo message 1) 1 (lee)
            ((author_ref lee) (conversation_ref (demo conversation 0)) (text "Legacy")))
           ((demo conversation 0) 1 (lee) ((message_refs ((demo message 1)))))
           ((demo post 1) 1 (lee) ((state completed) (final_outcome_ref (demo post-outcome 1))))
           ((demo post-outcome 1) 1 (lee)
            ((status_code 200) (complete t) (invocation_ref (demo post 1))
             (checkpoint_ref 1) (result ((message_ref (demo message 1)))))))
          (((lee "old") (demo conversation 0) "Legacy"
            ((message_ref (demo message 1)) (invocation_ref (demo post 1)) (checkpoint_ref 1))))))
       receipt '((message_ref (demo message 1)) (invocation_ref (demo post 1)) (checkpoint_ref 1))
       graph (graph-log/open (fresh) "test" "origins")
       lee (cwr/open--session graph 'lee)
       sam (cwr/open--session graph 'sam)
       kinds '(conversation message grade post post-outcome reaction read-receipt
               response response-outcome create-conversation create-conversation-outcome
               reply-action reply-action-outcome progress-outcome publish-read-receipt
               add-reaction remove-reaction message-activity-outcome)
       number 10)
  (define-function publish (kind)
    (set number (+ 1 number))
    (with (id (append "cwp://01940000-0000-7000-8000-0000000000" (to-text number))
           pin (record/create 'type_ref (text-to-symbol id) 'definition_ref
                 (text-to-symbol (append id "@01940000-0000-7000-8000-0000000001" (to-text number)))))
      (list kind (record/create 'publisher 'desk 'pin pin 'fields '((title text))))))
  (cwr/define--entities lee
    (record/create 'types (map kinds publish) 'relationships nil) '(edit)))
=> 2

(do
  (set keys '((conversation 0) (message 1) (grade 3) (grade 6) (post 1) (post-outcome 1)
              (response 3) (response 7) (reaction 4) (read-receipt 5)
              (add-reaction 4) (publish-read-receipt 5) (message-activity-outcome 4)))
  (cwr/write--entities lee (map keys (function (key)
    (list (prepend key 'demo)
          '((title "Pack") (state pending) (action respond_to--message)
            (executor_ref lee) (execution_integration_ref app)
            (subject_ref proposal) (version_ref 0) (score 3) (grader_ref lee)
            (final_outcome_ref forged))
          '(lee sam)))) '(edit))
  (list (cwr/next--response lee '(edit))
        (cwr/list--grades lee 'proposal)
        (cwr/await--outcome lee '(demo post 1))
        (safe (cwr/await--outcome lee '(demo response 3)))
        (safe (cwr/read--adapter-resource sam '(demo message 1) '(see)))
        (record/get (cwr/read--resource sam '(demo message 1)) 'title)))
=> (nil nil (demo post-outcome 1) nil nil "Pack")

(do
  (cwr/add--reaction lee '(demo message 1)
    '((request_id "add") (reaction ((emoji "+"))) (audience_ref (demo conversation 0))) '(edit))
  (cwr/publish--read-receipt lee '(demo message 1)
    '((request_id "seen") (source_version_ref 1) (audience_ref (demo conversation 0))) '(edit))
  (cwr/grade--resource lee 'proposal 1)
  (cwr/request--invocation lee 'lee 'respond_to--message '((request_id "work") (source_message_ref (demo message 1))) '(edit))
  (list (cwr/next--response lee '(edit))
        (map (cwr/list--grades lee 'proposal) (function (item) (record/get item 'score)))
        (length (cwr/list--reactions lee '(demo message 1)))
        (record/get (cwr/read--adapter-resource lee '(demo read-receipt 5) '(edit)) 'author_ref)
        (all? keys (function (key)
          (= "Pack" (record/get (cwr/read--resource sam (prepend key 'demo)) 'title))))))
=> ((demo response 7) (1) 1 lee t)

(do
  (cwr/write--entities lee '(((demo message 1) ((title "Private")) (lee))) '(edit))
  (set recovered (graph-log/open (fresh) "test" "origins")
       reader (cwr/open--session recovered 'lee)
       guest (cwr/open--session recovered 'sam))
  (list (= receipt (post reader)) (length entries)
        (cwr/next--response reader '(edit))
        (record/get (cwr/read--adapter-resource reader '(demo message 1) '(edit)) 'text)
        (record/get (cwr/read--resource reader '(demo message 1)) 'title)
        (safe (cwr/read--resource-version guest '(demo message 1) 3 '(see)))
        (safe (cwr/read--resource-version reader '(demo message 1) 1 '(edit)))
        (record/get (record/get (cwr/read--resource-version reader '(demo response 7) 7 '(edit)) 'data) 'title)))
=> (t 9 (demo response 7) "Legacy" "Private" nil nil "Pack")
```

## Provider dispatch and grades retain the application subject

Only Lee and the provider can see the original conversation. Sam can
read the pack's shadow rows. A pending entity cannot start local work.
A real request with the same key must use the original post and audience.

```rbel example=application-dispatch
(do
  (require "entity-index.rbel.md")
  (require "adapters/graph-log.rbel.md")
  (require "adapters/local-prompts.rbel.md")
  (set entries nil calls nil rbel/now (function () 123)
       log/read (function (cap position)
         (let rows (drop entries position)
           (when rows (list (+ position 1) (first rows)))))
       log/append (function (cap position value)
         (do (set entries (append entries (list value))) (+ position 1))))
  (define-function handler (session job source thread)
    (bel/push (list job source thread) calls))
  (set config (record/with
        '((ref demo) (runtime_ref here) (bindings ((lee app) (sam app) (bot worker)))
          (grants ((edit lee (define-entities write-entities read-resource send-message respond_to--message))
                   (see sam (read-resource))))
          (resources (((demo conversation 0) ((participants (lee bot)) (message_refs nil)) (lee bot)))))
        'software_responses (list (list '(bot worker) handler)))
       graph (cwr/initialize--graph config)
       lee (cwr/open--session graph 'lee) sam (cwr/open--session graph 'sam)
       admit (cwr/local-open graph lee "provider")
       room '(demo conversation 0) job '(demo response 4) post '(demo message 3)
       number 10)
  (define-function publish (kind)
    (set number (+ 1 number))
    (with (id (append "cwp://01940000-0000-7000-8000-0000000000" (to-text number))
           pin (record/create 'type_ref (text-to-symbol id) 'definition_ref
                 (text-to-symbol (append id "@01940000-0000-7000-8000-0000000001" (to-text number)))))
      (list kind (record/create 'publisher 'desk 'pin pin 'fields '((title text))))))
  (cwr/define--entities lee
    (record/create 'types (map '(conversation message response grade note) publish) 'relationships nil) '(edit))
  (cwr/write--entities lee (map (list room post job '(demo note 2) '(demo grade 6))
    (function (ref)
      (list ref '((title "Pack") (state pending) (action respond_to--message) (caller_ref lee)
                  (executor_ref bot) (execution_integration_ref worker) (recorded_ms "fake")
                  (source_message_ref (demo message 99)) (conversation_ref (demo conversation 99)))
            '(lee sam)))) '(edit))
  (list (safe (cwr/local-run lee job)) (safe (cwr/local-run lee '(demo note 2)))
        (safe (cwr/grade--reply lee post 2 "+1")) calls (first (cwr/get--graph-state graph))))
=> (nil nil nil nil 2)

(admit room "Original" "once" "context")
=> (0 3 4)

(do
  (set stamp (cwr/local-run lee job))
  (list calls (and stamp (not (= stamp "fake")))
        (cwr/local-threads lee) (cwr/local-threads sam)
        (take (first (cwr/local-receipts lee)) 6)
        (record/get (cwr/read--resource lee job) 'state)))
=> ((((demo response 4) (demo message 3) (demo conversation 0))) t
    ((demo conversation 0)) nil ("once" "context" 0 3 4 failed) pending)

(do
  (set grade (cwr/grade--reply lee post 4 "+2, helpful"))
  (list grade
        (record/get (cwr/read--adapter-resource lee grade) 'version_ref)
        (record/get (cwr/review--resource lee post (cwp/define--review 'lee 2)) 'status)
        (safe (cwr/list--grades sam post))
        (safe (cwr/read--adapter-resource sam grade))
        (record/get (cwr/read--resource sam grade) 'title)))
=> ((demo grade 6) 3 passed nil nil "Pack")

; Replay a grade persisted before the pinned-subject guard. At version 2
; the message existed only as a pack row. A later adapter post cannot
; legitimize that copied audience.
(do
  (set entries (append entries
    '((commit 7 (((demo grade 7) 7 (lee sam)
        ((subject_ref (demo message 3)) (version_ref 2) (reason "private")))) nil)))
       reopened (cwr/initialize--graph config))
  (graph-log/open reopened "log" "provider")
  (list (try reason (cwr/read--adapter-resource (cwr/open--session reopened 'sam) '(demo grade 7))
              reason 'unexpected)
        (record/get (cwr/read--adapter-resource (cwr/open--session reopened 'lee) grade) 'version_ref)))
=> (resource-unavailable 3)

(list (cwr/adapter-row? 'message 'cwp://01a2c7e6-dd36-7683-8cbe-73c00540c3cc@01940000-0000-7000-8000-000000000012)
      (record/get (cwr/read--resource lee job) 'recorded_ms)
      (try reason (cwr/check--discussion graph) reason 'unexpected)
      (try reason (cwr/request--message-invocation lee 'bot 'other nil '(edit)) reason 'unexpected))
=> (t "fake" permission-denied unsupported-invocation)
```
