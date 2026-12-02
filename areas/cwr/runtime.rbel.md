# In-memory Coworker Runtime

This runtime stores CWP graph records in memory and supplies participant-bound
sessions, checkpoint reads, and action execution. The [Roller lifecycle](../cwp/text-adventuring/invocation-roller.rbel.md)
shows a complete software action; the [person-backed lifecycle](../cwp/text-adventuring/invocation-person.rbel.md)
shows pending work completed through the REPL. [Pocket Monsters](../cwp/text-adventuring/invocation-pocket-monster.rbel.md)
uses the same records and execution path. Stopping the runtime discards its state.

This is a small executable implementation of the [action lifecycle](../cwp/cwp.rbel.md#action-lifecycle).
Its fixture grants are operation allowlists, not the full policy model described
by CWP. The earlier conversation operations below retain their demo contracts;
the configured action path separates admission, executor receipt, and result submission.

`cwr/demo-instance` loads the fixture's resources at checkpoint zero. Each
commit creates a new checkpoint and adds all of its records at once. The
runtime keeps earlier versions in memory so callers can read a resource as it
existed at a particular checkpoint. Starting a new graph gives the
walkthrough a fresh adventure.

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

`cwr/open-session` checks the participant's integration against the graph's
bindings. Later calls use the session to identify the participant for grant
checks and authorship. Reading a resource requires a grant for the operation
and access to that resource. A read reports both the requested checkpoint and
the version of the resource found there.

```rbel code=demo-sessions
(set cwr/demo-sessions nil)

(def cwr/open-session (runtime instance participant integration)
  (let fixture (car instance)
    (if (and integration
             (id runtime (std/field fixture 'runtime_ref))
             (or (id integration (std/field (std/field fixture 'bindings) participant))
                 (std/field (std/field fixture 'software_responses)
                   (list participant integration))))
        (let session (list 'session)
          (set cwr/demo-sessions
            (cons (list session participant instance integration) cwr/demo-sessions))
          session)
        (err 'invalid-session-binding))))

(def cwr/demo-session-binding (session)
  (or (cdr (find (fn (entry) (id session (car entry))) cwr/demo-sessions))
      (err 'invalid-session)))

(def cwr/demo-session (session)
  (let (actor instance integration) (cwr/demo-session-binding session)
    (list actor instance)))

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

Creating a conversation copies the collection's participants and inbox
subscriptions. The runtime stores the conversation, invocation, and final
outcome together. `cwr/invoke` returns the invocation ref, which the caller
can pass to `cwr/await-outcome` to find the already-recorded outcome. Reading
that outcome gives the caller the new conversation ref.

```rbel code=demo-create-conversation
(def cwr/demo-completed (outcome)
  (list '(state completed) (list 'final_outcome_ref outcome)))

