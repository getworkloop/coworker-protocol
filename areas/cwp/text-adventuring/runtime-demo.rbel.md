# The demo runtime

An instance holds its fixture data and an in-memory checkpoint history. Each
commit adds all of its records at once.

```rbel code=demo-instance
(load "rbel.rbel.md")

(def cwr/demo-instance (fixture)
  (let records (map (fn ((ref data readers)) (list ref 0 readers data))
                    (std/field fixture 'resources))
    (list fixture (list (list 0 records nil)))))

(def cwr/demo-state (instance)
  (car (cadr instance)))

(def cwr/demo-commit (instance checkpoint records sends)
  (xar (cadr instance)
       (list checkpoint (append records (cadr (cwr/demo-state instance))) sends)))

(def cwr/demo-find (instance ref checkpoint)
  (find (fn ((record-ref version readers data))
          (and (= ref record-ref) (<= version checkpoint)))
        (cadr (cwr/demo-state instance))))

(def cwr/demo-read (instance actor ref checkpoint)
  (let record (cwr/demo-find instance ref checkpoint)
    (if (and record (mem actor (caddr record)))
        record
        (err 'resource-unavailable))))
```

A session binds a participant to one of the instance’s integrations. The runtime
uses that participant for grant checks and authorship.

```rbel code=demo-sessions
(set cwr/demo-sessions nil)

(def cwr/open-session (runtime instance participant integration)
  (let fixture (car instance)
    (if (and integration
             (id runtime (std/field fixture 'runtime_ref))
             (id integration (std/field (std/field fixture 'bindings) participant)))
        (let session (list 'session)
          (set cwr/demo-sessions
            (cons (list session participant instance) cwr/demo-sessions))
          session)
        (err 'invalid-session-binding))))

(def cwr/demo-session (session)
  (or (cdr (find (fn (entry) (id session (car entry))) cwr/demo-sessions))
      (err 'invalid-session)))

(def cwr/demo-authorize (session operation grants)
  (let (actor instance) (cwr/demo-session session)
    (if (some (fn ((ref grantee operations))
                (and (id actor grantee) (mem ref grants) (mem operation operations)))
              (std/field (car instance) 'grants))
        (list actor instance)
        (err 'permission-denied))))

(def cwr/read-resource (session ref at grants)
  (let (actor instance) (cwr/demo-authorize session 'read-resource grants)
    (let latest (car (cwr/demo-state instance))
      (let checkpoint (if (id at 'latest) latest at)
        (if (<= 0 checkpoint latest)
            (let (ref version readers data) (cwr/demo-read instance actor ref checkpoint)
              (list (list 'checkpoint_ref checkpoint)
                    (list 'version_ref version)
                    (list 'data data)))
            (err 'unknown-checkpoint))))))
```

Creating a conversation copies the collection’s participants and inbox
subscriptions. The invocation and its completed outcome are stored alongside
the conversation.

```rbel code=demo-create-conversation
(def cwr/demo-completed (outcome)
  (list '(state completed) (list 'final_outcome_ref outcome)))

(def cwr/demo-ref (instance kind checkpoint)
  (list (std/field (car instance) 'ref) kind checkpoint))

(def cwr/invoke (session collection action input grants)
  (if (and (id action 'create--conversation) (no input))
      (let (actor instance) (cwr/demo-authorize session action grants)
        (let (latest records sends) (cwr/demo-state instance)
          (let (ref version readers config) (cwr/demo-read instance actor collection latest)
            (let checkpoint (+ latest 1)
              (with (conversation (cwr/demo-ref instance 'conversation checkpoint)
                     invocation (cwr/demo-ref instance 'create-conversation checkpoint)
                     outcome (cwr/demo-ref instance 'create-conversation-outcome checkpoint)
                     members (std/field config 'participants))
                (if (and (id action (std/field config 'action)) (mem actor members))
                    (do
                      (cwr/demo-commit instance checkpoint
                        (list
                          (list conversation checkpoint members
                            (list (list 'participants members)
                                  (list 'inboxes (std/field config 'inboxes))
                                  '(message_refs nil)))
                          (list invocation checkpoint members (cwr/demo-completed outcome))
                          (list outcome checkpoint members
                            (list '(status_code 200) '(complete t)
                                  (list 'invocation_ref invocation)
                                  (list 'checkpoint_ref checkpoint)
                                  (list 'result (list (list 'conversation_ref conversation))))))
                        sends)
                      invocation)
                    (err 'permission-denied)))))))
      (err 'unsupported-invocation)))

(def cwr/await-outcome (session invocation)
  (let (actor instance) (cwr/demo-session session)
    (let (ref version readers data)
         (cwr/demo-read instance actor invocation (car (cwr/demo-state instance)))
      (or (std/field data 'final_outcome_ref) (err 'outcome-unavailable)))))
```

