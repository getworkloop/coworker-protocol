# Codex working context

Register `cwr/adapters/codex/create-provider` as a CWR `provider` adapter. CWR routes
conversation responses and standalone actions to it under the executing
coworker's session. All grants supplied to the adapter pass through CWR's
normal checks. The adapter uses the experimental app-server
`thread/inject_items` request, verified with Codex CLI 0.146.0.

A wake includes the complete current invocation and source message, with
their references and attribution. It also includes up to four earlier
messages and two earlier progress updates from the source checkpoint.
Oversized optional records remain browseable. If the required content
exceeds the wake limit, CWR records the capacity failure and retains the
original request and message. The limit counts characters in the encoded
wake, not Codex tokens.

## Prepare the wake

Wake preparation and browsing share a snapshot. Both read through the
executing coworker’s CWR session and carry each record’s reference.

```rbel code=codex-observation
(load "../coworker.rbel.md")
(load "codex.rbel.md")
(load "tools.rbel.md")
(load "../../rbel/json-schema.rbel.md")
```

The [CWR coworker](../coworker.rbel.md) reads the source checkpoint and selects
recent records. The adapter prepares structured delivery data and applies
Codex's delivery limits to the text the app-server client will serialize.
Action inputs retain their value types in JSON.

### Assemble the wake

The current invocation and source must fit on their own. Add recent records
when the combined payload fits the delivery limit.

```rbel code=codex-wake-delivery
(def cwr/adapters/codex/get-recent (session refs count at grants)
  (keep (fn (record) (codex-app-server/output-fits-p record 20))
    (map cwr/working-json (cwr/read-recent-records session refs count at grants))))

(def cwr/adapters/codex/prepare-delivery (request messages count progress progress-count)
  (list 'object (list "request" (cwr/working-json (car request)))
                  (list "source" (cwr/working-json (cadr request)))
                  (list "earlier_message_count" count)
                  (list "earlier_progress_count" progress-count)
                  (list "recent_messages" (cons 'array messages))
                  (list "recent_progress" (cons 'array progress))))

(def cwr/adapters/codex/prepare-wake (session snapshot grants)
  (let (at refs updates request) snapshot
    (let required (cwr/adapters/codex/prepare-delivery request nil (len refs) nil (len updates))
      (if (no (codex-app-server/output-fits-p required 240)) (err 'request-exceeds-codex-delivery-capacity))
      (let full (cwr/adapters/codex/prepare-delivery request
                   (cwr/adapters/codex/get-recent session refs 4 at grants) (len refs)
                   (cwr/adapters/codex/get-recent session updates 2 at grants) (len updates))
        (if (codex-app-server/output-fits-p full 240) full required)))))
```

## Read past context and delegate work

The app-server sees only operations the adapter supports. The CWR session
must still be entitled to perform each operation at the time of the call.
Each delegated invocation is linked from its parent response, and its outcome
keeps the existing access rules. Neither the raw tool output nor private
Codex history is published with the reply.

```rbel code=codex-working-tools
(def cwr/adapters/codex/tool/declarations/make-function (name description fields)
  (append (list 'object '("type" "function") (list "name" name))
    (if description (list (list "description" description)))
    (list (list "inputSchema" (json-schema/integer-record-schema fields)))))

(def cwr/adapters/codex/tool/declarations/make-namespace (name tools)
  (list 'object '("type" "namespace") (list "name" name)
    (list "description" cwr/tool-namespace-description) (list "tools" (cons 'array tools))))

(def cwr/adapters/codex/tool/declarations/build (session tool)
  (cons 'array
      (append
        (let actions (cwr/context-tool-actions session)
          (if actions
            (list (cwr/adapters/codex/tool/declarations/make-namespace "cwr"
              (map (fn ((name contract))
                     (cwr/adapters/codex/tool/declarations/make-function (nom name) (std/field contract 'description)
                                           (std/field contract 'input))) actions)))))
        (if tool
            (list (cwr/adapters/codex/tool/declarations/make-namespace "cwp"
              (list (cwr/adapters/codex/tool/declarations/make-function (std/field tool 'name)
                      (std/field tool 'description) (std/field tool 'input)))))))))

```

### Dispatch the tool call

Route history tools to the CWR coworker and delegated tools through the
invocation path. Failures return the recorded reason.

```rbel code=codex-dispatch-tool
(def cwr/adapters/codex/tool/dispatch (session parent snapshot read-grants request-grants execution-grants name call-id args)
  (eif result
       (if (cwr/context-tool-action name)
           (let outcome (cwr/invoke-context-action session parent (cwr/context-tool-action name)
                            call-id (cwr/model/tool/input/convert args) read-grants)
               (list (= 200 (std/field outcome 'status_code))
                     (or (std/field (std/field outcome 'result) 'text)
                         (prs (std/field outcome 'result)))))
           (let outcome (cwr/model/tool/run session parent name call-id args
                           request-grants execution-grants read-grants)
             (list (= 200 (std/field outcome 'status_code)) (prs (std/field outcome 'result)))))
    (list nil (prs result))
    result))

```

## Prepare a standalone action

Include the original action request once. Its input is already present in
the request envelope.

```rbel code=codex-action-wake
(def cwr/adapters/codex/prepare-action-wake (session invocation grants)
  (let action (cwr/resource/read-data session invocation 'latest grants)
    (list 'object (list "request" (cwr/working-json
      (list (list 'ref invocation)
            (list 'data (keep (fn (field) (no (id 'input (car field)))) action))))))))
```

