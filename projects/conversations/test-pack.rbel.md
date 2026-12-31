# Conversation acceptance checks

Run `coworkers/bin/rbel test --dir projects/conversations conversations-send conversations-access conversations-storage`.

## Send without a worker

The first two commits run with no model and no active worker. Starting
the worker later must leave the earlier message first.

```rbel example=conversations-send
(do
  (require "pack.rbel.md")
  (set graph (conversations/fresh 'demo)
       room '(demo conversation 0)
       user (cwr/open--session graph 'visitor)
       request '((send_id "one") (text "Acme?"))
       updates nil
       stop (conversations/subscribe user room '(visitor)
              (function (status checkpoint rows)
                (bel/push (list status checkpoint (length rows)) updates)))
       receipt (conversations/send user room request '(visitor)))
  (record/get receipt 'message_ref))
=> (demo message 1)

(= receipt (conversations/send user room request '(visitor)))
=> t

(try e (conversations/send user room (record/with request 'text "changed") '(visitor)) e nil)
=> send-id-conflict

(do
  (conversations/send user room '((send_id "two") (text "Friday")) '(visitor))
  (reverse updates))
=> ((ok 0 0) (ok 1 1) (ok 2 2))

(do
  (set worker (cwr/open--session graph 'coworker))
  (map (conversations/events worker '(coworker))
    (function (event) (record/get event 'source_message_ref))))
=> ((demo message 1) (demo message 2))

(do
  (set reply '((send_id "one") (text "Rehearse the demo") (reply_to (demo message 1))))
  (conversations/send worker room reply '(coworker))
  (third (conversations/transcript user room '(visitor))))
=> ((message_ref (demo message 3)) (author_ref coworker) (text "Rehearse the demo") (reply_to (demo message 1)) (embed_ref nil))

(try e (conversations/send worker room (record/with reply 'reply_to '(demo message 2)) '(coworker)) e nil)
=> send-id-conflict

(do
  (stop)
  (conversations/send user room '((send_id "three") (text "Thanks")) '(visitor))
  (list (length updates) (length (conversations/events worker '(coworker)))))
=> (4 3)
```

## Recheck both ends of a reference

A member with grants in a second graph cannot use the first address.
A local coworker can embed a readable intent. Losing access removes
the reference on the next projection.

```rbel example=conversations-access
(do
  (require "pack.rbel.md")
  (set extra '((types ((intent ((publisher local)
                 (pin ((type_ref cwp://01940000-0000-7000-8000-000000000003)
                       (definition_ref cwp://01940000-0000-7000-8000-000000000003@01940000-0000-7000-8000-000000000013)))
                 (fields ((deadline text))))))) (relationships nil))
       graph (conversations/fresh 'demo extra)
       room '(demo conversation 0)
       user (cwr/open--session graph 'visitor)
       other (cwr/open--session (conversations/fresh 'second) 'visitor)
       worker (cwr/open--session graph 'coworker)
       request '((send_id "one") (text "Acme?")))
  (list (try e (conversations/transcript other room '(visitor)) e nil)
        (try e (conversations/send other room request '(visitor)) e nil)
        (try e (conversations/send user room request '(coworker)) e nil)
        (try e (conversations/events user '(visitor)) e nil)))
=> (resource-unavailable resource-unavailable permission-denied resource-unavailable)

(do
  (conversations/send user room request '(visitor))
  (cwr/commit--entities graph
    '(((demo conversation 2) ((message_refs nil)) (visitor))
      ((demo intent 1) ((deadline "Friday")) (visitor coworker))))
  (try e (conversations/send user '(demo conversation 2)
           '((send_id "two") (text "Wrong room") (reply_to (demo message 1))) '(visitor)) e nil))
=> invalid-reply

(do
  (set card '((send_id "answer") (text "Objective") (reply_to (demo message 1))
              (embed_ref (demo intent 1))))
  (conversations/send worker room card '(coworker))
  (define-function target ()
    (record/get (second (conversations/transcript user room '(visitor))) 'embed_ref))
  (target))
=> (demo intent 1)

(do
  (cwr/commit--entities graph '(((demo intent 1) ((deadline "Thursday")) (coworker))))
  (target))
=> nil

(do
  (cwr/commit--entities graph '(((demo conversation 0) ((message_refs nil)) (coworker))))
  (list (try e (conversations/send user room request '(visitor)) e nil)
        (try e (conversations/transcript user room '(visitor)) e nil)))
=> (resource-unavailable resource-unavailable)
```

## A failed append publishes nothing

Simulate a storage error at the graph log boundary. Retry the same
request after recovery and verify that the first checkpoint is still free.

```rbel example=conversations-storage
(do
  (require "pack.rbel.md")
  (set graph (conversations/fresh 'demo)
       room '(demo conversation 0)
       user (cwr/open--session graph 'visitor)
       worker (cwr/open--session graph 'coworker)
       request '((send_id "retry") (text "Friday")))
  (bel/xdr (second graph) (list (function args (error 'failed-append))))
  (set failure (try e (conversations/send user room request '(visitor)) e nil))
  (bel/xdr (second graph) nil)
  (list failure (conversations/transcript user room '(visitor))
                (conversations/events worker '(coworker))
                (record/get (conversations/send user room request '(visitor)) 'message_ref)))
=> (failed-append nil nil (demo message 1))
```
