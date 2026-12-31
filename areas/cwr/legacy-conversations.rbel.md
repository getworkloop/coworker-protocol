# Legacy conversation adapter

The graph log already distinguishes application rows (four fields)
from entities (a fifth field pins the publication). The same local ref
can occur in both namespaces. Adapter operations select the former.
Generic entity APIs and ordinary resource reads select the publication
when installed. Use `cwr/read--adapter-resource` for an old receipt in
a mixed graph. Neither reader falls through to the other namespace.

The [original discussion schema](../cwp/entities/conversation.rbel.md)
also indexes legacy data. Its logical IDs own those rows across revisions.
A graph binds one logical ID per indexed kind. Migrating that particular
schema to a different publication still requires an explicit conversion.

```rbel code
(namespace cwr)
(set discussion-slots
  '((conversation cwp://01a2c7e6-dd36-7683-8cbe-73c64d802755)
    (message cwp://01a2c7e6-dd36-7683-8cbe-73c00540c3cc)))

(define-function adapter-owned? (definition)
  (let id (cwp/logical-ref definition)
    (any? discussion-slots (function (slot) (= id (second slot))))))
(export adapter-owned?)

(define-function adapter-index? (kind definition)
  (let id (record/get discussion-slots kind)
    (and id (= id (cwp/logical-ref definition)))))
(export adapter-index?)

(define-function adapter-row? (kind pin)
  (or (not pin) (= (record/get discussion-slots kind) (cwp/revision-owner pin))))
(export adapter-row?)

; Callers that require exclusive discussion slots can still check them.
(define-function check--discussion (graph)
  (let types (first (cwr/entity-plan (cwr/get--graph-state graph)))
    (each slot discussion-slots
      (let definition (record/get types (first slot))
        (when (and definition (not (adapter-index? (first slot) definition)))
          (error 'permission-denied))))))
(export check--discussion)

(define-function find--application (graph ref checkpoint)
  (cwr/find--record graph ref checkpoint t))

(export find--application)

(define-function read--application (graph actor ref checkpoint)
  (cwr/read--record graph actor ref checkpoint t))
(export read--application)

(define-function read--adapter-version (session ref at grants)
  (with ((actor graph) (cwr/authorize--operation session 'read-resource grants)
         state (cwr/get--graph-state graph)
         checkpoint (if (identical? at 'latest) (first state) at))
    (if (cwr/shared-slot? (cwr/entity-plan state) ref)
        (do (unless (<= 0 checkpoint (first state)) (error 'unknown-checkpoint))
            (let (key version readers data) (read--application graph actor ref checkpoint)
              (record/create 'checkpoint_ref checkpoint 'version_ref version 'data data)))
        (cwr/read--resource-version session ref at grants))))
(export read--adapter-version)

(define-function read--adapter-resource (session ref (optional grants (cwr/get--session-grants session)))
  (record/get (read--adapter-version session ref 'latest grants) 'data))
(export read--adapter-resource)
```

## Connect old action handlers

These records share the historical graph log with generic invocations.
Their origin determines dispatch even when a pack publishes the same name.
The session dispatcher recognizes the two original actions before
looking up ordinary pack actions.

```rbel code
(define-function adapter-kind? (kind)
  (contains? '(conversation message grade response response-outcome create-conversation create-conversation-outcome
               post post-outcome reply-action reply-action-outcome progress-outcome
               reaction read-receipt publish-read-receipt add-reaction
               remove-reaction message-activity-outcome) kind))

(define-function adapter-action? (action)
  (contains? '(reply_to--message respond_to--message) action))

(define-function adapter-contract (action)
  (when (identical? action 'respond_to--message) (list cwp/respond-to-message-action)))

(define-function adapter-handler (handler)
  (function (session invocation source conversation)
    (handler session invocation 'respond_to--message
      (list (list 'source_message_ref source) (list 'conversation_ref conversation))
      cwp/respond-to-message-action)))

(define-function adapter-parent? (ref data)
  (and (identical? 'response (second ref)) (identical? 'pending (record/get data 'state))))

(define-function adapter-operations () '(reply_to--message publish-progress))

(define-function adapter-worker? (worker)
  (get 'respond_to--message (record/get worker 'actions)))

(export adapter-kind?)
(export adapter-action?)
(export adapter-contract)
(export adapter-handler)
(export adapter-parent?)
(export adapter-operations)
(export adapter-worker?)
```

## Create a conversation

Creating a conversation copies the collection's participants and inbox
subscriptions. The runtime stores the conversation, invocation, and final
outcome together. `cwr/invoke--action` returns the invocation ref, which the caller
can pass to `cwr/await--outcome` to find the already-recorded outcome. Reading
that outcome gives the caller the new conversation ref.

`cwr/create--conversation` performs those steps and returns the conversation
ref, using the calling participant's graph grants. The underlying operations
remain available when the caller needs the invocation or outcome itself.