Sending a message stores the caller’s text and adds an item to each subscribed
recipient’s inbox at the same checkpoint. Repeating the same send returns its
existing receipt.

```rbel code=demo-send-message
(def cwr/demo-delivery (instance latest checkpoint message subscription)
  (let (recipient inbox) subscription
    (let (ref version readers data) (cwr/demo-read instance recipient inbox latest)
      (let item (list (list 'item_ref (list message recipient))
                      '(reason subscription)
                      (list 'source_message_ref message)
                      (list 'source_checkpoint_ref checkpoint)
                      '(state pending))
        (list inbox checkpoint readers
          (list (list 'items (cons item (std/field data 'items)))))))))

(def cwr/demo-post (instance actor conversation send-id text)
  (let (latest records sends) (cwr/demo-state instance)
    (let (ref version members data) (cwr/demo-read instance actor conversation latest)
      (let checkpoint (+ latest 1)
        (with (message (cwr/demo-ref instance 'message checkpoint)
               invocation (cwr/demo-ref instance 'post checkpoint)
               outcome (cwr/demo-ref instance 'post-outcome checkpoint)
               recipients (keep (fn (entry) (no (id actor (car entry))))
                                (std/field data 'inboxes)))
          (let receipt (list (list 'message_ref message)
                             (list 'invocation_ref invocation)
                             (list 'checkpoint_ref checkpoint))
            (cwr/demo-commit instance checkpoint
              (append
                (list
                  (list message checkpoint members
                    (list (list 'author_ref actor)
                          (list 'conversation_ref conversation)
                          (list 'text text)))
                  (list conversation checkpoint members
                    (put 'message_refs
                         (list (append (std/field data 'message_refs) (list message)))
                         data))
                  (list invocation checkpoint members (cwr/demo-completed outcome))
                  (list outcome checkpoint members
                    (list '(status_code 200) '(complete t)
                          (list 'invocation_ref invocation)
                          (list 'checkpoint_ref checkpoint)
                          (list 'result (list (list 'message_ref message))))))
                (map (fn (subscription)
                       (cwr/demo-delivery instance latest checkpoint message subscription))
                     recipients))
              (cons (list (list actor send-id) conversation text receipt) sends))
            receipt))))))

(def cwr/send-message (session conversation request grants)
  (let (actor instance) (cwr/demo-authorize session 'send-message grants)
    (with (send-id (std/field request 'send_id)
           text (std/field request 'text)
           sends (caddr (cwr/demo-state instance)))
      (if (and (pair conversation) (id (cadr conversation) 'conversation)
               (string send-id) send-id (string text) text)
          (let previous (get (list actor send-id) sends)
            (if previous
                (let (key previous-conversation previous-text receipt) previous
                  (if (and (= conversation previous-conversation) (= text previous-text))
                      receipt
                      (err 'send-id-conflict)))
                (cwr/demo-post instance actor conversation send-id text)))
          (err 'invalid-message)))))
```