(def cwr/demo-ref (instance kind checkpoint)
  (list (std/field (car instance) 'ref) kind checkpoint))

(def cwr/demo-outcome (status invocation checkpoint result)
  (list (list 'status_code status) '(complete t)
        (list 'invocation_ref invocation)
        (list 'checkpoint_ref checkpoint)
        (list 'result result)))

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
                            (cwr/demo-outcome 200 invocation checkpoint
                              (list (list 'conversation_ref conversation)))))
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

Sending a message stores the caller's text and adds an item to each subscribed
recipient's inbox at the same checkpoint. The item names the message and
checkpoint so @gm can read the original text. Repeating the same send returns
its existing receipt. Reusing the same send ID for a different conversation or
text raises a conflict.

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

(def cwr/demo-append-ref (data field ref)
  (put field
       (list (append (std/field data field) (list ref)))
       data))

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
                    (cwr/demo-append-ref data 'message_refs message))
                  (list invocation checkpoint members (cwr/demo-completed outcome))
                  (list outcome checkpoint members
                    (cwr/demo-outcome 200 invocation checkpoint
                      (list (list 'message_ref message)))))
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

Starting a response links pending work to the source message. When @gm supplies
an inbox item, the runtime checks the acknowledgement grant and updates that
item in the same commit. The inbox record stays visible to its owner.

```rbel code=demo-start-response
(def cwr/demo-request-key (operation actor request-id)
  (if (and request-id (string request-id))
      (list operation actor request-id)
      (err 'invalid-request-id)))

(def cwr/demo-retry (key input requests)
  (let previous (get key requests)
    (if previous
        (if (= input (cadr previous))
            (caddr previous)
            (err 'request-id-conflict)))))

(def cwr/demo-acknowledge (instance actor conversation source item-ref latest checkpoint)
  (let (ref version readers thread) (cwr/demo-read instance actor conversation latest)
    (let inbox (std/field (std/field thread 'inboxes) actor)
      (let (ref version readers data) (cwr/demo-read instance actor inbox latest)
        (let items (std/field data 'items)
          (let item (find (fn (entry) (= item-ref (std/field entry 'item_ref))) items)
            (if (and item (= source (std/field item 'source_message_ref))
                     (id 'pending (std/field item 'state)))
                (list inbox checkpoint readers
                  (list (list 'items
                    (map (fn (entry)
                           (if (id entry item) (put 'state '(acknowledged) entry) entry))
                         items))))
                (err 'inbox-item-unavailable))))))))

(def cwr/demo-admit-response (instance caller actor integration request key)
  (let (latest records requests) (cwr/demo-state instance)
    (with (source (std/field request 'source_message_ref)
           item-ref (std/field request 'acknowledge_inbox_item_ref)
           checkpoint (+ latest 1))
      (let (ref version members message) (cwr/demo-read instance actor source latest)
        (let conversation (std/field message 'conversation_ref)
          (if (and conversation (pair source) (id 'message (cadr source))
                   (mem caller members))
              (let invocation (cwr/demo-ref instance 'response checkpoint)
                (let receipt (list (list 'invocation_ref invocation)
                                   (list 'checkpoint_ref checkpoint)
                                   (list 'execution_integration_ref integration))
                  (cwr/demo-commit instance checkpoint
                    (cons
                      (list invocation checkpoint members
                        (append
                          (list '(state pending)
                                (list 'source_message_ref source)
                                (list 'conversation_ref conversation)
                                (list 'executor_ref actor)
                                (list 'execution_integration_ref integration))
                          (if (id 'respond_to--message (car key))
                              (list '(action respond_to--message)
                                    (list 'caller_ref caller)
                                    (list 'required_execution_integration_ref integration)))))
                      (if item-ref
                          (list (cwr/demo-acknowledge instance actor conversation
                                  source item-ref latest checkpoint))))
                    (cons (list key (list actor request) receipt) requests))
                  receipt))
              (err 'invalid-source-message)))))))

(def cwr/start-response (session participant request grants)
  (let (actor instance) (cwr/demo-authorize session 'start-response grants)
    (let integration (caddr (cwr/demo-session-binding session))
      (if (no (and (id actor participant)
                   (id integration (std/field (std/field (car instance) 'bindings) actor))))
          (err 'permission-denied)
          (do
            (if (std/field request 'acknowledge_inbox_item_ref)
                (cwr/demo-authorize session 'acknowledge-inbox-item grants))
            (let key (cwr/demo-request-key 'start-response actor (std/field request 'request_id))
              (or (cwr/demo-retry key (list participant request) (caddr (cwr/demo-state instance)))
                  (cwr/demo-admit-response instance actor participant integration request key))))))))
```

`reply_to--message` checks the declared resource versions before storing
the reply. A successful commit links the reply to the original message and
completes the response and the reply action together.

```rbel code=demo-reply
(def cwr/demo-reply-conflict (instance actor latest dependencies)
  (find (fn ((ref expected))
          (let (ref version readers data) (cwr/demo-read instance actor ref latest)
            (no (= expected version))))
        dependencies))

(def cwr/demo-finish-response (instance actor integration conversation request key)
  (let (latest records requests) (cwr/demo-state instance)
    (let response (std/field request 'fulfills_invocation_ref)
      (let (ref version members data) (cwr/demo-read instance actor response latest)
        (if (no (and (id actor (std/field data 'executor_ref))
                     (id integration (std/field data 'execution_integration_ref))
                     (= conversation (std/field data 'conversation_ref))
                     (id 'pending (std/field data 'state))))
            (err 'response-unavailable)
            (with (text (std/field (std/field request 'reply) 'text)
                   evidence (std/field request 'evidence_refs)
                   dependencies (std/field request 'resource_version_dependencies)
                   checkpoint (+ latest 1))
              (with (invocation (cwr/demo-ref instance 'reply-action checkpoint)
                     outcome (cwr/demo-ref instance 'reply-action-outcome checkpoint)
                     reply (cwr/demo-ref instance 'message checkpoint)
                     response-outcome (cwr/demo-ref instance 'response-outcome checkpoint))
                (let conflict (cwr/demo-reply-conflict instance actor latest dependencies)
                  (let status (if conflict 409
                                  (and text (string text)
                                       (no (std/field request 'game_state_edits))
                                       (all (fn (evidence-ref)
                                              (cwr/demo-read instance actor evidence-ref latest))
                                            evidence)) 200
                                  400)
                    (cwr/demo-commit instance checkpoint
                      (if (= status 200)
                          (let (ref version readers thread)
                               (cwr/demo-read instance actor conversation latest)
                            (list
                              (list reply checkpoint members
                                (append
                                  (list (list 'author_ref actor)
                                        (list 'conversation_ref conversation)
                                        (list 'reply_to_message_ref (std/field data 'source_message_ref))
                                        (list 'fulfilled_invocation_ref response)
                                        (list 'text text))
                                  (if evidence (list (list 'evidence_refs evidence)))))
                              (list conversation checkpoint readers
                                (cwr/demo-append-ref thread 'message_refs reply))
                              (list response checkpoint members
                                (put 'final_outcome_ref (list response-outcome)
                                  (put 'state '(completed) data)))
                              (list response-outcome checkpoint members
                                (cwr/demo-outcome 200 response checkpoint
                                  (list (list 'reply_message_ref reply))))
                              (list invocation checkpoint members (cwr/demo-completed outcome))
                              (list outcome checkpoint members
                                (cwr/demo-outcome 200 invocation checkpoint
                                  (list (list 'reply_message_ref reply)
                                        (list 'fulfilled_invocation_ref response)
                                        (list 'response_outcome_ref response-outcome))))))
                          (list
                            (list invocation checkpoint (list actor)
                              (list '(state failed) (list 'final_outcome_ref outcome)))
                            (list outcome checkpoint (list actor)
                              (cwr/demo-outcome status invocation checkpoint
                                (if conflict (list (list 'conflicting_dependency conflict))
                                    '((reason invalid-reply)))))))
                      (cons (list key (list conversation request) invocation) requests))
                    invocation)))))))))

```

A response request can require an installed software integration. The runtime
admits the response under @gm’s identity, then calls that integration with its
own session. Repeating the request returns the original invocation ref.

```rbel code=demo-request-response
(def cwr/demo-fail-unfinished-response (instance actor invocation)
  (let (latest records requests) (cwr/demo-state instance)
    (let (ref version readers data) (cwr/demo-read instance actor invocation latest)
      (if (id 'pending (std/field data 'state))
          (let checkpoint (+ latest 1)
            (let outcome (cwr/demo-ref instance 'response-outcome checkpoint)
              (cwr/demo-commit instance checkpoint
                (list
                  (list invocation checkpoint readers
                    (put 'final_outcome_ref (list outcome) (put 'state '(failed) data)))
                  (list outcome checkpoint readers
                    (cwr/demo-outcome 500 invocation checkpoint
                      '((reason software-response-failed)))))
                requests)))))))

(def cwr/demo-dispatch-response (instance caller target request key)
  (with (fixture (car instance)
         integration (std/field request 'required_execution_integration_ref))
    (let handler (std/field (std/field fixture 'software_responses)
                   (list target integration))
      (if (no handler) (err 'unsupported-response-integration)
          (if (std/field request 'acknowledge_inbox_item_ref) (err 'invalid-response-request)
              (let receipt (cwr/demo-admit-response instance caller target integration request key)
                (with (invocation (std/field receipt 'invocation_ref)
                       session (cwr/open-session (std/field fixture 'runtime_ref)
                                 instance target integration))
                  (let (ref version readers data)
                       (cwr/demo-read instance target invocation (std/field receipt 'checkpoint_ref))
                    (safe (handler session invocation
                            (std/field data 'source_message_ref) (std/field data 'conversation_ref)))
                    (cwr/demo-fail-unfinished-response instance target invocation)
                    invocation))))))))

(def cwr/demo-request-message-invocation (session target action request grants)
  (if (no (mem action '(reply_to--message respond_to--message))) (err 'unsupported-invocation)
      (let (actor instance) (cwr/demo-authorize session action grants)
        (let key (cwr/demo-request-key action actor (std/field request 'request_id))
          (let previous (cwr/demo-retry key (list target request) (caddr (cwr/demo-state instance)))
            (if (id action 'respond_to--message)
                (if previous (std/field previous 'invocation_ref)
                    (cwr/demo-dispatch-response instance actor target request key))
                (or previous
                    (cwr/demo-finish-response instance actor
                      (caddr (cwr/demo-session-binding session)) target request key))))))))
```

A read receipt identifies the version @gm saw. A reaction records the emoji
@gm chose. Both are published to the conversation and can be read through
the refs stored there.

```rbel code=demo-message-activity
(def cwr/demo-record-message-activity (instance actor operation source request key)
  (let (latest records requests) (cwr/demo-state instance)
    (let (ref version readers message) (cwr/demo-read instance actor source latest)
      (with (audience (std/field request 'audience_ref)
             reaction (std/field request 'reaction)
             source-version (std/field request 'source_version_ref)
             read-receipt (id operation 'publish-read-receipt))
        (let emoji (std/field reaction 'emoji)
          (if (no (and (pair source) (id (cadr source) 'message)
                       (= audience (std/field message 'conversation_ref))
                       (if read-receipt (= source-version version)
                           (and emoji (string emoji)))))
              (err 'invalid-message-activity)
              (let (ref version members thread) (cwr/demo-read instance actor audience latest)
                (let checkpoint (+ latest 1)
                  (with (activity (cwr/demo-ref instance
                                    (if read-receipt 'read-receipt 'reaction) checkpoint)
                         invocation (cwr/demo-ref instance operation checkpoint)
                         outcome (cwr/demo-ref instance 'message-activity-outcome checkpoint))
                    (let result (list
                            (list (if read-receipt 'read_receipt_ref 'reaction_ref) activity))
                      (let receipt
                           (append result (list (list 'invocation_ref invocation)
                                                (list 'checkpoint_ref checkpoint)))
                        (cwr/demo-commit instance checkpoint
                          (list
                            (list activity checkpoint members
                              (list (list 'author_ref actor)
                                    (list 'audience_ref audience)
                                    (list 'source_message_ref source)
                                    (if read-receipt (list 'source_version_ref source-version)
                                        (list 'reaction reaction))))
                            (list audience checkpoint members
                              (cwr/demo-append-ref thread
                                (if read-receipt 'read_receipt_refs 'reaction_refs) activity))
                            (list invocation checkpoint members (cwr/demo-completed outcome))
                            (list outcome checkpoint members
                              (cwr/demo-outcome 200 invocation checkpoint result)))
                          (cons (list key (list source request) receipt) requests))
                        receipt)))))))))))

(def cwr/demo-publish-message-activity (session operation source request grants)
  (let (actor instance) (cwr/demo-authorize session operation grants)
    (let key (cwr/demo-request-key operation actor (std/field request 'request_id))
      (or (cwr/demo-retry key (list source request) (caddr (cwr/demo-state instance)))
          (cwr/demo-record-message-activity instance actor operation source request key)))))

(def cwr/publish-read-receipt (session source request grants)
  (cwr/demo-publish-message-activity session 'publish-read-receipt source request grants))

(def cwr/add-reaction (session source request grants)
  (cwr/demo-publish-message-activity session 'add-reaction source request grants))
```

Once the response is pending, its executor can publish `responding` to the
conversation. The runtime links the response and conversation to the progress
outcome at the same checkpoint. The outcome stays in history when the reply
completes the response.

```rbel code=demo-publish-progress
(def cwr/demo-record-progress (instance actor invocation request key)
  (let (latest records requests) (cwr/demo-state instance)
    (let (ref version readers response) (cwr/demo-read instance actor invocation latest)
      (with (audience (std/field request 'audience_ref)
             activity (std/field request 'activity))
        (if (no (and (id actor (std/field response 'executor_ref))
                     (id 'pending (std/field response 'state))
                     (id 'responding activity)
                     (= audience (std/field response 'conversation_ref))))
            (err 'invalid-progress)
            (let (ref version members thread) (cwr/demo-read instance actor audience latest)
              (let checkpoint (+ latest 1)
                (let outcome (cwr/demo-ref instance 'progress-outcome checkpoint)
                  (let published
                       (list '(status_code 200) '(complete nil)
                             (list 'invocation_ref invocation)
                             (list 'outcome_ref outcome)
                             (list 'checkpoint_ref checkpoint)
                             (list 'result (list (list 'activity activity))))
                    (cwr/demo-commit instance checkpoint
                      (list
                        (list outcome checkpoint members published)
                        (list invocation checkpoint readers
                          (put 'progress_outcome_ref (list outcome) response))
                        (list audience checkpoint members
                          (cwr/demo-append-ref thread 'progress_outcome_refs outcome)))
                      (cons (list key (list invocation request) published) requests))
                    published)))))))))

(def cwr/publish-progress (session invocation request grants)
  (let (actor instance) (cwr/demo-authorize session 'publish-progress grants)
    (let key (cwr/demo-request-key 'publish-progress actor (std/field request 'submission_id))
      (or (cwr/demo-retry key (list invocation request) (caddr (cwr/demo-state instance)))
          (cwr/demo-record-progress instance actor invocation request key)))))
```

## Action admission and execution

A graph supplies `actions`, keyed by target and action. Each contract names its
capability and input/output predicates. The selected binding identifies an
executor integration; `action_handlers` optionally supplies software for it.
A person integration needs no software handler. Configuration functions are
trusted local code, and fixture grants remain operation allowlists.

Requesting an action records its invocation, validates the input and caller's
authority, and selects execution. An accepted invocation stays pending. The
request neither calls a handler nor waits for a result. Request IDs recover the
same invocation; changed inputs under an existing ID are conflicts.

```rbel code=action-admission
(def cwr/create-graph (configuration)
  (cwr/demo-instance configuration))

(def cwr/action-permitted (graph actor capability grants)
  (some (fn ((ref grantee operations))
          (and (id actor grantee) (mem ref grants) (mem capability operations)))
        (std/field (car graph) 'grants)))

(def cwr/action-contract (graph target action)
  (std/field (std/field (car graph) 'actions) (list target action)))

(def cwr/admit-action (graph actor target action request grants key)
  (let (latest records requests) (cwr/demo-state graph)
    (let checkpoint (+ latest 1)
      (let invocation (cwr/demo-ref graph 'invocation checkpoint)
        (cwr/demo-commit graph checkpoint
          (list (list invocation checkpoint (list actor target)
            (append
              (list '(state pending)
                    (list 'caller_ref actor)
                    (list 'target_ref target)
                    (list 'action action)
                    (list 'input (std/field request 'input))
                    (list 'requested_grant_refs grants)
                    (list 'outcome_refs nil))
              (if (std/field request 'parent_invocation_ref)
                  (list (list 'parent_invocation_ref
                              (std/field request 'parent_invocation_ref)))))))
          (cons (list key (list target request grants) invocation) requests))
        invocation))))

(def cwr/select-action (graph actor invocation integration)
  (let (latest records requests) (cwr/demo-state graph)
    (let (ref version readers data) (cwr/demo-read graph actor invocation latest)
      (cwr/demo-commit graph (+ latest 1)
        (list (list invocation (+ latest 1) readers
          (put 'execution_integration_ref (list integration)
            (put 'executor_ref (list (std/field data 'target_ref)) data))))
        requests)
      invocation)))

(def cwr/finish-action (graph actor invocation status result)
  (let (latest records requests) (cwr/demo-state graph)
    (let (ref version readers data) (cwr/demo-read graph actor invocation latest)
      (let checkpoint (+ latest 1)
        (let outcome (cwr/demo-ref graph 'outcome checkpoint)
          (cwr/demo-commit graph checkpoint
            (list
              (list invocation checkpoint readers
                (put 'state (list (if (= status 200) 'completed 'failed))
                  (put 'final_outcome_ref (list outcome)
                    (cwr/demo-append-ref data 'outcome_refs outcome))))
              (list outcome checkpoint readers
                (cwr/demo-outcome status invocation checkpoint result)))
            requests)
          invocation)))))

(def cwr/request-action (session target action request grants)
  (let (actor graph) (cwr/demo-session session)
    (let key (cwr/demo-request-key action actor (std/field request 'request_id))
      (or (cwr/demo-retry key (list target request grants) (caddr (cwr/demo-state graph)))
          (let invocation (cwr/admit-action graph actor target action request grants key)
            (with (input (std/field request 'input)
                   contract (cwr/action-contract graph target action)
                   integration (std/field (std/field (car graph) 'bindings) target)
                   required (std/field request 'required_execution_integration_ref))
              (if (no contract)
                  (cwr/finish-action graph actor invocation 404 '((reason action-unavailable)))
                  (no (safe ((std/field contract 'input_valid) input)))
                  (cwr/finish-action graph actor invocation 400 '((reason invalid-action-input)))
                  (no (cwr/action-permitted graph actor (std/field contract 'capability) grants))
                  (cwr/finish-action graph actor invocation 403 '((reason permission-denied)))
                  (or (no integration) (and required (no (= required integration))))
                  (cwr/finish-action graph actor invocation 422 '((reason integration-unavailable)))
                  (cwr/select-action graph actor invocation integration))))))))

(def cwr/request-invocation (session target action request grants)
  (if (mem action '(reply_to--message respond_to--message))
      (cwr/demo-request-message-invocation session target action request grants)
      (cwr/request-action session target action request grants)))
```

## Receive pending work

The executor opens its own participant-bound session. Receiving an invocation
requires an execution grant and must match both the selected coworker and the
selected integration. The runtime changes pending work to running and returns
its recorded input and context. Receiving running work again reads the same
context without another state change. Caller grants do not authorize completion.

```rbel code=receive-invocation
(def cwr/executor-data (session invocation operation grants)
  (let (actor graph) (cwr/demo-authorize session operation grants)
    (let (ref version readers data)
         (cwr/demo-read graph actor invocation (car (cwr/demo-state graph)))
      (if (and (id actor (std/field data 'executor_ref))
               (id (caddr (cwr/demo-session-binding session))
                   (std/field data 'execution_integration_ref)))
          data
          (err 'wrong-invocation-executor)))))

(def cwr/receive-invocation (session invocation grants)
  (let data (cwr/executor-data session invocation 'execute--invocation grants)
    (if (std/field data 'final_outcome_ref) (err 'invocation-completed))
    (if (no (mem (std/field data 'state) '(pending running))) (err 'invocation-unavailable))
    (let (actor graph) (cwr/demo-session session)
      (let running (put 'state '(running) data)
        (if (id 'pending (std/field data 'state))
            (let (latest records requests) (cwr/demo-state graph)
              (let (ref version readers data) (cwr/demo-read graph actor invocation latest)
                (cwr/demo-commit graph (+ latest 1)
                  (list (list invocation (+ latest 1) readers running)) requests))))
        (cons (list 'invocation_ref invocation) running)))))
```

## Submit a result

A person or software executor submits a result with a submission ID. The
runtime checks the session's completion grant and exact execution binding,
then validates successful output. Invalid output records a non-final rejection
without completing the invocation. A corrected result uses a new submission ID.
An explicit failure uses status 500; successful completion uses 200.

Repeating the same submission recovers its receipt, including after completion.
Changing its contents conflicts. A new submission after final completion is
rejected. Reads and rejected executor identities create no new records.

```rbel code=submit-invocation-result
(def cwr/reject-action-result (graph actor invocation)
  (let (latest records requests) (cwr/demo-state graph)
    (let (ref version readers data) (cwr/demo-read graph actor invocation latest)
      (let checkpoint (+ latest 1)
        (let outcome (cwr/demo-ref graph 'outcome checkpoint)
          (cwr/demo-commit graph checkpoint
            (list
              (list invocation checkpoint readers
                (cwr/demo-append-ref data 'outcome_refs outcome))
              (list outcome checkpoint readers
                (list '(status_code 400) '(complete nil)
                      (list 'invocation_ref invocation)
                      (list 'checkpoint_ref checkpoint)
                      '(result ((reason invalid-action-result))))))
            requests)
          outcome)))))

(def cwr/submit-result (session invocation request grants)
  (let data (cwr/executor-data session invocation 'complete--invocation grants)
    (let (actor graph) (cwr/demo-session session)
      (let key (cwr/demo-request-key 'complete--invocation actor
                    (std/field request 'submission_id))
        (let input (list invocation request grants)
          (or (cwr/demo-retry key input (caddr (cwr/demo-state graph)))
              (do
                (if (std/field data 'final_outcome_ref) (err 'invocation-completed))
                (if (no (id 'running (std/field data 'state))) (err 'invocation-not-running))
                (with (status (or (std/field request 'status_code) 200)
                       result (std/field request 'result)
                       contract (cwr/action-contract graph (std/field data 'target_ref)
                                                      (std/field data 'action)))
                  (if (no (mem status '(200 500))) (err 'invalid-completion-status))
                  (let outcome
                       (if (and (= status 200)
                                (no (safe ((std/field contract 'output_valid)
                                             (std/field data 'input) result))))
                           (cwr/reject-action-result graph actor invocation)
                           (do (cwr/finish-action graph actor invocation status result)
                               (cwr/await-outcome session invocation)))
                    (let (latest records requests) (cwr/demo-state graph)
                      (let (ref version readers outcome-data)
                           (cwr/demo-read graph actor outcome latest)
                        (let receipt (list (list 'invocation_ref invocation)
                                           (list 'outcome_ref outcome)
                                           (list 'complete (std/field outcome-data 'complete)))
                          (cwr/demo-commit graph latest nil
                            (cons (list key input receipt) requests))
                          receipt))))))))))))
```

## Run configured software explicitly

`cwr/run-invocation` is an executor convenience: receive work, call its software
handler, and submit the result through the same completion operation used by a
person. Handler failures and invalid generated results end with retained failure
outcomes. Running completed work again returns its outcome without calling the
handler. No scheduler or background worker is implied by this local helper.

```rbel code=run-software-invocation
(def cwr/run-invocation (session invocation grants)
  (let existing (cwr/executor-data session invocation 'execute--invocation grants)
    (cwr/executor-data session invocation 'complete--invocation grants)
    (if (std/field existing 'final_outcome_ref)
        (std/field existing 'final_outcome_ref)
        (let context (cwr/receive-invocation session invocation grants)
          (let (actor graph) (cwr/demo-session session)
            (let handler (std/field (std/field (car graph) 'action_handlers)
                           (list actor (std/field context 'execution_integration_ref)
                                       (std/field context 'action)))
              (if (no handler) (err 'software-handler-unavailable))
              (let returned (safe (list (handler session invocation (std/field context 'input))))
                (let receipt
                     (cwr/submit-result session invocation
                       (list (list 'submission_id (append "software-result-" (prs (caddr invocation))))
                             (list 'status_code (if returned 200 500))
                             (list 'result (if returned (car returned) '((reason executor-failed)))))
                       grants)
                  (if (no (std/field receipt 'complete))
                      (cwr/submit-result session invocation
                        (list (list 'submission_id (append "software-failure-" (prs (caddr invocation))))
                              '(status_code 500) '(result ((reason invalid-action-result)))) grants))
                  (cwr/await-outcome session invocation)))))))))
```

The adventure's software game master uses the same action dispatcher for dice
work. Its parent response must still be pending and owned by the calling
session. The child roll retains that parent ref. Its outcome remains readable
by the response's audience so the player can follow the reply's evidence.

```rbel code=adventure-roll-action
(def cwr/demo-request-roll (session target parent sides seed grants)
  (let (actor graph) (cwr/demo-session session)
    (let (ref version readers response)
         (cwr/demo-read graph actor parent (car (cwr/demo-state graph)))
      (if (no (and (id 'pending (std/field response 'state))
                   (id actor (std/field response 'executor_ref))
                   (id (caddr (cwr/demo-session-binding session))
                       (std/field response 'execution_integration_ref))))
          (err 'roll-unavailable)
          (let invocation
               (cwr/request-invocation session target 'roll--die
                 (list (list 'request_id (prs (list parent target sides seed)))
                       (list 'parent_invocation_ref parent)
                       (list 'input (list (list 'sides sides) (list 'seed seed))))
                 grants)
            (let execution (cwr/run-invocation
                             (cwr/open-session (std/field (car graph) 'runtime_ref) graph target
                               (std/field (std/field (car graph) 'bindings) target))
                             invocation
                             (std/field (std/field (car graph) 'execution_grants)
                               (list target (std/field (std/field (car graph) 'bindings) target))))
              (let outcome (cwr/await-outcome session invocation)
              (let (latest records requests) (cwr/demo-state graph)
                (let (ref version audience data) (cwr/demo-read graph actor invocation latest)
                  (let (ref version audience result) (cwr/demo-read graph actor outcome latest)
                    (if (no (= 200 (std/field result 'status_code))) (err 'roll-failed))
                    (cwr/demo-commit graph (+ latest 1)
                      (list
                        (list invocation (+ latest 1) readers
                          (put 'source_message_ref
                            (list (std/field response 'source_message_ref)) data))
                        (list outcome (+ latest 1) readers result))
                      requests)
                    outcome))))))))))
```