```rbel code=demo-create-conversation
(define-function invoke--action (session collection action input grants)
  (if (and (identical? action 'create--conversation) (not input))
      (let (actor instance) (cwr/authorize--operation session action grants)
        (let (latest records sends . indexes) (cwr/get--graph-state instance)
          (let (ref version readers config) (read--application instance actor collection latest)
            (let checkpoint (+ latest 1)
              (bel/with (conversation (cwr/create--ref instance 'conversation checkpoint)
                     invocation (cwr/create--ref instance 'create-conversation checkpoint)
                     outcome (cwr/create--ref instance 'create-conversation-outcome checkpoint)
                     members (or (record/get config 'members) (record/get config 'participants)))
                (if (and (not (cwr/indexed-reference? ref (record/get (first instance) 'ref)
                                                   (cwr/entity-plan (cwr/get--graph-state instance))))
                         (identical? action (record/get config 'action)) (contains? members actor))
                    (do
                      (cwr/commit--checkpoint instance checkpoint
                        (list
                          (list conversation checkpoint members
                            (list (list 'participants members)
                                  (list 'inboxes (record/get config 'inboxes))
                                  '(message_refs nil)))
                          (list invocation checkpoint members (cwr/create--completed-invocation outcome))
                          (list outcome checkpoint members
                            (cwr/create--outcome 200 invocation checkpoint
                              (list (list 'conversation_ref conversation)))))
                        sends)
                      invocation)
                    (error 'permission-denied)))))))
      (error 'unsupported-invocation)))

(define-function create--conversation (session collection)
  (with (grants (cwr/get--session-grants session)
          invocation (invoke--action session collection 'create--conversation nil grants)
          outcome (read--adapter-resource session
                               (cwr/await--outcome session invocation) grants))
    (if (not (= 200 (record/get outcome 'status_code))) (error 'conversation-creation-failed))
    (or (record/get (record/get outcome 'result) 'conversation_ref)
        (error 'conversation-creation-failed))))
(export invoke--action)
(export create--conversation)
```

Sending a message stores the caller's text and adds an item to each subscribed
recipient's inbox at the same checkpoint. The item names the message and
checkpoint so @gm can read the original text. Repeating the same send returns
its existing receipt. Reusing the same send ID for a different conversation or
text raises a conflict. Optional reply and embed addresses also participate
in retry equality. Keep the original retry representation for plain text.
A link carries no view data or authority. Check both the sender's access
and the conversation backlink before accepting a reply.

```rbel code=demo-send-message
(define-function create--delivery (instance latest checkpoint message subscription)
  (let (recipient inbox) subscription
    (let (ref version readers data) (read--application instance recipient inbox latest)
      (let item (list (list 'item_ref (list message recipient))
                      '(reason subscription)
                      (list 'source_message_ref message)
                      (list 'source_checkpoint_ref checkpoint)
                      '(state pending))
        (list inbox checkpoint readers
          (list (list 'items (prepend (record/get data 'items) item))))))))

(define-function read--editable-row (instance actor ref)
  (let row (if (adapter-index? (second ref) (record/get (first (cwr/entity-plan (cwr/get--graph-state instance))) (second ref)))
               (first (cwr/latest-entry instance ref))
               (find--application instance ref (first (cwr/get--graph-state instance))))
    (if (and row (contains? (third row) actor)) row (error 'resource-unavailable))))

(define-function append--link (instance ref data field child)
  (let plan (cwr/entity-plan (cwr/get--graph-state instance))
    (if (and (adapter-index? (second ref) (record/get (first plan) (second ref)))
             (get field (record/get (third plan) (second ref))))
      (record/with data field (list 'append-link child))
      (cwr/append--ref data field child))))

(define-function message-input (text links)
  (if links (list text links) text))

(define-function message-links (session conversation request grants)
  (with (reply (record/get request 'reply_to)
         embed (record/get request 'embed_ref)
         links nil)
    (when reply
      (unless (and (cwr/local-reference? reply (first conversation)) (= (second reply) 'message)
                   (= conversation (record/get (read--adapter-resource session reply grants) 'conversation_ref)))
        (error 'invalid-reply))
      (bel/push (list 'reply_to_message_ref reply) links))
    (when embed
      (unless (and (cwr/local-reference? embed (first conversation))
                   (cwr/read--resource session embed grants))
        (error 'invalid-embed))
      (bel/push (list 'embed_ref embed) links))
    links))

(define-function post--message (instance actor conversation send-id text links)
  (let (latest records sends . indexes) (cwr/get--graph-state instance)
    (let (ref version members data . metadata) (read--editable-row instance actor conversation)
      (let checkpoint (+ latest 1)
        (bel/with (message (cwr/create--ref instance 'message checkpoint)
               invocation (cwr/create--ref instance 'post checkpoint)
               outcome (cwr/create--ref instance 'post-outcome checkpoint)
               recipients (filter (record/get data 'inboxes)
                                (function (entry) (not (identical? actor (first entry))))))
          (let receipt (list (list 'message_ref message)
                             (list 'invocation_ref invocation)
                             (list 'checkpoint_ref checkpoint))
            (cwr/commit--checkpoint instance checkpoint
              (append
                (list
                  (list message checkpoint members
                    (append (list (list 'author_ref actor)
                                  (list 'conversation_ref conversation)
                                  (list 'text text)) links))
                  (list conversation checkpoint members
                    (append--link instance conversation data 'message_refs message))
                  (list invocation checkpoint members (cwr/create--completed-invocation outcome))
                  (list outcome checkpoint members
                    (cwr/create--outcome 200 invocation checkpoint
                      (list (list 'message_ref message)))))
                (map recipients
                     (function (subscription)
                       (create--delivery instance latest checkpoint message subscription))))
              (prepend sends (list (list actor send-id) conversation (message-input text links) receipt)))
            receipt))))))

(define-function send--message (session conversation request grants)
  (let (actor instance) (cwr/authorize--operation session 'send-message grants)
    (bel/with (send-id (record/get request 'send_id)
           text (record/get request 'text)
           sends (cwr/request-tree (cwr/get--graph-state instance)))
      (if (and (pair? conversation) (identical? (second conversation) 'conversation)
               (string? send-id) send-id (string? text) text)
          (with (previous (cwr/find--entry sends (prepend send-id actor))
                 links (message-links session conversation request grants))
            (if previous
                (let (key previous-conversation previous-text receipt) previous
                  (if (and (= conversation previous-conversation) (= (message-input text links) previous-text))
                      receipt
                      (error 'send-id-conflict)))
                (post--message instance actor conversation send-id text links)))
          (error 'invalid-message)))))
(export send--message)
```

