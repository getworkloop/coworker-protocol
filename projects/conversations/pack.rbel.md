# Conversations

The authenticated host chooses a graph and opens a session. The request
supplies neither an author nor a membership list. Use a dedicated log per
graph and reopen the same graph after claim. The [replay exercise](replay.rbel.md)
uses two processes.

```rbel code
(namespace conversations)
(require "~@/areas/cwr/live-query.rbel.md")
(require "~@/areas/cwp/entities/conversation.rbel.md")

(define-function fresh (space (optional extra))
  (with (base (cwp/define--conversation-schema)
         schema (record/create
                  'types (append (record/get base 'types) (record/get extra 'types))
                  'relationships (append (record/get base 'relationships)
                                         (record/get extra 'relationships)))
         inbox (list space 'inbox 0)
         room (list space 'conversation 0)
         data (record/create 'message_refs nil 'inboxes (list (list 'coworker inbox))))
    (cwr/initialize--graph
      (record/create 'ref space 'runtime_ref 'local
        'bindings '((visitor app) (coworker worker))
        'grants (list
          (list 'visitor 'visitor
            (append '(read-resource send-message)
                    (when extra '(write-entities establish-intent append-intents edit-deadline))))
          '(coworker coworker (read-resource send-message)))
        'resources (list (list room data '(visitor coworker))
                         (list inbox '((items nil)) '(coworker))))
      schema)))
(export fresh)
```

## Commit and return

Membership is the conversation's CWR readership. Check it even on retries.
CWR derives the author from the session. One checkpoint includes the post,
ordered relationship, receipt and subscription delivery. Inference has no
entry point here. An independent worker consumes the coworker's inbox,
keying work by source message. Recheck access to the source before use.

```rbel code
(define-function check-room (session room grants)
  (let (actor graph) (cwr/authorize--operation session 'read-resource grants)
    (unless (and (cwr/local-reference? room (record/get (first graph) 'ref))
                 (= 'conversation (second room))
                 ((cwr/open--entity-index session grants) 'read room))
      (error 'resource-unavailable))))

(define-function send (session room request grants)
  (check-room session room grants)
  (let target (record/get request 'embed_ref)
    (when (and target (not (and (cwr/local-reference? target (first room))
                                (= 'intent (second target)))))
      (error 'invalid-embed)))
  (cwr/send--message session room request grants))
(export send)

(define-function events (session grants)
  (let (actor graph) (cwr/resolve--session session)
    (reverse (record/get (cwr/read--resource session (cwr/create--ref graph 'inbox 0) grants)
                         'items))))
(export events)
```

## Read the current transcript

An embed carries the address of the live intent card. Mount the intent
pack's authorized subscription for that address while visible and cancel
on removal. Do not copy the objective or deadline into the message.
Hide references to inaccessible targets, including former reply sources.

```rbel code
(define-function transcript (session room grants)
  (check-room session room grants)
  (with (view (cwr/open--entity-index session grants)
         refs (view 'outgoing room 'contains))
    (map refs (function (ref)
      (with (data (cwr/read--resource session ref grants)
             reply (record/get data 'reply_to_message_ref)
             embed (record/get data 'embed_ref))
        (record/create 'message_ref ref 'author_ref (record/get data 'author_ref)
                       'text (record/get data 'text)
                       'reply_to (when (and reply (contains? refs reply)) reply)
                       'embed_ref (when (and embed (safe (cwr/read--resource session embed grants)))
                                    embed)))))))
(export transcript)

(define-function subscribe (session room grants receive)
  (check-room session room grants)
  (with (link (cwp/define--message-relationship)
         query (list 'entity-query '(id integer)
                 (list (record/get link 'from)
                   (list 'message_refs 'ordered-many (cwp/revision-ref link) 'conversation_ref
                         (list (record/get link 'to) '(author_ref symbol) '(text text))))))
    (cwr/subscribe--entity-query session grants query (list (list 'id (third room)))
      (function (status checkpoint result)
        (if (and (= status 'ok) result)
            (receive 'ok checkpoint (transcript session room grants))
            (receive 'unavailable checkpoint nil))))))
(export subscribe)
```