## Map provider failures

Codex reports provider-specific errors. Map the known conditions to CWR's
adapter failure reasons; unexpected errors retain the runtime's fallback.

```rbel code=codex-failure-mapping
(def cwr/adapters/codex/map-failure (reason)
  (let mapped
    (if (id reason 'request-exceeds-codex-delivery-capacity) 'delivery-capacity-exceeded
        (id reason 'codex-working-context-unavailable) 'working-context-unavailable
        (id reason 'codex-delivery-outcome-unknown) 'delivery-outcome-unknown
        (id reason 'codex-turn-interrupted) 'execution-interrupted
        (id reason 'codex-turn-failed) 'execution-failed
        (id reason 'codex-completed-without-reply) 'result-unavailable)
    (if mapped (cwr/adapter-failure mapped) reason)))
```

```rbel example=codex-failure-mapping
(cwr/adapters/codex/map-failure 'codex-delivery-outcome-unknown)
=> (adapter-failure delivery-outcome-unknown)

(cwr/adapters/codex/map-failure 'unexpected-error)
=> unexpected-error
```

## Run a standalone action

A standalone action uses its invocation as the thread key. Its final text
becomes the action result. Reject a request that cannot fit before delivery.

```rbel code=codex-standalone-action
(def cwr/adapters/codex/run-action (session invocation key read-grants instructions preferences)
  (let delivery (cwr/adapters/codex/prepare-action-wake session invocation read-grants)
    (if (no (codex-app-server/output-fits-p delivery 240))
        (err 'request-exceeds-codex-delivery-capacity))
    (list (list 'text (codex-app-server/turn key
      (fn (thread opened) (list 'codex-delivery "cwr_deliver" "{}" delivery))
      nil nil nil (fn (text) nil) instructions preferences nil)))))
```

## Publish response progress

When the integration supplies progress grants, mark the invocation as
responding. Repeated publication uses the invocation as its submission ID.

```rbel code=codex-response-progress
(def cwr/adapters/codex/publish-progress (session invocation conversation progress-grants)
  (if progress-grants
      (cwr/publish-progress session invocation
        (list (list 'submission_id (prs invocation))
              (list 'audience_ref conversation)
              '(activity responding)) progress-grants)))
```

## Continue a conversation

A response uses the source checkpoint to prepare its wake and exposes a
declared action only when the coworker may request it and the target has
execution grants. The `used` cell records conversation keys that have started,
so a later request cannot silently replace lost working context.

```rbel code=codex-conversation-response
(def cwr/adapters/codex/respond (session invocation source conversation key used instructions
                        read-grants reply-grants progress-grants request-grants preferences)
  (withs (snapshot (cwr/working-snapshot session invocation source conversation read-grants)
            wake (cwr/adapters/codex/prepare-wake session snapshot read-grants)
            allowed (cwr/model/tool/resolve session request-grants)
            tool (car allowed)
            execution (cadr allowed)
            previous (mem key (car used) =)
            text
            (eif result
                 (do (cwr/adapters/codex/publish-progress session invocation conversation progress-grants)
                     (codex-app-server/turn key
                       (fn (thread opened) (list 'codex-delivery "cwr_deliver" "{}" wake))
                       (cwr/adapters/codex/tool/declarations/build session tool)
                       (fn (name call-id args)
                         (cwr/adapters/codex/tool/dispatch session invocation snapshot read-grants
                           request-grants execution name call-id args))
                       nil
                       (fn (note) (cwr/adapters/codex/publish-progress session invocation conversation progress-grants))
                       instructions preferences previous))
              (do (if (and (no previous)
                           (mem result '(codex-delivery-outcome-unknown codex-turn-interrupted
                                         codex-turn-failed codex-completed-without-reply)))
                      (xar used (cons key (car used))))
                  (err result))
              (do (if (no previous) (xar used (cons key (car used))))
                  result)))
      (cwr/request-invocation session conversation 'reply_to--message
        (list (list 'request_id (prs invocation))
              (list 'fulfills_invocation_ref invocation)
              (list 'reply (list (list 'text text))))
        reply-grants)))
```

## Register the provider

The provider scopes a standalone thread to its invocation and a response thread
to its conversation. It passes only the supplied instructions to Codex and maps
known provider failures before the runtime records them.

```rbel code=codex-provider-registration
(def cwr/adapters/codex/create-provider (instructions read-grants reply-grants progress-grants request-grants (o preferences))
  (let used (list nil)
    (fn (session invocation action input contract)
      (eif result
           (withs ((actor graph integration) (cwr/demo-session-binding session)
                   conversation (std/field input 'conversation_ref)
                   direct (no (id action 'respond_to--message))
                   key (list 'cwr-working (caddr graph) actor integration (if direct invocation conversation)))
             (if direct
                 (cwr/adapters/codex/run-action session invocation key read-grants instructions preferences)
                 (cwr/adapters/codex/respond session invocation (std/field input 'source_message_ref)
                   conversation key used instructions read-grants reply-grants
                   progress-grants request-grants preferences)))
        (err (cwr/adapters/codex/map-failure result))
        result))))
```

The [live fixture](../../../projects/cwr-working-context/codex/live.rbel.md)
exercises the provider with a continuing conversation and a standalone action.