Starting a response links pending work to the source message. When @gm supplies
an inbox item, the runtime checks the acknowledgement grant and updates that
item in the same commit. The inbox record stays visible to its owner.

```rbel code=demo-start-response
(define-function acknowledge--item (instance actor conversation source item-ref latest checkpoint)
  (let (ref version readers thread) (read--application instance actor conversation latest)
    (let inbox (record/get (record/get thread 'inboxes) actor)
      (let (ref version readers data) (read--application instance actor inbox latest)
        (let items (record/get data 'items)
          (let item (find items (function (entry) (= item-ref (record/get entry 'item_ref))))
            (if (and item (= source (record/get item 'source_message_ref))
                     (identical? 'pending (record/get item 'state)))
                (list inbox checkpoint readers
                  (list (list 'items
                    (map items
                         (function (entry)
                           (if (identical? entry item) (put 'state '(acknowledged) entry) entry))))))
                (error 'inbox-item-unavailable))))))))

(define-function admit--response (instance caller actor integration request key)
  (let (latest records requests . indexes) (cwr/get--graph-state instance)
    (bel/with (source (record/get request 'source_message_ref)
           item-ref (record/get request 'acknowledge_inbox_item_ref)
           checkpoint (+ latest 1))
      (let (ref version members message) (read--application instance actor source latest)
        (let conversation (record/get message 'conversation_ref)
          (if (and conversation (pair? source) (identical? 'message (second source))
                   (contains? members caller))
              (let invocation (cwr/create--ref instance 'response checkpoint)
                (let receipt (list (list 'invocation_ref invocation)
                                   (list 'checkpoint_ref checkpoint)
                                   (list 'execution_integration_ref integration))
                  (cwr/commit--checkpoint instance checkpoint
                    (prepend (if item-ref
                          (list (acknowledge--item instance actor conversation
                                  source item-ref latest checkpoint)))
                      (list invocation checkpoint members
                        (append
                          (list '(state pending)
                                (list 'source_message_ref source)
                                (list 'conversation_ref conversation)
                                (list 'executor_ref actor)
                                (list 'execution_integration_ref integration))
                          (if (identical? 'respond_to--message (first key))
                              (list '(action respond_to--message)
                                    (list 'caller_ref caller)
                                    (list 'required_execution_integration_ref integration))))))
                    (prepend requests (list key (list actor request) receipt)))
                  receipt))
              (error 'invalid-source-message)))))))

(define-function start--response (session participant request grants)
  (let (actor instance) (cwr/authorize--operation session 'start-response grants)
    (let integration (third (cwr/get--session-binding session))
      (if (not (and (identical? actor participant)
                   (identical? integration (record/get (record/get (first instance) 'bindings) actor))))
          (error 'permission-denied)
          (do
            (if (record/get request 'acknowledge_inbox_item_ref)
                (cwr/authorize--operation session 'acknowledge-inbox-item grants))
            (let key (cwr/create--request-key 'start-response actor (record/get request 'request_id))
              (or (cwr/retry--request key (list participant request) (third (cwr/get--graph-state instance)))
                  (admit--response instance actor participant integration request key))))))))
(export start--response)
```

`reply_to--message` checks the declared resource versions before storing
the reply. A successful commit links the reply to the original message and
completes the response and the reply action together.

