# Remember an objective

Run `coworkers/bin/rbel test --dir projects/intents intent-story`.

```rbel example=intent-story
(do
  (require "views.rbel.md")
  (require "~@/areas/cwp/entities/conversation.rbel.md")
  (set base (cwp/define--conversation-schema)
       publication (record/create
         'types (append (record/get base 'types) (record/get intents/schema 'types))
         'relationships (append (record/get base 'relationships)
                                (record/get intents/schema 'relationships)))
       graph (cwr/initialize--graph
        '((ref personal) (runtime_ref here) (bindings ((visitor app) (guest app) (coworker app)))
          (grants ((visitor visitor (read-resource write-entities send-message
                                     establish-intent append-intents edit-deadline))
                   (coworker coworker (read-resource write-entities edit-deadline))
                   (guest guest (read-resource write-entities edit-deadline))))
          (resources (((personal conversation 0) ((message_refs nil)) (visitor)))))
        publication)
       visitor (cwr/open--session graph 'visitor)
       guest (cwr/open--session graph 'guest)
       coworker (cwr/open--session graph 'coworker)
       journal nil)
  (bel/xdr (second graph) (list (function (checkpoint rows requests previous)
    (bel/push (list checkpoint rows requests) journal))))
  (set register (intents/initialize visitor)
       receipt (cwr/send--message visitor '(personal conversation 0)
                 '((send_id "one") (text "Remember the five-minute demo by Friday.")) '(visitor))
       message (record/get receipt 'message_ref)
       proposal '((objective "Prepare the demo") (deadline "Friday")
                  (criteria "Demonstrate the product in five minutes."))
       target (intents/establish visitor message proposal 'coworker))
  (define-function read-detail ()
    (intents/read-view visitor target '~intent-detail))
  (define-function summary (value)
    (map '(objective deadline status revision) (function (key) (record/get value key))))
  (set original (read-detail))
  (list target (summary original) (record/get original 'conversation)
        (record/get original 'source) (record/get original 'criteria)
        (intents/read-view guest target '~intent-card)))
=> ((personal intent 2) ("Prepare the demo" "Friday" open 3) 0 2
    "Demonstrate the product in five minutes." nil)

(list (cwr/read--resource coworker target)
      (intents/read-view coworker target '~intent-detail)
      (safe (intents/edit-deadline coworker target 3 "Monday")))
=> (((status open)) nil nil)

(do
  (set cards nil details nil
       stop-card (intents/subscribe visitor target '~intent-card
         (function (status at value) (bel/push (summary value) cards)))
       stop-detail (intents/subscribe visitor target '~intent-detail
         (function (status at value) (bel/push (summary value) details))))
  (list (safe (intents/edit-deadline guest target 3 "Monday"))
        (safe (intents/edit-deadline visitor target 3 "   "))
        (safe (intents/establish guest message proposal))
        (safe (intents/establish visitor '(personal conversation 0) proposal))
        (summary (intents/edit-deadline visitor target 3 "Thursday"))
        (= cards details) (reverse cards)))
=> (nil nil nil nil ("Prepare the demo" "Thursday" open 4) t
    (("Prepare the demo" "Friday" open 3) ("Prepare the demo" "Thursday" open 4)))

(list (try reason (intents/edit-deadline visitor target 3 "Sunday") reason 'unexpected)
      (intents/establish visitor message proposal)
      (record/get (cwr/read--resource visitor register) 'intents)
      (summary (read-detail))
      (record/get (record/get (cwr/read--resource-version visitor target 3 '(visitor)) 'data)
                  'deadline))
=> (stale-intent (personal intent 2) ((personal intent 2))
    ("Prepare the demo" "Thursday" open 4) "Friday")

(do
  (set restored (cwr/initialize--graph (first graph) publication))
  (each (checkpoint rows requests) (reverse journal)
    (let prior (cwr/get--graph-state restored)
      (bel/xar (second restored)
        (cwr/index--changes 'personal prior
          (list checkpoint (append rows (second prior)) requests)
          (record/get (first restored) 'bindings)))))
  (set again (cwr/open--session restored 'visitor))
  (intents/initialize again)
  (list (intents/establish again message proposal)
        (summary (intents/read-view again target '~intent-card))
        (first (cwr/get--graph-state restored))))
=> ((personal intent 2) ("Prepare the demo" "Thursday" open 4) 4)

(do
  (set current (read-detail)
       compact (render/tree (intents/~intent-card (record/create 'intent current)))
       full (render/tree (intents/~intent-detail (record/create 'intent current)))
       controls (third (last (third full))))
  (list (record/get (second compact) 'key)
        (record/get (second (first (third full))) 'onClick)
        (record/get (second (first controls)) 'value)
        (record/get (second (second controls)) 'onClick)))
=> ("open-intent/2" "close-intent" "Thursday" "edit-deadline/2/4")

(do
  (stop-card)
  (intents/edit-deadline visitor target 4 "Wednesday")
  (stop-detail)
  (intents/edit-deadline visitor target 5 "Tuesday")
  (list (length cards) (length details) (summary (read-detail))))
=> (2 3 ("Prepare the demo" "Tuesday" open 6))

(do
  (set other (record/get (cwr/send--message visitor '(personal conversation 0)
              '((send_id "two") (text "Record a goal to rehearse.")) '(visitor)) 'message_ref)
       second-ref (intents/establish visitor other
                    '((objective "Rehearse") (criteria "Complete a practice run."))))
  (list (summary (intents/read-view visitor second-ref '~intent-card))
        (safe (cwr/read--resource coworker second-ref))
        (record/get (cwr/read--resource visitor register) 'intents)))
=> (("Rehearse" "Not set" open 8) nil ((personal intent 2) (personal intent 7)))

(do
  (bel/xar graph (record/with (first graph) 'grants
    '((visitor visitor (read-resource write-entities)))))
  (list (record/get (read-detail) 'editable)
        (try reason (intents/edit-deadline visitor target 6 "Sunday") reason 'unexpected)
        (summary (read-detail))))
=> (nil permission-denied ("Prepare the demo" "Tuesday" open 6))
```
