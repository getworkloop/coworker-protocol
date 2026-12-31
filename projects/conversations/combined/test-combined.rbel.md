# Open a live intent from a delayed reply

This integration check requires the separate intents pack installed at
`projects/intents/pack.rbel.md`. The coworker gets status access when
the visitor establishes the intent. The visitor reads and edits it through
the address on the reply.

Run `coworkers/bin/rbel test --dir projects/conversations/combined conversations-card`.

```rbel example=conversations-card
(do
  (require "~@/projects/conversations/pack.rbel.md")
  (require "~@/projects/intents/pack.rbel.md")
  (set graph (conversations/fresh 'demo intents/schema)
       room '(demo conversation 0)
       user (cwr/open--session graph 'visitor)
       worker (cwr/open--session graph 'coworker))
  (intents/initialize user)
  (set source (record/get (conversations/send user room '((send_id "one") (text "Acme?")) '(visitor)) 'message_ref)
       card (intents/establish user source '((objective "Demo") (deadline "Friday") (criteria "Ready")) 'coworker))
  (conversations/send worker room (record/create 'send_id "reply" 'text "Saved" 'reply_to source 'embed_ref card) '(coworker))
  (set target (record/get (second (conversations/transcript user room '(visitor))) 'embed_ref)
       detail (intents/read-view user target '~intent-detail)
       deliveries nil
       stop (intents/subscribe user target '~intent-card
              (function (status version value) (bel/push (record/get value 'deadline) deliveries))))
  (intents/edit-deadline user target (record/get detail 'revision) "Thursday")
  (stop)
  (list (= target card) deliveries))
=> (t ("Thursday" "Friday"))
```