```rbel code=demo-reply
(define-function find--reply-conflict (instance actor latest dependencies)
  (find dependencies
        (function ((ref expected))
          (let (ref version readers data) (read--application instance actor ref latest)
            (not (= expected version))))))

(define-function finish--response (instance actor integration conversation request key)
  (let (latest records requests . indexes) (cwr/get--graph-state instance)
    (let response (record/get request 'fulfills_invocation_ref)
      (let (ref version members data) (read--application instance actor response latest)
        (if (not (and (identical? 'response (second ref))
                     (identical? actor (record/get data 'executor_ref))
                     (identical? integration (record/get data 'execution_integration_ref))
                     (= conversation (record/get data 'conversation_ref))
                     (identical? 'pending (record/get data 'state))))
            (error 'response-unavailable)
            (bel/with (text (record/get (record/get request 'reply) 'text)
                   evidence (record/get request 'evidence_refs)
                   dependencies (record/get request 'resource_version_dependencies)
                   checkpoint (+ latest 1))
              (bel/with (invocation (cwr/create--ref instance 'reply-action checkpoint)
                     outcome (cwr/create--ref instance 'reply-action-outcome checkpoint)
                     reply (cwr/create--ref instance 'message checkpoint)
                     response-outcome (cwr/create--ref instance 'response-outcome checkpoint))
                (let conflict (find--reply-conflict instance actor latest dependencies)
                  (let status (if conflict 409
                                  (and text (string? text)
                                       (not (record/get request 'game_state_edits))
                                       (all? evidence
                                             (function (evidence-ref)
                                               (read--application instance actor evidence-ref latest)))) 200
                                  400)
                    (cwr/commit--checkpoint instance checkpoint
                      (if (= status 200)
                          (let (ref version readers thread)
                               (read--editable-row instance actor conversation)
                            (list
                              (list reply checkpoint members
                                (append
                                  (list (list 'author_ref actor)
                                        (list 'conversation_ref conversation)
                                        (list 'reply_to_message_ref (record/get data 'source_message_ref))
                                        (list 'fulfilled_invocation_ref response)
                                        (list 'text text))
                                  (if evidence (list (list 'evidence_refs evidence)))))
                              (list conversation checkpoint readers
                                (append--link instance conversation thread 'message_refs reply))
                              (list response checkpoint members
                                (put 'final_outcome_ref (list response-outcome)
                                  (put 'state '(completed) data)))
                              (list response-outcome checkpoint members
                                (cwr/create--outcome 200 response checkpoint
                                  (list (list 'reply_message_ref reply))))
                              (list invocation checkpoint members (cwr/create--completed-invocation outcome))
                              (list outcome checkpoint members
                                (cwr/create--outcome 200 invocation checkpoint
                                  (list (list 'reply_message_ref reply)
                                        (list 'fulfilled_invocation_ref response)
                                        (list 'response_outcome_ref response-outcome))))))
                          (list
                            (list invocation checkpoint (list actor)
                              (list '(state failed) (list 'final_outcome_ref outcome)))
                            (list outcome checkpoint (list actor)
                              (cwr/create--outcome status invocation checkpoint
                                (if conflict (list (list 'conflicting_dependency conflict))
                                    '((reason invalid-reply)))))))
                      (prepend requests (list key (list conversation request) invocation)))
                    invocation)))))))))

```

A response request can require an installed software integration. The runtime
admits the response under @gm’s identity, then calls that integration with its
own session. Repeating the request returns the original invocation ref.

```rbel code=demo-request-response
(define-function fail--unfinished-response (instance actor invocation)
  (let (latest records requests . indexes) (cwr/get--graph-state instance)
    (let (ref version readers data) (read--application instance actor invocation latest)
      (if (and (identical? 'response (second ref)) (identical? 'pending (record/get data 'state)))
          (let checkpoint (+ latest 1)
            (let outcome (cwr/create--ref instance 'response-outcome checkpoint)
              (cwr/commit--checkpoint instance checkpoint
                (list
                  (list invocation checkpoint readers
                    (put 'final_outcome_ref (list outcome) (put 'state '(failed) data)))
                  (list outcome checkpoint readers
                    (cwr/create--outcome 500 invocation checkpoint
                      '((reason software-response-failed)))))
                requests)))))))

(export fail--unfinished-response)

```

A session integration with a declared response action and execution grants
can pull pending responses. Admission persists the work before returning.
A pull leaves it pending until the atomic reply commit, so one consumer
per integration can resume after a restart. This scan assumes a small graph.
Inline handlers still run to completion during dispatch.

```rbel code=session-responses
(define-function session-response? (fixture actor integration)
  (let route (list actor integration)
    (and (contains? (record/get fixture 'manual_integrations) route)
         (record/get (record/get fixture 'execution_grants) route)
         (record/get (record/get fixture 'actions) (list actor 'respond_to--message)))))

(define-function next--response (session grants)
  (let (actor instance) (cwr/authorize--operation session 'execute--invocation grants)
    (let integration (third (cwr/get--session-binding session))
      (unless (session-response? (first instance) actor integration)
        (error 'unsupported-response-integration))
      (let row (find (reverse (second (cwr/get--graph-state instance)))
                     (function ((ref version readers data . metadata))
                       (and (not metadata) (pair? ref) (identical? 'response (second ref))
                            (identical? 'pending (record/get data 'state))
                            (identical? 'respond_to--message (record/get data 'action))
                            (identical? actor (record/get data 'executor_ref))
                            (identical? integration (record/get data 'execution_integration_ref))
                            (identical? 'pending (record/get (read--adapter-resource session ref grants) 'state)))))
        (when row (first row))))))
(export next--response)
```

## Invite a responder to an existing conversation

A participant can invite a coworker with a session that can answer
messages. Change the readers of the conversation and future messages.
Earlier messages keep their original readers, including on a retry.

```rbel code=invite-responder
(define-function invite--coworker (session conversation actor id)
  (with ((caller graph) (cwr/authorize--operation session 'respond_to--message (cwr/get--session-grants session))
         (latest records requests . indexes) (cwr/get--graph-state graph)
         key (cwr/create--request-key 'invite-coworker caller id)
         input (list conversation actor)
         fixture (first graph))
    (or (cwr/retry--request key input requests)
        (let (ref version readers data) (read--application graph caller conversation latest)
          (unless (and (identical? 'conversation (second ref))
                       (contains? (record/get data 'participants) caller)
                       (session-response? fixture actor (record/get (record/get fixture 'bindings) actor)))
            (error 'invalid-recipient))
          (with (next (+ 1 latest)
                 members (if (contains? readers actor) readers (append readers (list actor))))
            (cwr/commit--checkpoint graph next
              (list (list ref next members (record/with data 'participants members)))
              (prepend requests (list key input actor)))
            actor)))))
(export invite--coworker)
```

## Stop a pending response

```rbel code=stop-pending

; A current participant with access to the request can stop it. Completion
; and withdrawal compete for the same pending state in the graph log.
(define-function stop--response (session invocation request-id (optional time))
  (let (actor graph) (cwr/authorize--operation session 'respond_to--message (cwr/get--session-grants session))
    (let (latest records requests . indexes) (cwr/get--graph-state graph)
      (let (ref version readers data) (read--application graph actor invocation latest)
        (unless (and (identical? 'response (second ref))
                     (identical? 'respond_to--message (record/get data 'action))
                     (let (room version audience thread)
                       (read--application graph actor (record/get data 'conversation_ref) latest)
                     (and (contains? (record/get thread 'participants) actor)
                          (read--application graph actor (record/get data 'source_message_ref) latest))))
          (error 'unauthorized-stop))
        (when (identical? 'pending (record/get data 'state))
          (with (checkpoint (+ latest 1) outcome (cwr/create--ref graph 'response-outcome checkpoint))
            (cwr/commit--checkpoint graph checkpoint
              (list (list invocation checkpoint readers
                      (record/with data 'state 'stopped 'final_outcome_ref outcome
                        'stop_request_id request-id 'stopped_by actor 'stopped_at_ms time))
                    (list outcome checkpoint readers
                      (cwr/create--outcome 409 invocation checkpoint (record/create 'reason 'stopped-by-participant 'stopped_by actor))))
              requests)))))))
(export stop--response)

; Stage a local provider request without running the provider during an edit.
(define-function queue--response (session target request)
  (let (actor graph) (cwr/authorize--operation session 'respond_to--message (cwr/get--session-grants session))
    (with (fixture (first graph)
            integration (record/get (record/get fixture 'bindings) target)
            key (cwr/create--request-key 'respond_to--message actor (record/get request 'request_id)))
      (unless (record/get (record/get fixture 'software_responses) (list target integration))
        (error 'unsupported-response-integration))
      (or (cwr/retry--request key (list target request) (third (cwr/get--graph-state graph)))
          (admit--response graph actor target integration request key)))))
(export queue--response)

(define-function dispatch--response (instance caller target request key)
  (with (fixture (first instance)
          integration (or (record/get request 'required_execution_integration_ref)
                          (record/get (record/get fixture 'bindings) target))
          handler (record/get (record/get fixture 'software_responses) (list target integration)))
    (unless (or handler (session-response? fixture target integration))
      (error 'unsupported-response-integration))
    (when (record/get request 'acknowledge_inbox_item_ref) (error 'invalid-response-request))
    (let receipt (admit--response instance caller target integration request key)
      (let invocation (record/get receipt 'invocation_ref)
        (when handler
          (let session (cwr/open--session instance target integration)
            (let (ref version readers data)
                 (read--application instance target invocation (record/get receipt 'checkpoint_ref))
              (safe (handler session invocation
                      (record/get data 'source_message_ref) (record/get data 'conversation_ref)))
              (fail--unfinished-response instance target invocation))))
        invocation))))

(define-function request--adapter-invocation (session target action request grants)
  (if (not (adapter-action? action)) (error 'unsupported-invocation)
      (let (actor instance) (cwr/authorize--operation session action grants)
        (let key (cwr/create--request-key action actor (record/get request 'request_id))
          (let previous (cwr/retry--request key (list target request) (third (cwr/get--graph-state instance)))
            (if (identical? action 'respond_to--message)
                (if previous (record/get previous 'invocation_ref)
                    (dispatch--response instance actor target request key))
                (or previous
                    (finish--response instance actor
                      (third (cwr/get--session-binding session)) target request key))))))))
(export request--adapter-invocation)

(define-function request--message-invocation (session target action request grants)
  (request--adapter-invocation session target action request grants))
(export request--message-invocation)
```

A read receipt identifies the version @gm saw. The conversation's
`reaction_refs` lists the active reactions. Each session can add or remove
its own reaction using the source message, its conversation as `audience_ref`
and the exact `reaction.emoji` string. Grant `add-reaction` and
`remove-reaction` independently.

A new request records a completed invocation even if the desired state
already holds. Add returns the active ref. Remove returns the removed ref
or nil if absent. Earlier checkpoints and receipts remain readable.
Retrying a request returns the original receipt without changing the current
reactions. No message or response request is created.

### Find reactions on one message

Keep the conversation's ordered list for existing readers. Group the same
refs by message so an ordinary read or write only opens reactions on its
source. Older logs have just the ordered list. Derive the groups from it
and save them with the next reaction change, without rewriting history.

```rbel code=reaction-groups
(define-function group-reactions (instance latest refs groups)
  (if (not refs) groups
      (let data (third (rest (find--application instance (first refs) latest)))
        (group-reactions instance latest (rest refs)
          (cwr/append--ref groups (record/get data 'source_message_ref) (first refs))))))

(define-function reaction-groups (instance latest thread)
  (if (get 'reactions_by_message thread) (record/get thread 'reactions_by_message)
      (group-reactions instance latest (record/get thread 'reaction_refs) nil)))

(define-function matching-reactions (instance latest refs actor emoji)
  (filter refs (function (ref)
    (let data (third (rest (find--application instance ref latest)))
      (and (= actor (record/get data 'author_ref))
           (= emoji (record/get (record/get data 'reaction) 'emoji)))))))

(define-function change-reactions (thread groups source added removed)
  (let update (function (refs)
                (if added (append refs (list added))
                    (filter refs (function (ref) (not (contains? removed ref))))))
    (let current (update (record/get groups source))
      (record/with thread 'reaction_refs (update (record/get thread 'reaction_refs))
        'reactions_by_message (if current (put source (list current) groups)
                                  (record/without groups source))))))
```

A participant can read a new post without access to earlier reactions in
the same conversation. Check access to the post first, then return only
the reactions on that post that the participant can read. Older writers
could save the same reaction twice. Show it once and keep both refs for
removal.

```rbel code=list-message-reactions
(define-function list--reactions (session source)
  (with ((actor instance) (cwr/authorize--operation session 'read-resource (cwr/get--session-grants session))
         latest (first (cwr/get--graph-state instance))
         message (third (rest (read--application instance actor source latest)))
         audience (record/get message 'conversation_ref)
         thread (third (rest (read--application instance actor audience latest)))
         groups (reaction-groups instance latest thread))
    (let visible (filter (map (record/get groups source)
              (function (ref)
                (let (key version readers data . metadata) (find--application instance ref latest)
                  (when (and (identical? 'reaction (second key))
                             (contains? readers actor) (= source (record/get data 'source_message_ref)))
                    data)))) (function (data) data))
      (bel/dedup visible (function (a b)
        (and (= (record/get a 'author_ref) (record/get b 'author_ref))
             (= (record/get (record/get a 'reaction) 'emoji)
                (record/get (record/get b 'reaction) 'emoji))))))))
(export list--reactions)
```

### Commit message activity

A new member may see the conversation without seeing earlier messages.
Share a reaction and its operation records only with current members who
could read the source. Keep the conversation itself open to all members.

Even when the active list stays the same, commit the invocation outcome
and request receipt together so an earlier retry cannot undo a later edit.

```rbel code=demo-message-activity
(define-function record--message-activity (instance actor operation source request key)
  (with (state (cwr/get--graph-state instance)
         latest (first state)
         checkpoint (+ latest 1)
         row (read--application instance actor source latest)
         message (third (rest row))
         audience (record/get request 'audience_ref)
         reaction (record/get request 'reaction)
         emoji (record/get reaction 'emoji)
         source-version (record/get request 'source_version_ref)
         read-receipt (identical? operation 'publish-read-receipt)
         removing (identical? operation 'remove-reaction))
    (unless (and (pair? source) (identical? (second source) 'message)
                 (= audience (record/get message 'conversation_ref))
                 (if read-receipt (= source-version (second row))
                     (and emoji (string? emoji))))
      (error 'invalid-message-activity))
    (let (ref version members thread) (read--application instance actor audience latest)
      (with (readers (if read-receipt members
                     (filter members (function (member) (contains? (third row) member))))
             groups (unless read-receipt (reaction-groups instance latest thread))
             matches (matching-reactions instance latest (record/get groups source) actor emoji)
             creating (not (or removing matches))
             activity (if creating
                          (cwr/create--ref instance (if read-receipt 'read-receipt 'reaction) checkpoint)
                          (first matches))
             invocation (cwr/create--ref instance operation checkpoint)
             outcome (cwr/create--ref instance 'message-activity-outcome checkpoint)
             result (list (list (if read-receipt 'read_receipt_ref 'reaction_ref) activity))
             receipt (append result (list (list 'invocation_ref invocation)
                                          (list 'checkpoint_ref checkpoint)))
             updated (if read-receipt (cwr/append--ref thread 'read_receipt_refs activity)
                         creating (change-reactions thread groups source activity nil)
                         (and removing matches) (change-reactions thread groups source nil matches))
             changes (append
               (when creating
                 (list (list activity checkpoint readers
                   (list (list 'author_ref actor)
                         (list 'audience_ref audience)
                         (list 'source_message_ref source)
                         (if read-receipt (list 'source_version_ref source-version)
                             (list 'reaction reaction))))))
               (when updated (list (list audience checkpoint members updated)))))
        (cwr/commit--checkpoint instance checkpoint
          (append changes
            (list (list invocation checkpoint readers (cwr/create--completed-invocation outcome))
                  (list outcome checkpoint readers (cwr/create--outcome 200 invocation checkpoint result))))
          (prepend (third state) (list key (list source request) receipt)))
        receipt))))

(define-function publish--message-activity (session operation source request grants)
  (let (actor instance) (cwr/authorize--operation session operation grants)
    (let key (cwr/create--request-key operation actor (record/get request 'request_id))
      (or (cwr/retry--request key (list source request) (third (cwr/get--graph-state instance)))
          (record--message-activity instance actor operation source request key)))))

(define-function publish--read-receipt (session source request grants)
  (publish--message-activity session 'publish-read-receipt source request grants))

(define-function add--reaction (session source request grants)
  (publish--message-activity session 'add-reaction source request grants))
(define-function remove--reaction (session source request grants)
  (publish--message-activity session 'remove-reaction source request grants))
(export remove--reaction)
(export publish--read-receipt)
(export add--reaction)
```

Once the response is pending, its executor can publish `responding` to the
conversation. The runtime links the response and conversation to the progress
outcome at the same checkpoint. The outcome stays in history when the reply
completes the response.

```rbel code=demo-publish-progress
(define-function record--progress (instance actor invocation request key)
  (let (latest records requests . indexes) (cwr/get--graph-state instance)
    (let (ref version readers response) (read--application instance actor invocation latest)
      (bel/with (audience (record/get request 'audience_ref)
             activity (record/get request 'activity))
        (if (not (and (identical? 'response (second ref))
                     (identical? actor (record/get response 'executor_ref))
                     (identical? 'pending (record/get response 'state))
                     (identical? 'responding activity)
                     (= audience (record/get response 'conversation_ref))))
            (error 'invalid-progress)
            (let (ref version members thread) (read--application instance actor audience latest)
              (let checkpoint (+ latest 1)
                (let outcome (cwr/create--ref instance 'progress-outcome checkpoint)
                  (let published
                       (list '(status_code 200) '(complete nil)
                             (list 'invocation_ref invocation)
                             (list 'outcome_ref outcome)
                             (list 'checkpoint_ref checkpoint)
                             (list 'result (list (list 'activity activity))))
                    (cwr/commit--checkpoint instance checkpoint
                      (list
                        (list outcome checkpoint members published)
                        (list invocation checkpoint readers
                          (put 'progress_outcome_ref (list outcome) response))
                        (list audience checkpoint members
                          (cwr/append--ref thread 'progress_outcome_refs outcome)))
                      (prepend requests (list key (list invocation request) published)))
                    published)))))))))

(define-function publish--progress (session invocation request grants)
  (let (actor instance) (cwr/authorize--operation session 'publish-progress grants)
    (let key (cwr/create--request-key 'publish-progress actor (record/get request 'submission_id))
      (or (cwr/retry--request key (list invocation request) (third (cwr/get--graph-state instance)))
          (record--progress instance actor invocation request key)))))
(export publish--progress)
```

## Say something and receive a response

`cwr/send--prompt` sends text and returns the reply text. It selects the caller's
grants from the graph and, when there is one other participant, addresses that
participant. Supply a recipient as the optional fourth argument when needed.
For asynchronous callers, `cwr/admit--prompt` commits the same post and returns
a pair of values in a list. The first is the send receipt. Call the second
once with no arguments to dispatch the response and obtain its text. A failed
response leaves the admitted post intact.

The recipient must belong to the conversation. The helper allocates fresh IDs;
call the individual operations directly when retries need stable IDs or when
the invocation itself is needed.

```rbel code=say
(define-function create--message-id (instance actor number)
  (let candidate (append "cwr-say-" (to-text number))
    (let requests (third (cwr/get--graph-state instance))
      (if (or (get (list actor candidate) requests)
              (get (list 'respond_to--message actor candidate) requests))
          (create--message-id instance actor (+ number 1))
          candidate))))

(define-function admit--prompt (session conversation text (optional recipient))
  (if (not (and text (string? text))) (error 'expected-message))
  (let (actor instance) (cwr/resolve--session session)
    (with (grants (cwr/get--session-grants session)
            thread (read--adapter-resource session conversation grants)
            others (filter (record/get thread 'participants)
                         (function (participant) (not (identical? participant actor))))
            target (if recipient
                       (if (contains? others recipient) recipient (error 'invalid-recipient))
                       (if (and others (not (rest others))) (first others)
                           (error 'ambiguous-recipient)))
            checked-send (cwr/authorize--operation session 'send-message grants)
            checked-response (cwr/authorize--operation session 'respond_to--message grants)
            request-id (create--message-id instance actor (first (cwr/get--graph-state instance)))
            post (send--message session conversation
                    (list (list 'send_id request-id) (list 'text text)) grants))
      (list post
        (function ()
          (with (invocation (cwr/request--invocation session target 'respond_to--message
                               (list (list 'request_id request-id)
                                     (list 'source_message_ref (record/get post 'message_ref))) grants)
                  outcome (read--adapter-resource session (cwr/await--outcome session invocation) grants))
            (if (not (= 200 (record/get outcome 'status_code))) (error 'response-failed))
            (record/get (read--adapter-resource session
                         (record/get (record/get outcome 'result) 'reply_message_ref) grants) 'text)))))))

(define-function send--prompt (session conversation text (optional recipient))
  ((second (admit--prompt session conversation text recipient))))
(export admit--prompt)
(export create--message-id)
(export send--prompt)
```

## Request a declared tool

CWR reads the tool selected for the session’s coworker and integration. The
selection supplies the target, action, and software binding. The action
contract supplies the input fields. A model calls the tool by name.

The session must own a pending `respond_to--message` invocation before it
can request the tool. CWR checks the name against the session’s declaration,
then uses ordinary action admission to validate arguments and check grants.
The parent invocation and call ID identify repeated delivery of the same call.

```rbel code=request-declared-tool
(define-function resolve--tool (session)
  (let (actor graph integration) (cwr/get--session-binding session)
    (let (ref version readers coworker)
         (read--application graph actor actor (first (cwr/get--graph-state graph)))
      (let selection (record/get (record/get coworker 'native_tools) integration)
        (bel/with (target (record/get selection 'target)
               action (record/get selection 'action)
               binding (record/get selection 'integration))
          (let contract (cwr/get--action-contract graph target action)
            (if (and contract (record/get contract 'input)
                     (record/get (record/get (first graph) 'action_handlers) (list target binding action)))
                (put 'input (list (record/get contract 'input)) selection)
                (error 'unavailable-tool-action))))))))

(define-function request--tool (session parent name call-id arguments grants)
  (let (actor graph integration) (cwr/get--session-binding session)
    (let (ref version readers response)
         (read--application graph actor parent (first (cwr/get--graph-state graph)))
      (if (not (and (pair? ref) (identical? 'response (second ref))
                   (identical? actor (record/get response 'executor_ref))
                   (identical? integration (record/get response 'execution_integration_ref))
                   (identical? 'respond_to--message (record/get response 'action))
                   (identical? 'pending (record/get response 'state))))
          (error 'tool-parent-unavailable))))
  (let tool (resolve--tool session)
    (if (not (= name (append "cwp." (record/get tool 'name))))
        (error 'unavailable-tool-action))
    (cwr/request--invocation session (record/get tool 'target) (record/get tool 'action)
      (list (list 'request_id (to-text (list parent call-id)))
            (list 'parent_invocation_ref parent)
            (list 'input arguments)
            (list 'required_execution_integration_ref (record/get tool 'integration)))
      grants)))
(export resolve--tool)
(export request--tool)
```

Here, the game master owns a pending response but has no declared tool. CWR
rejects the request before creating an invocation, leaving checkpoint zero
unchanged.

```rbel example=reject-undeclared-tool
(do (require "~cwr")
(let graph (cwr/initialize--graph
             '((runtime_ref demo-runtime)
               (bindings ((gm codex)))
               (resources
                 ((gm ((ref gm)) (gm))
                  ((demo response 1) ((action respond_to--message)
                                      (state pending)
                                      (executor_ref gm)
                                      (execution_integration_ref codex)) (gm))))))
  (let session (cwr/open--session graph 'gm 'codex)
    (list (if (safe (cwr/request--tool session '(demo response 1) "cwp.roller--roll--die"
                     "call-1" '((sides 6)) nil))
              'admitted 'rejected)
          (first (cwr/get--graph-state graph))))))
=> (rejected 0)
```

### Roll a die during a response

The adventure's software game master uses the same action dispatcher for dice
work. Its parent response must still be pending and owned by the calling
session. The child roll retains that parent ref. Its outcome remains readable
by the response's audience so the player can follow the reply's evidence.

```rbel code=adventure-roll-action
(define-function request--roll (session target parent sides seed grants)
  (let (actor graph) (cwr/resolve--session session)
    (let (ref version readers response)
         (read--application graph actor parent (first (cwr/get--graph-state graph)))
      (if (not (and (identical? 'response (second ref))
                   (identical? 'pending (record/get response 'state))
                   (identical? actor (record/get response 'executor_ref))
                   (identical? (third (cwr/get--session-binding session))
                       (record/get response 'execution_integration_ref))))
          (error 'roll-unavailable)
          (let invocation
               (cwr/request--invocation session target 'roll--die
                 (list (list 'request_id (to-text (list parent target sides seed)))
                       (list 'parent_invocation_ref parent)
                       (list 'input (list (list 'sides sides) (list 'seed seed))))
                 grants)
            (let execution (cwr/run--invocation
                             (cwr/open--session graph target)
                             invocation
                             (record/get (record/get (first graph) 'execution_grants)
                               (list target (record/get (record/get (first graph) 'bindings) target))))
              (let outcome (cwr/await--outcome session invocation)
              (let (latest records requests . indexes) (cwr/get--graph-state graph)
                (let (ref version audience data) (read--application graph actor invocation latest)
                  (let (ref version audience result) (read--application graph actor outcome latest)
                    (if (not (= 200 (record/get result 'status_code))) (error 'roll-failed))
                    (cwr/commit--checkpoint graph (+ latest 1)
                      (list
                        (list invocation (+ latest 1) readers
                          (put 'source_message_ref
                            (list (record/get response 'source_message_ref)) data))
                        (list outcome (+ latest 1) readers result))
                      requests)
                    outcome))))))))))
(export request--roll)
```

## Grade by replying

A host passes the checkpoint of the item being answered. A signed score
(or zero) may stand alone or precede a comma and an explanation. Leave
ordinary replies in the conversation without adding a grade.

```rbel code=grade-reply
(define-function grade--reply (session subject checkpoint text (optional rubric))
  (if (and text (string? text))
    (with (width (if (= (first text) (first "0")) 1 2)
            token (take text width)
            score (record/get '(("+3" 3) ("+2" 2) ("+1" 1) ("0" 0)
                                ("-1" -1) ("-2" -2) ("-3" -3)
                                ("−1" -1) ("−2" -2) ("−3" -3)) token)
            rest (drop text width))
      (if (and score (or (not rest) (= (take rest 2) ", ")))
        (cwr/grade--resource session subject score (drop rest 2) rubric checkpoint)))))
(export grade--reply)
```
